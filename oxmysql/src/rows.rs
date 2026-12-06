//! Turns result sets into MessagePack directly, giving each value the
//! JavaScript type that mysql2 with oxmysql's typeCast gives it, packed the
//! way FXServer's JS runtime packs it (msgpack-lite): an integer in the
//! int32 range is a MessagePack integer, any other number a float64, an
//! object is a map whose integer-like keys come first.

use std::cell::Cell;
use std::rc::Rc;

use crate::conn::{Column, OkInfo, Sink};
use crate::proto::*;

thread_local! {
    /// Recent conversions of local times to UTC, by quarter hour: clocks
    /// change on quarter hours at most, so the offset is the same within one.
    static UTC_OFFSETS: Cell<[(i64, i64); 64]> = const { Cell::new([(i64::MIN, 0); 64]) };
}

/// The UTC time in seconds of a local wall-clock time in seconds, with the
/// time zone of the server machine.
fn local_to_utc(local: i64) -> i64 {
    let quarter = local.div_euclid(900);
    let slot = quarter.rem_euclid(64) as usize;
    UTC_OFFSETS.with(|cache| {
        let mut entries = cache.get();
        if entries[slot].0 == quarter {
            return local - entries[slot].1;
        }
        let base = quarter * 900;
        let offset = base - fivers::time::local_to_unix(base);
        entries[slot] = (quarter, offset);
        cache.set(entries);
        local - offset
    })
}

// --- MessagePack writing ----------------------------------------------------------

pub fn put_nil(out: &mut Vec<u8>) {
    out.push(0xC0);
}

pub fn put_bool(out: &mut Vec<u8>, b: bool) {
    out.push(if b { 0xC3 } else { 0xC2 });
}

pub fn put_int(out: &mut Vec<u8>, v: i64) {
    let _ = rmp::encode::write_sint(out, v);
}

/// A JS number as msgpack-lite packs it.
pub fn put_number(out: &mut Vec<u8>, f: f64) {
    if f.is_nan() {
        // The NaN msgpack-lite writes.
        out.extend_from_slice(&[0xCB, 0x7F, 0xF0, 0, 0, 0, 0, 0, 0x01]);
        return;
    }
    if f.fract() == 0.0 && (-2_147_483_648.0..=2_147_483_647.0).contains(&f) {
        put_int(out, f as i64);
        return;
    }
    out.push(0xCB);
    out.extend_from_slice(&f.to_be_bytes());
}

/// An integer that JS holds as a number (exact up to 2^53).
pub fn put_js_int(out: &mut Vec<u8>, v: i64) {
    if (-2_147_483_648..=2_147_483_647).contains(&v) {
        put_int(out, v);
    } else {
        put_number(out, v as f64);
    }
}

pub fn put_str(out: &mut Vec<u8>, s: &[u8]) {
    let _ = rmp::encode::write_str_len(out, s.len() as u32);
    out.extend_from_slice(s);
}

pub fn put_array_len(out: &mut Vec<u8>, n: usize) {
    let _ = rmp::encode::write_array_len(out, n as u32);
}

pub fn put_map_len(out: &mut Vec<u8>, n: usize) {
    let _ = rmp::encode::write_map_len(out, n as u32);
}

/// Bytes as a JS array of numbers (`[...buffer]`).
fn put_byte_array(out: &mut Vec<u8>, bytes: &[u8]) {
    put_array_len(out, bytes.len());
    for &b in bytes {
        put_int(out, i64::from(b));
    }
}

/// A Node Buffer: msgpack-lite packs it as an object with index keys.
fn put_buffer(out: &mut Vec<u8>, bytes: &[u8]) {
    put_map_len(out, bytes.len());
    let mut key = itoa_buf();
    for (i, &b) in bytes.iter().enumerate() {
        put_str(out, fmt_usize(&mut key, i));
        put_int(out, i64::from(b));
    }
}

fn itoa_buf() -> [u8; 20] {
    [0; 20]
}

fn fmt_usize(buf: &mut [u8; 20], mut n: usize) -> &[u8] {
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    &buf[i..]
}

// --- conversions -------------------------------------------------------------------------

fn parse_i64(text: &[u8]) -> Option<i64> {
    std::str::from_utf8(text).ok()?.parse().ok()
}

/// `Number(text)` as JS parses a numeric column.
fn parse_f64(text: &[u8]) -> f64 {
    std::str::from_utf8(text)
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(f64::NAN)
}

/// A 64-bit integer column: a number while it is exact, else its text.
fn put_bigint_text(out: &mut Vec<u8>, text: &[u8]) {
    const SAFE: i64 = (1 << 53) - 1;
    match parse_i64(text) {
        Some(v) if (-SAFE..=SAFE).contains(&v) => put_js_int(out, v),
        _ => put_str(out, text),
    }
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn digits(s: &[u8]) -> Option<i64> {
    if s.is_empty() || !s.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(s).ok()?.parse().ok()
}

/// `new Date(text).getTime()` for "YYYY-MM-DD HH:MM:SS[.ffffff]" in local
/// time; NaN for zero or invalid dates.
pub fn date_ms(text: &[u8]) -> f64 {
    let parse = || -> Option<i64> {
        let (date, time) = match text.iter().position(|&b| b == b' ' || b == b'T') {
            Some(i) => (&text[..i], &text[i + 1..]),
            None => (text, &b""[..]),
        };
        let mut parts = date.split(|&b| b == b'-');
        let y = digits(parts.next()?)?;
        let m = digits(parts.next()?)?;
        let d = digits(parts.next()?)?;
        if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            return None;
        }
        let (mut hh, mut mm, mut ss, mut ms) = (0, 0, 0, 0);
        if !time.is_empty() {
            let (hms, frac) = match time.iter().position(|&b| b == b'.') {
                Some(i) => (&time[..i], &time[i + 1..]),
                None => (time, &b""[..]),
            };
            let mut t = hms.split(|&b| b == b':');
            hh = digits(t.next()?)?;
            mm = digits(t.next()?)?;
            ss = t.next().map_or(Some(0), digits)?;
            if hh > 24 || mm > 59 || ss > 59 {
                return None;
            }
            if !frac.is_empty() {
                let f = &frac[..frac.len().min(3)];
                ms = digits(f)? * [100, 10, 1][f.len() - 1];
            }
        }
        let days = days_from_civil(y, m, d);
        Some(((days * 24 + hh) * 60 + mm) * 60_000 + ss * 1000 + ms)
    };
    match parse() {
        Some(local) => {
            let seconds = local_to_utc(local.div_euclid(1000));
            (seconds * 1000 + local.rem_euclid(1000)) as f64
        }
        None => f64::NAN,
    }
}

// --- the column plan --------------------------------------------------------------------------

/// Which column gives each key of a row object: JS objects keep one value
/// per name (the last), at the place of its first use, with integer-like
/// names first in ascending order.
struct Plan {
    keys: Vec<(Vec<u8>, usize)>,
}

fn array_index(name: &str) -> Option<u32> {
    if name.is_empty() || (name.len() > 1 && name.starts_with('0')) {
        return None;
    }
    name.parse::<u32>().ok().filter(|&n| n != u32::MAX)
}

impl Plan {
    fn new(columns: &[Column]) -> Plan {
        let mut keys: Vec<(Vec<u8>, usize)> = Vec::with_capacity(columns.len());
        for (i, c) in columns.iter().enumerate() {
            match keys.iter_mut().find(|(k, _)| k == c.name.as_bytes()) {
                Some(entry) => entry.1 = i,
                None => keys.push((c.name.as_bytes().to_vec(), i)),
            }
        }
        if keys
            .iter()
            .any(|(k, _)| array_index(std::str::from_utf8(k).unwrap_or("")).is_some())
        {
            let mut indexed: Vec<_> = keys
                .iter()
                .filter_map(|(k, i)| {
                    Some((array_index(std::str::from_utf8(k).ok()?)?, k.clone(), *i))
                })
                .collect();
            indexed.sort_by_key(|e| e.0);
            let rest = keys
                .iter()
                .filter(|(k, _)| array_index(std::str::from_utf8(k).unwrap_or("")).is_none())
                .cloned();
            keys = indexed
                .into_iter()
                .map(|(_, k, i)| (k, i))
                .chain(rest)
                .collect();
        }
        Plan { keys }
    }
}

// --- the sink ---------------------------------------------------------------------------------------

/// One result of a command: rows already encoded as MessagePack maps, or
/// the OK packet.
pub enum Res {
    Rows {
        /// The concatenated row maps.
        data: Vec<u8>,
        /// Where each row starts in `data`.
        starts: Vec<usize>,
        /// The range of the first value of the first row, for `scalar`.
        first_value: Option<(usize, usize)>,
        /// How many keys a row has.
        keys: usize,
    },
    Ok(OkInfo),
}

impl Res {
    pub fn row_count(&self) -> usize {
        match self {
            Res::Rows { starts, .. } => starts.len(),
            Res::Ok(_) => 0,
        }
    }

    pub fn row(&self, i: usize) -> Option<&[u8]> {
        match self {
            Res::Rows { data, starts, .. } => {
                let start = *starts.get(i)?;
                let end = starts.get(i + 1).copied().unwrap_or(data.len());
                Some(&data[start..end])
            }
            Res::Ok(_) => None,
        }
    }

    /// The whole result as JS sees it: an array of rows or the header.
    pub fn write(&self, out: &mut Vec<u8>) {
        match self {
            Res::Rows { data, starts, .. } => {
                put_array_len(out, starts.len());
                out.extend_from_slice(data);
            }
            Res::Ok(ok) => write_ok(out, ok),
        }
    }
}

/// mysql2's ResultSetHeader as an object.
pub fn write_ok(out: &mut Vec<u8>, ok: &OkInfo) {
    put_map_len(out, 7);
    put_str(out, b"fieldCount");
    put_int(out, 0);
    put_str(out, b"affectedRows");
    put_js_int(out, ok.affected_rows as i64);
    put_str(out, b"insertId");
    put_js_int(out, ok.insert_id as i64);
    put_str(out, b"info");
    put_str(out, ok.info.as_bytes());
    put_str(out, b"serverStatus");
    put_int(out, i64::from(ok.status));
    put_str(out, b"warningStatus");
    put_int(out, i64::from(ok.warnings));
    put_str(out, b"changedRows");
    put_int(out, changed_rows(&ok.info));
}

/// `/\schanged:\s*(\d+)/i` in the info text, else 0.
fn changed_rows(info: &str) -> i64 {
    let lower = info.to_ascii_lowercase();
    let b = lower.as_bytes();
    let mut from = 0;
    while let Some(i) = lower[from..].find("changed:") {
        let at = from + i;
        if at > 0 && b[at - 1].is_ascii_whitespace() {
            let rest = lower[at + 8..].trim_start();
            let n: String = rest.chars().take_while(char::is_ascii_digit).collect();
            if let Ok(v) = n.parse() {
                return v;
            }
        }
        from = at + 8;
    }
    0
}

/// Collects the results of one command.
pub struct Collect {
    pub results: Vec<Res>,
    columns: Option<Rc<[Column]>>,
    plan: Plan,
    data: Vec<u8>,
    starts: Vec<usize>,
    first_value: Option<(usize, usize)>,
    /// Value spans of the current row, reused.
    spans: Vec<Option<(usize, usize)>>,
    /// Encoded values of the current row (binary rows), reused.
    values: Vec<u8>,
    value_at: Vec<(usize, usize)>,
}

impl Default for Collect {
    fn default() -> Self {
        Collect {
            results: Vec::new(),
            columns: None,
            plan: Plan { keys: Vec::new() },
            data: Vec::new(),
            starts: Vec::new(),
            first_value: None,
            spans: Vec::new(),
            values: Vec::new(),
            value_at: Vec::new(),
        }
    }
}

impl Collect {
    /// A text-protocol value (COM_QUERY with oxmysql's typeCast).
    fn text_value(out: &mut Vec<u8>, c: &Column, v: Option<&[u8]>) {
        let is_binary = c.charset == CHARSET_BINARY;
        match c.ty {
            T_DATETIME | T_DATETIME2 | T_TIMESTAMP | T_TIMESTAMP2 | T_NEWDATE => match v {
                Some(t) if !t.is_empty() => put_number(out, date_ms(t)),
                _ => put_nil(out),
            },
            T_DATE => match v {
                Some(t) if !t.is_empty() => {
                    let mut s = t.to_vec();
                    s.extend_from_slice(b" 00:00:00");
                    put_number(out, date_ms(&s));
                }
                _ => put_nil(out),
            },
            T_TINY if c.length == 1 => match v {
                None => put_nil(out),
                Some(t) => put_bool(out, t == b"1"),
            },
            T_BIT => match v {
                None | Some([]) => put_nil(out),
                Some(b) if b.len() == 1 => put_bool(out, b[0] == 1),
                Some(b) => put_int(out, i64::from(b[0])),
            },
            T_TINY_BLOB | T_MEDIUM_BLOB | T_LONG_BLOB | T_BLOB if is_binary => match v {
                None => {
                    put_array_len(out, 1);
                    put_nil(out);
                }
                Some(b) => put_byte_array(out, b),
            },
            _ => {
                let Some(t) = v else {
                    put_nil(out);
                    return;
                };
                match c.ty {
                    T_TINY | T_SHORT | T_LONG | T_INT24 | T_YEAR => match parse_i64(t) {
                        Some(n) => put_js_int(out, n),
                        None => put_number(out, parse_f64(t)),
                    },
                    T_LONGLONG => put_bigint_text(out, t),
                    T_FLOAT | T_DOUBLE => put_number(out, parse_f64(t)),
                    T_NULL => put_nil(out),
                    T_DECIMAL | T_NEWDECIMAL | T_TIME | T_JSON => put_str(out, t),
                    // Not decoded: given as the raw Buffer.
                    T_GEOMETRY => put_buffer(out, t),
                    _ if is_binary => put_buffer(out, t),
                    _ => put_str(out, t),
                }
            }
        }
    }

    /// A binary-protocol value (COM_STMT_EXECUTE with typeCastExecute).
    fn binary_value(out: &mut Vec<u8>, c: &Column, r: &mut Reader) {
        let unsigned = c.flags & FLAG_UNSIGNED != 0;
        match c.ty {
            T_TINY => {
                let b = r.u8();
                put_int(
                    out,
                    if unsigned {
                        i64::from(b)
                    } else {
                        i64::from(b as i8)
                    },
                );
            }
            T_SHORT | T_YEAR => {
                let v = r.u16();
                put_int(
                    out,
                    if unsigned || c.ty == T_YEAR {
                        i64::from(v)
                    } else {
                        i64::from(v as i16)
                    },
                );
            }
            T_LONG | T_INT24 => {
                let v = r.u32();
                put_js_int(
                    out,
                    if unsigned {
                        i64::from(v)
                    } else {
                        i64::from(v as i32)
                    },
                );
            }
            T_LONGLONG => {
                let v = r.u64();
                const SAFE: u64 = (1 << 53) - 1;
                if unsigned {
                    if v <= SAFE {
                        put_js_int(out, v as i64);
                    } else {
                        put_str(out, v.to_string().as_bytes());
                    }
                } else {
                    let s = v as i64;
                    if s.unsigned_abs() <= SAFE {
                        put_js_int(out, s);
                    } else {
                        put_str(out, s.to_string().as_bytes());
                    }
                }
            }
            T_FLOAT => {
                let b = r.take(4);
                let f = f32::from_le_bytes(b.try_into().unwrap_or([0; 4]));
                put_number(out, f64::from(f));
            }
            T_DOUBLE => {
                let b = r.take(8);
                put_number(out, f64::from_le_bytes(b.try_into().unwrap_or([0; 8])));
            }
            T_NULL => put_nil(out),
            T_DATE | T_DATETIME | T_TIMESTAMP | T_NEWDATE | T_DATETIME2 | T_TIMESTAMP2 => {
                let text = binary_datetime_string(r, c);
                let ms = if c.ty == T_DATE {
                    let mut s = text.into_bytes();
                    s.extend_from_slice(b" 00:00:00");
                    date_ms(&s)
                } else {
                    date_ms(text.as_bytes())
                };
                put_number(out, ms);
            }
            T_TIME | T_TIME2 => put_str(out, binary_time_string(r).as_bytes()),
            T_DECIMAL | T_NEWDECIMAL | T_JSON => put_str(out, r.lenenc_bytes().unwrap_or_default()),
            _ => {
                let b = r.lenenc_bytes().unwrap_or_default();
                if c.charset == CHARSET_BINARY {
                    put_byte_array(out, b);
                } else {
                    put_str(out, b);
                }
            }
        }
    }

    fn finish_row(&mut self) {
        let row_start = self.data.len();
        self.starts.push(row_start);
        put_map_len(&mut self.data, self.plan.keys.len());
        let first = self.starts.len() == 1;
        for (n, (key, _)) in self.plan.keys.iter().enumerate() {
            put_str(&mut self.data, key);
            let (s, e) = self.value_at[n];
            let at = self.data.len();
            self.data.extend_from_slice(&self.values[s..e]);
            if first && n == 0 {
                self.first_value = Some((at, self.data.len()));
            }
        }
    }
}

/// readDateTimeString of mysql2 with " " between date and time.
fn binary_datetime_string(r: &mut Reader, c: &Column) -> String {
    let len = r.u8();
    let mut s = String::from("0000-00-00 00:00:00");
    if len > 3 {
        let y = r.u16();
        let m = r.u8();
        let d = r.u8();
        s = format!("{y:04}-{m:02}-{d:02}");
    }
    if len > 6 {
        let (h, mi, se) = (r.u8(), r.u8(), r.u8());
        s.push_str(&format!(" {h:02}:{mi:02}:{se:02}"));
    } else if len > 3 && (c.ty == T_DATETIME || c.ty == T_TIMESTAMP) {
        s.push_str(" 00:00:00");
    }
    if len > 10 {
        let us = r.u32();
        let mut f = format!("{us:06}");
        let decimals = usize::from(c.decimals);
        if decimals > 0 && f.len() > decimals {
            f.truncate(decimals);
        }
        s.push('.');
        s.push_str(&f);
    }
    s
}

/// readTimeString of mysql2.
fn binary_time_string(r: &mut Reader) -> String {
    let len = r.u8();
    if len == 0 {
        return "00:00:00".into();
    }
    let negative = r.u8() != 0;
    let (mut d, mut h, mut m, mut s, mut us) = (0u32, 0u32, 0u32, 0u32, 0u32);
    if len > 6 {
        d = r.u32();
        h = u32::from(r.u8());
        m = u32::from(r.u8());
        s = u32::from(r.u8());
    }
    if len > 10 {
        us = r.u32();
    }
    let mut out = format!(
        "{}{:02}:{m:02}:{s:02}",
        if negative { "-" } else { "" },
        d * 24 + h
    );
    if us != 0 {
        let f = format!("{us:06}");
        out.push('.');
        out.push_str(f.trim_end_matches('0'));
    }
    out
}

impl Sink for Collect {
    fn begin_rows(&mut self, columns: &Rc<[Column]>) {
        self.plan = Plan::new(columns);
        self.columns = Some(columns.clone());
        self.data = Vec::new();
        self.starts = Vec::new();
        self.first_value = None;
    }

    fn text_row(&mut self, payload: &[u8]) {
        let Some(columns) = self.columns.clone() else {
            return;
        };
        let mut r = Reader::new(payload);
        self.spans.clear();
        for _ in 0..columns.len() {
            let span = r.lenenc_bytes().map(|b| {
                let start = b.as_ptr() as usize - payload.as_ptr() as usize;
                (start, start + b.len())
            });
            self.spans.push(span);
        }
        self.values.clear();
        self.value_at.clear();
        for k in 0..self.plan.keys.len() {
            let col = self.plan.keys[k].1;
            let start = self.values.len();
            let v = self.spans[col].map(|(s, e)| &payload[s..e]);
            Self::text_value(&mut self.values, &columns[col], v);
            self.value_at.push((start, self.values.len()));
        }
        self.finish_row();
    }

    fn binary_row(&mut self, payload: &[u8]) {
        let Some(columns) = self.columns.clone() else {
            return;
        };
        let n = columns.len();
        let bitmap_len = (n + 7 + 2) / 8;
        let mut r = Reader::new(payload);
        r.skip(1);
        let bitmap = r.take(bitmap_len).to_vec();
        // Values come in column order: encode each, then place them by key.
        self.values.clear();
        let mut col_at = Vec::with_capacity(n);
        for (i, c) in columns.iter().enumerate() {
            let bit = i + 2;
            let start = self.values.len();
            if bitmap
                .get(bit / 8)
                .is_some_and(|b| b & (1 << (bit % 8)) != 0)
            {
                put_nil(&mut self.values);
            } else {
                Self::binary_value(&mut self.values, c, &mut r);
            }
            col_at.push((start, self.values.len()));
        }
        self.value_at.clear();
        for k in 0..self.plan.keys.len() {
            self.value_at.push(col_at[self.plan.keys[k].1]);
        }
        self.finish_row();
    }

    fn end_rows(&mut self) {
        let keys = self.plan.keys.len();
        self.results.push(Res::Rows {
            data: std::mem::take(&mut self.data),
            starts: std::mem::take(&mut self.starts),
            first_value: self.first_value.take(),
            keys,
        });
        self.columns = None;
    }

    fn ok(&mut self, ok: OkInfo) {
        self.results.push(Res::Ok(ok));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packed(f: impl FnOnce(&mut Vec<u8>)) -> String {
        let mut out = Vec::new();
        f(&mut out);
        out.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn numbers_match_msgpack_lite() {
        assert_eq!(packed(|o| put_number(o, 1.0)), "01");
        assert_eq!(packed(|o| put_number(o, -1.0)), "ff");
        assert_eq!(packed(|o| put_number(o, 255.0)), "ccff");
        assert_eq!(packed(|o| put_number(o, 70000.0)), "ce00011170");
        assert_eq!(
            packed(|o| put_number(o, 4294967295.0)),
            "cb41efffffffe00000"
        );
        assert_eq!(packed(|o| put_number(o, 1.7e12)), "cb4278bcfe56800000");
        assert_eq!(packed(|o| put_number(o, -3e9)), "cbc1e65a0bc0000000");
        assert_eq!(packed(|o| put_number(o, 1.5)), "cb3ff8000000000000");
        assert_eq!(packed(|o| put_number(o, f64::NAN)), "cb7ff0000000000001");
        assert_eq!(packed(|o| put_buffer(o, &[1, 2])), "82a13001a13102");
    }

    #[test]
    fn dates() {
        // Outside the server local time is UTC.
        assert_eq!(date_ms(b"1970-01-01 00:00:00"), 0.0);
        assert_eq!(date_ms(b"2024-03-01 12:34:56.789"), 1_709_296_496_789.0);
        assert_eq!(date_ms(b"1969-12-31 23:59:59.500"), -500.0);
        assert!(date_ms(b"0000-00-00 00:00:00").is_nan());
    }

    #[test]
    fn plan_orders_keys_like_js() {
        let col = |name: &str| Column {
            name: name.into(),
            charset: 33,
            length: 0,
            ty: T_LONG,
            flags: 0,
            decimals: 0,
        };
        let plan = Plan::new(&[col("b"), col("a"), col("1"), col("b")]);
        let keys: Vec<_> = plan
            .keys
            .iter()
            .map(|(k, i)| (String::from_utf8(k.clone()).unwrap(), *i))
            .collect();
        assert_eq!(
            keys,
            vec![("1".into(), 2), ("b".into(), 3), ("a".into(), 1)]
        );
    }

    #[test]
    fn changed_rows_from_info() {
        assert_eq!(changed_rows("Rows matched: 3  Changed: 2  Warnings: 0"), 2);
        assert_eq!(changed_rows(""), 0);
    }
}
