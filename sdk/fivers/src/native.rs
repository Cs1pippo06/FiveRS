//! Native calls: the argument builder and the results of `invoke`.
//!
//! The generated wrappers in [`crate::natives`] use this module; scripts can
//! use it directly to call a native that has no wrapper yet:
//!
//! ```ignore
//! use fivers::native::{NativeCall, ResultKind};
//!
//! let mut call = NativeCall::new();
//! call.str("sv_hostname").str("default");
//! let name = call.invoke(0x6ccd2564, ResultKind::String)?.string();
//! ```

use std::fmt;
use std::marker::PhantomData;
use std::mem::MaybeUninit;

use fivers_sys::{ArgRecord, ResultRecord};
use serde::de::DeserializeOwned;

use crate::error::{Error, Result};
use crate::types::Vector3;

/// Largest error message read from the return buffer.
const MAX_ERROR_LEN: usize = 4096;

/// Kind of the primary result of a native.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ResultKind {
    Void = fivers_sys::KIND_VOID,
    Int = fivers_sys::KIND_INT,
    Long = fivers_sys::KIND_LONG,
    Float = fivers_sys::KIND_FLOAT,
    Vector3 = fivers_sys::KIND_VECTOR3,
    String = fivers_sys::KIND_STRING,
    Object = fivers_sys::KIND_OBJECT,
}

/// Arguments of one native call. Strings and byte arrays are borrowed until
/// the call, so they stay valid while the host copies them.
pub struct NativeCall<'a> {
    // Only the first `len` records are initialized: a call does not clear
    // the slots it does not use.
    args: [MaybeUninit<ArgRecord>; fivers_sys::MAX_ARGS],
    len: usize,
    outs: usize,
    overflow: bool,
    _borrows: PhantomData<&'a [u8]>,
}

impl Default for NativeCall<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> NativeCall<'a> {
    /// An empty argument list.
    pub fn new() -> Self {
        NativeCall {
            args: [MaybeUninit::uninit(); fivers_sys::MAX_ARGS],
            len: 0,
            outs: 0,
            overflow: false,
            _borrows: PhantomData,
        }
    }

    /// Number of argument slots used so far.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether no argument was pushed.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn push(&mut self, tag: u32, len: u32, value: u64) -> &mut Self {
        if self.len == fivers_sys::MAX_ARGS {
            self.overflow = true;
        } else {
            self.args[self.len] = MaybeUninit::new(ArgRecord { tag, len, value });
            self.len += 1;
        }

        self
    }

    fn push_out(&mut self, tag: u32, value: u64) -> &mut Self {
        if self.outs == fivers_sys::MAX_OUT_PARAMS {
            self.overflow = true;
            return self;
        }

        self.outs += 1;
        self.push(tag, 0, value)
    }

    /// An integer argument. Also used for entity handles, hashes and nil (0).
    pub fn int(&mut self, value: i64) -> &mut Self {
        self.push(fivers_sys::TAG_INT, 0, value as u64)
    }

    /// A boolean argument, sent as 0 or 1.
    pub fn bool(&mut self, value: bool) -> &mut Self {
        self.int(value as i64)
    }

    /// A float argument.
    pub fn float(&mut self, value: f32) -> &mut Self {
        self.push(fivers_sys::TAG_FLOAT, 0, value.to_bits() as u64)
    }

    /// A vector argument: three consecutive floats, as in Lua.
    pub fn vector3(&mut self, value: Vector3) -> &mut Self {
        self.float(value.x).float(value.y).float(value.z)
    }

    /// A string argument. The host copies it and adds the NUL terminator.
    pub fn str(&mut self, value: &'a str) -> &mut Self {
        self.bytes(value.as_bytes())
    }

    /// A string argument that may be nil. Nil is sent as the integer 0, as
    /// Lua sends `nil`.
    pub fn str_opt(&mut self, value: Option<&'a str>) -> &mut Self {
        match value {
            Some(value) => self.str(value),
            None => self.int(0),
        }
    }

    /// A byte array, sent like a string. Interior NULs are kept; this is how
    /// MessagePack payloads reach natives such as `TRIGGER_EVENT_INTERNAL`.
    pub fn bytes(&mut self, value: &'a [u8]) -> &mut Self {
        match u32::try_from(value.len()) {
            Ok(len) => self.push(fivers_sys::TAG_STRING, len, value.as_ptr() as usize as u64),
            Err(_) => {
                self.overflow = true;
                self
            }
        }
    }

    /// An int out-param, initialised with `initial`.
    pub fn out_int(&mut self, initial: i32) -> &mut Self {
        self.push_out(fivers_sys::TAG_OUT_INT, initial as u32 as u64)
    }

    /// A float out-param, initialised with `initial`.
    pub fn out_float(&mut self, initial: f32) -> &mut Self {
        self.push_out(fivers_sys::TAG_OUT_FLOAT, initial.to_bits() as u64)
    }

    /// A vector out-param, initialised to zero.
    pub fn out_vector(&mut self) -> &mut Self {
        self.push_out(fivers_sys::TAG_OUT_VECTOR, 0)
    }

    /// The argument records pushed so far.
    pub fn records(&self) -> &[ArgRecord] {
        // SAFETY: the first `len` records were written by `push`, and
        // `MaybeUninit<ArgRecord>` has the layout of `ArgRecord`.
        unsafe { std::slice::from_raw_parts(self.args.as_ptr().cast::<ArgRecord>(), self.len) }
    }

    /// Calls the native `hash`. The results hold the primary result first,
    /// unless `kind` is [`ResultKind::Void`], then the out-params in argument
    /// order.
    pub fn invoke(&self, hash: u64, kind: ResultKind) -> Result<Results> {
        if self.overflow {
            return Err(Error::Abi {
                code: fivers_sys::ERR_ARGS,
                message: format!(
                    "native 0x{hash:x}: more than {} arguments or {} out-params",
                    fivers_sys::MAX_ARGS,
                    fivers_sys::MAX_OUT_PARAMS
                ),
            });
        }

        let mut results = Results {
            records: [MaybeUninit::uninit(); fivers_sys::MAX_OUT_PARAMS + 1],
            count: self.outs + usize::from(kind != ResultKind::Void),
            data: None,
        };

        // SAFETY: the first `len` argument records are initialized, and they
        // and the borrowed strings live until the call returns; the result
        // array has room for MAX_OUT_PARAMS + 1 records, more than the host
        // writes. On success the host has written exactly `count` records.
        let status = unsafe {
            fivers_sys::invoke(
                hash,
                self.args.as_ptr().cast(),
                self.len as i32,
                kind as i32,
                results.records.as_mut_ptr().cast(),
            )
        };

        if status != fivers_sys::OK {
            return Err(Error::from_status(status));
        }

        if matches!(kind, ResultKind::String | ResultKind::Object) {
            let len = results.record(0).len;

            if len != fivers_sys::NULL_STRING {
                results.data = Some(read_return_buffer(len as usize));
            }
        }

        Ok(results)
    }
}

/// Results of a native call.
#[derive(Clone)]
pub struct Results {
    // Only the first `count` records are initialized.
    records: [MaybeUninit<ResultRecord>; fivers_sys::MAX_OUT_PARAMS + 1],
    count: usize,
    data: Option<Vec<u8>>,
}

impl fmt::Debug for Results {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let records: Vec<&ResultRecord> = (0..self.count).map(|i| self.record(i)).collect();
        f.debug_struct("Results")
            .field("records", &records)
            .field("data", &self.data)
            .finish()
    }
}

impl Results {
    /// Results made of the given records, for tests and custom invokers.
    pub fn from_records(records: &[ResultRecord], data: Option<Vec<u8>>) -> Self {
        let mut all = [MaybeUninit::uninit(); fivers_sys::MAX_OUT_PARAMS + 1];
        let count = records.len().min(all.len());

        for (slot, record) in all.iter_mut().zip(&records[..count]) {
            *slot = MaybeUninit::new(*record);
        }

        Results {
            records: all,
            count,
            data,
        }
    }

    fn record(&self, index: usize) -> &ResultRecord {
        assert!(index < self.count, "native result {index} does not exist");
        // SAFETY: the first `count` records are initialized, by the host or
        // by `from_records`.
        unsafe { self.records[index].assume_init_ref() }
    }

    /// Number of result records.
    pub fn len(&self) -> usize {
        self.count
    }

    /// Whether there are no results.
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    fn payload(&self, index: usize) -> &[u8; 16] {
        &self.record(index).payload
    }

    /// The `i32` in record `index`.
    pub fn int(&self, index: usize) -> i32 {
        let p = self.payload(index);
        i32::from_le_bytes([p[0], p[1], p[2], p[3]])
    }

    /// The `i64` in record `index`.
    pub fn long(&self, index: usize) -> i64 {
        let p = self.payload(index);
        let mut bytes = [0; 8];
        bytes.copy_from_slice(&p[..8]);
        i64::from_le_bytes(bytes)
    }

    /// The `f32` in record `index`.
    pub fn float(&self, index: usize) -> f32 {
        let p = self.payload(index);
        f32::from_le_bytes([p[0], p[1], p[2], p[3]])
    }

    /// The boolean in record `index`: the int compared with zero.
    pub fn bool(&self, index: usize) -> bool {
        self.int(index) != 0
    }

    /// The vector in record `index`.
    pub fn vector3(&self, index: usize) -> Vector3 {
        let p = self.payload(index);
        let f = |i: usize| f32::from_le_bytes([p[i], p[i + 1], p[i + 2], p[i + 3]]);
        Vector3::new(f(0), f(4), f(8))
    }

    /// The string result, or `None` for a null pointer. Invalid UTF-8 is
    /// replaced with U+FFFD.
    pub fn string(&self) -> Option<String> {
        self.data
            .as_deref()
            .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
    }

    /// The raw bytes of a string or object result.
    pub fn bytes(&self) -> Option<&[u8]> {
        self.data.as_deref()
    }

    /// Decodes the MessagePack object result.
    pub fn object<T: DeserializeOwned>(&self) -> Result<T> {
        let bytes = self.data.as_deref().unwrap_or(&[0xC0]);
        crate::msgpack::unpack(bytes)
    }
}

/// Copies `len` bytes of the return buffer.
pub(crate) fn read_return_buffer(len: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; len];

    // SAFETY: `bytes` has room for `len` bytes.
    let copied = unsafe { fivers_sys::ret_read(bytes.as_mut_ptr(), len as i32) };
    bytes.truncate(copied.max(0) as usize);
    bytes
}

/// The error message in the return buffer.
pub(crate) fn read_error() -> String {
    String::from_utf8_lossy(&read_return_buffer(MAX_ERROR_LEN)).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(kind: u32, payload: &[u8]) -> ResultRecord {
        let mut r = ResultRecord {
            kind,
            ..Default::default()
        };
        r.payload[..payload.len()].copy_from_slice(payload);
        r
    }

    #[test]
    fn records() {
        let text = String::from("abc");
        let bytes = [1u8, 0, 2];
        let mut call = NativeCall::new();
        call.int(-1)
            .bool(true)
            .float(1.5)
            .str(&text)
            .bytes(&bytes)
            .str_opt(None)
            .out_int(-2)
            .out_float(2.0)
            .out_vector()
            .vector3(Vector3::new(1.0, 2.0, 3.0));

        let r = call.records();
        assert_eq!(r.len(), 12);
        assert_eq!((r[0].tag, r[0].value), (fivers_sys::TAG_INT, u64::MAX));
        assert_eq!(r[1].value, 1);
        assert_eq!(
            (r[2].tag, r[2].value),
            (fivers_sys::TAG_FLOAT, 1.5f32.to_bits() as u64)
        );
        assert_eq!((r[3].tag, r[3].len), (fivers_sys::TAG_STRING, 3));
        assert_eq!(r[3].value, text.as_ptr() as usize as u64);
        assert_eq!((r[4].tag, r[4].len), (fivers_sys::TAG_STRING, 3));
        assert_eq!((r[5].tag, r[5].value), (fivers_sys::TAG_INT, 0));
        assert_eq!(
            (r[6].tag, r[6].value),
            (fivers_sys::TAG_OUT_INT, 0xFFFF_FFFE)
        );
        assert_eq!(r[7].tag, fivers_sys::TAG_OUT_FLOAT);
        assert_eq!((r[8].tag, r[8].value), (fivers_sys::TAG_OUT_VECTOR, 0));
        assert_eq!(r[11].value, 3.0f32.to_bits() as u64);
    }

    #[test]
    fn limits() {
        let mut call = NativeCall::new();
        for _ in 0..fivers_sys::MAX_ARGS {
            call.int(0);
        }
        assert!(!call.overflow);
        call.int(0);
        assert!(call.overflow);
        assert!(matches!(
            call.invoke(1, ResultKind::Void),
            Err(Error::Abi {
                code: fivers_sys::ERR_ARGS,
                ..
            })
        ));

        let mut call = NativeCall::new();
        for _ in 0..fivers_sys::MAX_OUT_PARAMS {
            call.out_int(0);
        }
        assert!(!call.overflow);
        call.out_float(0.0);
        assert!(call.overflow);
    }

    #[test]
    fn host_unavailable_off_wasm() {
        // The stub import returns ERR_STATE with an empty message.
        let err = NativeCall::new().invoke(1, ResultKind::Int).unwrap_err();
        assert_eq!(
            err,
            Error::Abi {
                code: fivers_sys::ERR_STATE,
                message: String::new()
            }
        );
    }

    #[test]
    fn decode() {
        let mut v = [0u8; 12];
        v[..4].copy_from_slice(&1.0f32.to_le_bytes());
        v[4..8].copy_from_slice(&2.0f32.to_le_bytes());
        v[8..].copy_from_slice(&(-3.5f32).to_le_bytes());

        let results = Results::from_records(
            &[
                record(fivers_sys::KIND_INT, &(-7i32).to_le_bytes()),
                record(fivers_sys::KIND_LONG, &(1i64 << 40).to_le_bytes()),
                record(fivers_sys::KIND_FLOAT, &0.25f32.to_le_bytes()),
                record(fivers_sys::KIND_VECTOR3, &v),
                record(fivers_sys::KIND_INT, &2i32.to_le_bytes()),
            ],
            Some(b"hi\xff".to_vec()),
        );

        assert_eq!(results.len(), 5);
        assert_eq!(results.int(0), -7);
        assert_eq!(results.long(1), 1 << 40);
        assert_eq!(results.float(2), 0.25);
        assert_eq!(results.vector3(3), Vector3::new(1.0, 2.0, -3.5));
        assert!(results.bool(4));
        assert!(!results.bool(0) || results.int(0) != 0);
        assert_eq!(results.string().as_deref(), Some("hi\u{fffd}"));
        assert_eq!(Results::from_records(&[], None).string(), None);
    }

    #[test]
    #[should_panic(expected = "does not exist")]
    fn missing_record() {
        Results::from_records(&[], None).int(0);
    }
}
