//! Pieces of the MySQL client/server protocol: integers, length-encoded
//! values and the constants this client uses.

pub const CLIENT_LONG_PASSWORD: u32 = 0x1;
pub const CLIENT_FOUND_ROWS: u32 = 0x2;
pub const CLIENT_LONG_FLAG: u32 = 0x4;
pub const CLIENT_CONNECT_WITH_DB: u32 = 0x8;
pub const CLIENT_IGNORE_SPACE: u32 = 0x100;
pub const CLIENT_PROTOCOL_41: u32 = 0x200;
pub const CLIENT_TRANSACTIONS: u32 = 0x2000;
pub const CLIENT_SECURE_CONNECTION: u32 = 0x8000;
pub const CLIENT_MULTI_RESULTS: u32 = 0x20000;
pub const CLIENT_PS_MULTI_RESULTS: u32 = 0x40000;
pub const CLIENT_PLUGIN_AUTH: u32 = 0x80000;
pub const CLIENT_PLUGIN_AUTH_LENENC_DATA: u32 = 0x200000;
pub const CLIENT_SESSION_TRACK: u32 = 0x800000;
pub const CLIENT_DEPRECATE_EOF: u32 = 0x1000000;

pub const SERVER_MORE_RESULTS_EXISTS: u16 = 0x8;

pub const COM_QUERY: u8 = 0x03;
pub const COM_STMT_PREPARE: u8 = 0x16;
pub const COM_STMT_EXECUTE: u8 = 0x17;
pub const COM_STMT_CLOSE: u8 = 0x19;

/// utf8mb4_unicode_ci, the default of mysql2.
pub const CHARSET_UTF8MB4_UNICODE_CI: u8 = 224;
/// The charset of binary columns.
pub const CHARSET_BINARY: u16 = 63;

pub const FLAG_UNSIGNED: u16 = 0x20;

// Column types.
pub const T_DECIMAL: u8 = 0;
pub const T_TINY: u8 = 1;
pub const T_SHORT: u8 = 2;
pub const T_LONG: u8 = 3;
pub const T_FLOAT: u8 = 4;
pub const T_DOUBLE: u8 = 5;
pub const T_NULL: u8 = 6;
pub const T_TIMESTAMP: u8 = 7;
pub const T_LONGLONG: u8 = 8;
pub const T_INT24: u8 = 9;
pub const T_DATE: u8 = 10;
pub const T_TIME: u8 = 11;
pub const T_DATETIME: u8 = 12;
pub const T_YEAR: u8 = 13;
pub const T_NEWDATE: u8 = 14;
pub const T_BIT: u8 = 16;
pub const T_TIMESTAMP2: u8 = 17;
pub const T_DATETIME2: u8 = 18;
pub const T_TIME2: u8 = 19;
pub const T_JSON: u8 = 245;
pub const T_NEWDECIMAL: u8 = 246;
pub const T_TINY_BLOB: u8 = 249;
pub const T_MEDIUM_BLOB: u8 = 250;
pub const T_LONG_BLOB: u8 = 251;
pub const T_BLOB: u8 = 252;
pub const T_VAR_STRING: u8 = 253;
pub const T_GEOMETRY: u8 = 255;

/// Reads a packet payload front to back. Reading past the end gives zeros
/// and empty spans, and sets `short`, so a malformed packet cannot panic.
pub struct Reader<'a> {
    pub buf: &'a [u8],
    pub pos: usize,
    pub short: bool,
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Reader {
            buf,
            pos: 0,
            short: false,
        }
    }

    pub fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }

    pub fn take(&mut self, n: usize) -> &'a [u8] {
        if self.remaining() < n {
            self.short = true;
            let rest = &self.buf[self.pos.min(self.buf.len())..];
            self.pos = self.buf.len();
            return rest;
        }
        let span = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        span
    }

    pub fn skip(&mut self, n: usize) {
        self.take(n);
    }

    pub fn u8(&mut self) -> u8 {
        self.take(1).first().copied().unwrap_or(0)
    }

    pub fn u16(&mut self) -> u16 {
        let b = self.take(2);
        if b.len() < 2 {
            return 0;
        }
        u16::from_le_bytes([b[0], b[1]])
    }

    pub fn u24(&mut self) -> u32 {
        let b = self.take(3);
        if b.len() < 3 {
            return 0;
        }
        u32::from_le_bytes([b[0], b[1], b[2], 0])
    }

    pub fn u32(&mut self) -> u32 {
        let b = self.take(4);
        if b.len() < 4 {
            return 0;
        }
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }

    pub fn u64(&mut self) -> u64 {
        let b = self.take(8);
        if b.len() < 8 {
            return 0;
        }
        u64::from_le_bytes(b.try_into().unwrap_or([0; 8]))
    }

    /// A length-encoded integer; `None` for the NULL marker (0xFB).
    pub fn lenenc(&mut self) -> Option<u64> {
        match self.u8() {
            0xFB => None,
            0xFC => Some(u64::from(self.u16())),
            0xFD => Some(u64::from(self.u24())),
            0xFE => Some(self.u64()),
            n => Some(u64::from(n)),
        }
    }

    pub fn lenenc_int(&mut self) -> u64 {
        self.lenenc().unwrap_or(0)
    }

    /// A length-encoded string; `None` for NULL.
    pub fn lenenc_bytes(&mut self) -> Option<&'a [u8]> {
        let len = self.lenenc()?;
        Some(self.take(usize::try_from(len).unwrap_or(usize::MAX)))
    }

    /// Bytes up to the next NUL, which is skipped.
    pub fn nul_bytes(&mut self) -> &'a [u8] {
        let rest = &self.buf[self.pos.min(self.buf.len())..];
        match rest.iter().position(|&b| b == 0) {
            Some(end) => {
                self.pos += end + 1;
                &rest[..end]
            }
            None => {
                self.pos = self.buf.len();
                rest
            }
        }
    }

    pub fn rest(&mut self) -> &'a [u8] {
        let rest = &self.buf[self.pos.min(self.buf.len())..];
        self.pos = self.buf.len();
        rest
    }
}

pub fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

pub fn put_lenenc(out: &mut Vec<u8>, v: u64) {
    if v < 251 {
        out.push(v as u8);
    } else if v < 0x1_0000 {
        out.push(0xFC);
        out.extend_from_slice(&(v as u16).to_le_bytes());
    } else if v < 0x100_0000 {
        out.push(0xFD);
        out.extend_from_slice(&(v as u32).to_le_bytes()[..3]);
    } else {
        out.push(0xFE);
        out.extend_from_slice(&v.to_le_bytes());
    }
}

pub fn put_lenenc_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    put_lenenc(out, bytes.len() as u64);
    out.extend_from_slice(bytes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lenenc_round_trip() {
        for v in [
            0u64,
            250,
            251,
            65535,
            65536,
            0xFF_FFFF,
            0x100_0000,
            u64::MAX,
        ] {
            let mut out = Vec::new();
            put_lenenc(&mut out, v);
            assert_eq!(Reader::new(&out).lenenc(), Some(v), "{v}");
        }
        assert_eq!(Reader::new(&[0xFB]).lenenc(), None);
    }

    #[test]
    fn short_reads_do_not_panic() {
        let mut r = Reader::new(&[0xFE, 1, 2]);
        assert_eq!(r.lenenc(), Some(0));
        assert!(r.short);
        assert_eq!(r.u32(), 0);
        assert_eq!(r.nul_bytes(), b"");
    }
}
