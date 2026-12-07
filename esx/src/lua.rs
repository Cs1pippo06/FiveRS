// SPDX-License-Identifier: GPL-3.0-only
//! Values as Lua 5.4 sees them: numbers that are integers or floats, the
//! conversions of `tonumber` and `tostring`, and tables as MessagePack maps.
//!
//! es_extended is a Lua resource, and other resources see its values through
//! MessagePack. Following the rules of Lua keeps what they receive the same:
//! an integer stays an integer, `math.floor` gives an integer when it can.

use fivers::{FuncRef, Value};

/// A Lua number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Num {
    Int(i64),
    Float(f64),
}

impl Num {
    /// The number of a value of type number.
    pub fn of(value: &Value) -> Option<Num> {
        match value {
            Value::Integer(i) => i
                .as_i64()
                .map(Num::Int)
                .or_else(|| i.as_u64().map(|u| Num::Float(u as f64))),
            Value::F64(f) => Some(Num::Float(*f)),
            Value::F32(f) => Some(Num::Float(*f as f64)),
            _ => None,
        }
    }

    /// `tonumber(value)`: numbers, and strings that read as numbers.
    pub fn parse(value: &Value) -> Option<Num> {
        match value {
            Value::String(s) => s.as_str().and_then(parse_number),
            other => Num::of(other),
        }
    }

    pub fn f(self) -> f64 {
        match self {
            Num::Int(i) => i as f64,
            Num::Float(f) => f,
        }
    }

    pub fn value(self) -> Value {
        match self {
            Num::Int(i) => Value::from(i),
            Num::Float(f) => Value::F64(f),
        }
    }

    pub fn add(self, other: Num) -> Num {
        match (self, other) {
            (Num::Int(a), Num::Int(b)) => Num::Int(a.wrapping_add(b)),
            (a, b) => Num::Float(a.f() + b.f()),
        }
    }

    pub fn sub(self, other: Num) -> Num {
        match (self, other) {
            (Num::Int(a), Num::Int(b)) => Num::Int(a.wrapping_sub(b)),
            (a, b) => Num::Float(a.f() - b.f()),
        }
    }

    pub fn mul(self, other: Num) -> Num {
        match (self, other) {
            (Num::Int(a), Num::Int(b)) => Num::Int(a.wrapping_mul(b)),
            (a, b) => Num::Float(a.f() * b.f()),
        }
    }

    /// `a < b`, with the exact comparison of Lua between integers and floats.
    pub fn lt(self, other: Num) -> bool {
        match (self, other) {
            (Num::Int(a), Num::Int(b)) => a < b,
            (a, b) => a.f() < b.f(),
        }
    }

    pub fn le(self, other: Num) -> bool {
        match (self, other) {
            (Num::Int(a), Num::Int(b)) => a <= b,
            (a, b) => a.f() <= b.f(),
        }
    }

    pub fn eq(self, other: Num) -> bool {
        match (self, other) {
            (Num::Int(a), Num::Int(b)) => a == b,
            (a, b) => a.f() == b.f(),
        }
    }
}

impl From<i64> for Num {
    fn from(i: i64) -> Num {
        Num::Int(i)
    }
}

/// `math.floor(x)`: an integer when it fits, as in Lua.
pub fn floor(x: f64) -> Num {
    let f = x.floor();
    if f.is_finite() && (-9.223_372_036_854_776e18..9.223_372_036_854_776e18).contains(&f) {
        Num::Int(f as i64)
    } else {
        Num::Float(f)
    }
}

/// `math.floor(n + 0.5)`, the rounding of `ESX.Math.Round`.
pub fn round(n: Num) -> Num {
    match n {
        Num::Int(i) if i.unsigned_abs() < (1 << 53) => Num::Int(i),
        n => floor(n.f() + 0.5),
    }
}

/// `ESX.Math.Round(value)`: an error for a value that is not a number, as
/// xLib.verify raises.
pub fn esx_round(value: &Value) -> Result<Num, String> {
    match Num::of(value) {
        Some(n) => Ok(round(n)),
        None => Err(format!(
            "[xLib] Couldn't match {} to type number",
            tostring(value)
        )),
    }
}

/// The number in a string, as `tonumber` reads it: decimal, with a sign,
/// a fraction and an exponent, or hexadecimal.
pub fn parse_number(s: &str) -> Option<Num> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let (negative, body) = match t.as_bytes()[0] {
        b'-' => (true, &t[1..]),
        b'+' => (false, &t[1..]),
        _ => (false, t),
    };
    if let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        if !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            let mut v: u64 = 0;
            for b in hex.bytes() {
                v = v
                    .wrapping_mul(16)
                    .wrapping_add((b as char).to_digit(16).unwrap() as u64);
            }
            let i = v as i64;
            return Some(Num::Int(if negative { i.wrapping_neg() } else { i }));
        }
        return None;
    }
    if body.bytes().all(|b| b.is_ascii_digit()) && !body.is_empty() {
        if let Ok(i) = t.parse::<i64>() {
            return Some(Num::Int(i));
        }
        return t.parse::<f64>().ok().map(Num::Float);
    }
    let valid = body
        .bytes()
        .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-'));
    if !valid || body.starts_with(['e', 'E']) || body == "." {
        return None;
    }
    t.parse::<f64>().ok().map(Num::Float)
}

/// A float as Lua writes it, `%.14g`, with `.0` on integral values.
pub fn format_float(f: f64) -> String {
    if f.is_nan() {
        return if f.is_sign_negative() {
            "-nan".into()
        } else {
            "nan".into()
        };
    }
    if f.is_infinite() {
        return if f > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let mut text = format_g(f, 14);
    if !text.contains(['.', 'e', 'n', 'i']) {
        text.push_str(".0");
    }
    text
}

/// C's `%.<precision>g`.
fn format_g(f: f64, precision: usize) -> String {
    if f == 0.0 {
        return if f.is_sign_negative() {
            "-0".into()
        } else {
            "0".into()
        };
    }
    let exponent = f.abs().log10().floor() as i32;
    let scientific = format!("{:.*e}", precision - 1, f);
    // The exponent after rounding to the precision.
    let (mantissa, exp) = scientific.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap_or(exponent);
    if exp < -4 || exp >= precision as i32 {
        let mantissa = trim_zeros(mantissa);
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{mantissa}e{sign}{:02}", exp.abs())
    } else {
        let decimals = (precision as i32 - 1 - exp).max(0) as usize;
        trim_zeros(&format!("{:.*}", decimals, f)).to_string()
    }
}

fn trim_zeros(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    }
}

/// `tostring(value)` for the values that travel in MessagePack.
pub fn tostring(value: &Value) -> String {
    match value {
        Value::Nil => "nil".into(),
        Value::Boolean(b) => b.to_string(),
        Value::String(s) => s.as_str().unwrap_or("").to_string(),
        Value::Integer(_) | Value::F32(_) | Value::F64(_) => match Num::of(value) {
            Some(Num::Int(i)) => i.to_string(),
            Some(Num::Float(f)) => format_float(f),
            None => String::new(),
        },
        Value::Ext(10 | 11, _) => "function".into(),
        Value::Ext(_, _) => type_name(value).into(),
        _ => "table".into(),
    }
}

/// `type(value)`.
pub fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Nil => "nil",
        Value::Boolean(_) => "boolean",
        Value::Integer(_) | Value::F32(_) | Value::F64(_) => "number",
        Value::String(_) | Value::Binary(_) => "string",
        Value::Ext(10 | 11, _) => "function",
        Value::Ext(20, _) => "vector2",
        Value::Ext(21, _) => "vector3",
        Value::Ext(22, _) => "vector4",
        Value::Ext(23, _) => "quat",
        _ => "table",
    }
}

/// Everything but nil and false is true.
pub fn truthy(value: &Value) -> bool {
    !matches!(value, Value::Nil | Value::Boolean(false))
}

pub fn s(text: impl Into<String>) -> Value {
    Value::String(text.into().into())
}

pub fn str_of(value: &Value) -> Option<&str> {
    match value {
        Value::String(s) => s.as_str(),
        _ => None,
    }
}

/// A table with string keys. A nil value leaves its key out, as in Lua.
pub fn obj(pairs: Vec<(&str, Value)>) -> Value {
    Value::Map(
        pairs
            .into_iter()
            .filter(|(_, v)| !v.is_nil())
            .map(|(k, v)| (s(k), v))
            .collect(),
    )
}

thread_local! {
    static RANDOM: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// `math.random(low, high)`.
pub fn random(low: u32, high: u32) -> u32 {
    RANDOM.with(|r| {
        let mut x = r.get();
        if x == 0 {
            x = fivers::natives::server::get_game_timer() as u64 ^ 0x9E37_79B9_7F4A_7C15;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        r.set(x);
        low + (x % (high - low + 1) as u64) as u32
    })
}

/// An empty table, packed as Lua packs `{}`.
pub fn empty() -> Value {
    Value::Array(Vec::new())
}

fn key_matches(key: &Value, name: &str) -> bool {
    matches!(key, Value::String(s) if s.as_str() == Some(name))
}

/// `t[name]` for a string key.
pub fn get<'a>(table: &'a Value, name: &str) -> Option<&'a Value> {
    match table {
        Value::Map(pairs) => pairs
            .iter()
            .find(|(k, _)| key_matches(k, name))
            .map(|(_, v)| v)
            .filter(|v| !v.is_nil()),
        _ => None,
    }
}

pub fn get_mut<'a>(table: &'a mut Value, name: &str) -> Option<&'a mut Value> {
    match table {
        Value::Map(pairs) => pairs
            .iter_mut()
            .find(|(k, _)| key_matches(k, name))
            .map(|(_, v)| v),
        _ => None,
    }
}

/// `t[name] = value`; nil removes the key. An empty array becomes a map, as
/// an empty Lua table that gets a key.
pub fn set(table: &mut Value, name: &str, value: Value) {
    if let Value::Array(items) = table {
        if items.is_empty() {
            *table = Value::Map(Vec::new());
        }
    }
    if let Value::Map(pairs) = table {
        if value.is_nil() {
            pairs.retain(|(k, _)| !key_matches(k, name));
        } else if let Some(slot) = pairs.iter_mut().find(|(k, _)| key_matches(k, name)) {
            slot.1 = value;
        } else {
            pairs.push((s(name), value));
        }
    }
}

/// `t[key]` for any key, as Lua compares them: an integer and an integral
/// float are the same key.
pub fn get_key<'a>(table: &'a Value, key: &Value) -> Option<&'a Value> {
    match table {
        Value::Map(pairs) => pairs
            .iter()
            .find(|(k, _)| same_key(k, key))
            .map(|(_, v)| v)
            .filter(|v| !v.is_nil()),
        Value::Array(items) => match Num::of(key) {
            Some(n) if n.f().fract() == 0.0 && n.f() >= 1.0 => {
                items.get(n.f() as usize - 1).filter(|v| !v.is_nil())
            }
            _ => None,
        },
        _ => None,
    }
}

pub fn same_key(a: &Value, b: &Value) -> bool {
    match (Num::of(a), Num::of(b)) {
        (Some(x), Some(y)) => x.eq(y),
        _ => a == b,
    }
}

/// The pairs of a table, arrays with their 1-based keys.
pub fn pairs(table: &Value) -> Vec<(Value, &Value)> {
    match table {
        Value::Map(pairs) => pairs
            .iter()
            .filter(|(_, v)| !v.is_nil())
            .map(|(k, v)| (k.clone(), v))
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .filter(|(_, v)| !v.is_nil())
            .map(|(i, v)| (Value::from(i as i64 + 1), v))
            .collect(),
        _ => Vec::new(),
    }
}

/// The items of a sequence, `ipairs`.
pub fn ipairs(table: &Value) -> Vec<&Value> {
    match table {
        Value::Array(items) => items.iter().take_while(|v| !v.is_nil()).collect(),
        Value::Map(_) => {
            let mut out = Vec::new();
            let mut i = 1i64;
            while let Some(v) = get_key(table, &Value::from(i)) {
                out.push(v);
                i += 1;
            }
            out
        }
        _ => Vec::new(),
    }
}

/// A function reference in a value.
pub fn func(value: &Value) -> Option<FuncRef> {
    match value {
        Value::Ext(10 | 11, bytes) => std::str::from_utf8(bytes)
            .ok()
            .map(FuncRef::from_ref_string),
        _ => None,
    }
}

/// The value of a function reference string.
pub fn func_value(ref_string: &str) -> Value {
    Value::Ext(10, ref_string.as_bytes().to_vec())
}

/// The x, y, z of a vector3 or vector4.
pub fn vector(value: &Value) -> Option<Vec<f32>> {
    match value {
        Value::Ext(20..=23, bytes) if bytes.len() % 4 == 0 => Some(
            bytes
                .chunks_exact(4)
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect(),
        ),
        _ => None,
    }
}

pub fn vector3(x: f64, y: f64, z: f64) -> Value {
    let mut bytes = Vec::with_capacity(12);
    for c in [x, y, z] {
        bytes.extend_from_slice(&(c as f32).to_le_bytes());
    }
    Value::Ext(21, bytes)
}

pub fn vector4(x: f64, y: f64, z: f64, w: f64) -> Value {
    let mut bytes = Vec::with_capacity(16);
    for c in [x, y, z, w] {
        bytes.extend_from_slice(&(c as f32).to_le_bytes());
    }
    Value::Ext(22, bytes)
}

/// `#t` of a sequence.
pub fn len(table: &Value) -> usize {
    ipairs(table).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(round(Num::Float(2.5)), Num::Int(3));
        assert_eq!(round(Num::Float(-2.5)), Num::Int(-2));
        assert_eq!(round(Num::Int(7)), Num::Int(7));
        assert_eq!(parse_number("12"), Some(Num::Int(12)));
        assert_eq!(parse_number(" 1.5 "), Some(Num::Float(1.5)));
        assert_eq!(parse_number("0x10"), Some(Num::Int(16)));
        assert_eq!(parse_number("1e3"), Some(Num::Float(1000.0)));
        assert_eq!(parse_number("abc"), None);
        assert_eq!(parse_number(""), None);
        assert_eq!(format_float(1.0), "1.0");
        assert_eq!(format_float(1.5), "1.5");
        assert_eq!(format_float(1e20), "1e+20");
        assert_eq!(format_float(0.1), "0.1");
        assert_eq!(format_float(222.2027), "222.2027");
        assert_eq!(tostring(&Value::from(5)), "5");
    }

    #[test]
    fn tables() {
        let mut t = empty();
        set(&mut t, "a", Value::from(1));
        assert_eq!(get(&t, "a"), Some(&Value::from(1)));
        set(&mut t, "a", Value::Nil);
        assert_eq!(get(&t, "a"), None);
    }
}
