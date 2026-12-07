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
use std::sync::atomic::{AtomicI32, Ordering};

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

/// The status of the last typed native that failed, 0 when none did: the
/// client bridge writes it, so that a typed native returns its value alone.
static TYPED_STATUS: AtomicI32 = AtomicI32::new(0);

/// The address of the status cell of the typed natives, for the client
/// bridge.
#[doc(hidden)]
#[no_mangle]
pub extern "C" fn fivers_native_status() -> *mut i32 {
    TYPED_STATUS.as_ptr()
}

/// The error of the typed native just called, if it failed. Used by the
/// generated client natives.
#[doc(hidden)]
#[inline]
pub fn typed_status() -> Result<()> {
    let status = TYPED_STATUS.load(Ordering::Relaxed);
    if status == fivers_sys::OK {
        return Ok(());
    }
    TYPED_STATUS.store(fivers_sys::OK, Ordering::Relaxed);
    Err(Error::from_status(status))
}

/// The string a typed native left in the return buffer: `len` is what it
/// returned, -1 for nil. Used by the generated client natives.
#[doc(hidden)]
pub fn typed_string(len: i32) -> Option<String> {
    if len < 0 {
        return None;
    }
    let bytes = read_return_buffer(len as usize);
    Some(
        String::from_utf8(bytes)
            .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()),
    )
}

/// The string result of a typed native: `len` is what it returned, -1 for
/// nil. The bridge wrote it to `text` when it fit, and to the return buffer
/// when it did not. Used by the generated client natives.
#[doc(hidden)]
pub fn typed_text(len: i32, text: &[u8]) -> Option<String> {
    if len < 0 {
        return None;
    }
    let len = len as usize;
    if len > text.len() {
        return typed_string(len as i32);
    }
    Some(match std::str::from_utf8(&text[..len]) {
        Ok(text) => text.to_owned(),
        Err(_) => String::from_utf8_lossy(&text[..len]).into_owned(),
    })
}

thread_local! {
    static RESOURCE_NAME: std::cell::RefCell<Option<Option<String>>> =
        const { std::cell::RefCell::new(None) };
}

/// `GetCurrentResourceName` asked once: the resource of the script's
/// runtime never changes. Used by the generated client natives.
#[doc(hidden)]
pub fn cached_resource_name(
    ask: impl FnOnce() -> Result<Option<String>>,
) -> Result<Option<String>> {
    if let Some(name) = RESOURCE_NAME.with(|cell| cell.borrow().clone()) {
        return Ok(name);
    }
    let name = ask()?;
    RESOURCE_NAME.with(|cell| *cell.borrow_mut() = Some(name.clone()));
    Ok(name)
}

/// A value that a native returns, kept for the rest of a call into the
/// script by [`frame_cached`].
#[doc(hidden)]
pub trait FrameValue: Copy {
    fn to_bits(self) -> u32;
    fn from_bits(bits: u32) -> Self;
}

impl FrameValue for i32 {
    fn to_bits(self) -> u32 {
        self as u32
    }
    fn from_bits(bits: u32) -> Self {
        bits as i32
    }
}

impl FrameValue for f32 {
    fn to_bits(self) -> u32 {
        f32::to_bits(self)
    }
    fn from_bits(bits: u32) -> Self {
        f32::from_bits(bits)
    }
}

/// Natives whose value stands still within a frame of the game.
const FRAME_SLOTS: usize = 4;

thread_local! {
    static FRAME_VALUES: [std::cell::Cell<Option<u32>>; FRAME_SLOTS] =
        const { [const { std::cell::Cell::new(None) }; FRAME_SLOTS] };
}

/// The value of a native that stands still within a frame, such as
/// `GetGameTimer`, asked once per call into the script: the game does not
/// move to the next frame while a script runs. Used by the generated client
/// natives.
#[doc(hidden)]
pub fn frame_cached<T: FrameValue>(slot: usize, ask: impl FnOnce() -> Result<T>) -> Result<T> {
    if let Some(bits) = FRAME_VALUES.with(|values| values[slot].get()) {
        return Ok(T::from_bits(bits));
    }
    let value = ask()?;
    FRAME_VALUES.with(|values| values[slot].set(Some(value.to_bits())));
    Ok(value)
}

/// Forgets the values of [`frame_cached`]; called when the host enters the
/// script.
pub(crate) fn reset_frame_values() {
    FRAME_VALUES.with(|values| values.iter().for_each(|value| value.set(None)));
}

/// Natives of the game's math that the generated client natives compute in
/// Rust: each one gives the same bits as the native, which
/// `/bench_client_check` of benchmarks/client-rust compares in the game.
#[doc(hidden)]
pub mod math {
    /// `VDIST2`, the squared distance, in the order of operations of the
    /// game.
    #[inline]
    pub fn vdist2(x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32) -> f32 {
        let (dx, dy, dz) = (x1 - x2, y1 - y2, z1 - z2);
        dx * dx + dy * dy + dz * dz
    }

    /// `VMAG2`.
    #[inline]
    pub fn vmag2(x: f32, y: f32, z: f32) -> f32 {
        x * x + y * y + z * z
    }

    /// `GET_DISTANCE_BETWEEN_COORDS`: in 3D, or on the ground plane.
    #[inline]
    pub fn distance(x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32, use_z: bool) -> f32 {
        if use_z {
            vdist2(x1, y1, z1, x2, y2, z2).sqrt()
        } else {
            let (dx, dy) = (x1 - x2, y1 - y2);
            (dx * dx + dy * dy).sqrt()
        }
    }

    /// A float to an int as the game converts it (x86 `cvttss2si`): towards
    /// zero, and `i32::MIN` for NaN and for what does not fit, where Rust's
    /// `as` saturates.
    #[inline]
    pub fn to_int(value: f32) -> i32 {
        if value.is_nan() || !(-2147483648.0..2147483648.0).contains(&value) {
            i32::MIN
        } else {
            value as i32
        }
    }

    /// `ROUND`: the floor of `value + 0.5`.
    #[inline]
    pub fn round(value: f32) -> i32 {
        to_int((value + 0.5).floor())
    }

    /// `SQRT`: 0 for what is not above zero, `-0.0` included.
    #[inline]
    pub fn sqrt(value: f32) -> f32 {
        if value > 0.0 {
            value.sqrt()
        } else {
            0.0
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn like_the_game() {
            // What /bench_client_check measured in the game.
            assert_eq!(to_int(2147483648.0), i32::MIN);
            assert_eq!(to_int(1e10), i32::MIN);
            assert_eq!(to_int(f32::INFINITY), i32::MIN);
            assert_eq!(to_int(f32::NAN), i32::MIN);
            assert_eq!(to_int(-2147483648.0), i32::MIN);
            assert_eq!(to_int(-1e10), i32::MIN);
            assert_eq!(to_int(2147483520.0), 2147483520);
            assert_eq!(to_int(-2.5), -2);
            assert_eq!(round(-2.5), -2);
            assert_eq!(round(2.5), 3);
            assert_eq!(round(-770525.5), -770525);
            assert_eq!(sqrt(-4.0).to_bits(), 0.0f32.to_bits());
            assert_eq!(sqrt(-0.0).to_bits(), 0.0f32.to_bits());
            assert_eq!(sqrt(16.0), 4.0);
            assert_eq!(distance(0.0, 0.0, 5.0, 3.0, 4.0, 0.0, false), 5.0);
        }
    }
}

/// What a typed native gives off wasm, where there is no host: zero, with
/// the status of the stub imports, `ERR_STATE`. Used by the generated
/// client natives.
#[doc(hidden)]
#[cold]
pub fn typed_unavailable<T: Default>() -> T {
    TYPED_STATUS.store(fivers_sys::ERR_STATE, Ordering::Relaxed);
    T::default()
}

/// A string parameter of a typed native: its address and length, length -1
/// for nil. Used by the generated client natives.
#[doc(hidden)]
#[inline]
pub fn typed_str(text: Option<&str>) -> (*const u8, i32) {
    match text {
        Some(text) => (text.as_ptr(), text.len() as i32),
        None => (std::ptr::null(), -1),
    }
}

/// The vector at word `at` of the out area of a typed native. Used by the
/// generated client natives.
#[doc(hidden)]
#[inline]
pub fn typed_vector(out: &[u32], at: usize) -> Vector3 {
    Vector3::new(
        f32::from_bits(out[at]),
        f32::from_bits(out[at + 1]),
        f32::from_bits(out[at + 2]),
    )
}

/// `GetHashKey` as the Lua runtime of the client computes it, without
/// calling the game: nil gives 0, and the name is hashed with `HashString`
/// of the FiveM sources, which lowercases ASCII letters and adds each byte
/// as a signed `char`. The result is signed, as in Lua.
#[doc(hidden)]
pub const fn lua_hash_key(name: Option<&str>) -> i32 {
    let Some(name) = name else {
        return 0;
    };
    let bytes = name.as_bytes();
    let mut hash: u32 = 0;
    let mut i = 0;
    while i < bytes.len() {
        // A signed char, sign-extended as C++ adds it to a uint32_t.
        hash = hash.wrapping_add(bytes[i].to_ascii_lowercase() as i8 as i32 as u32);
        hash = hash.wrapping_add(hash << 10);
        hash ^= hash >> 6;
        i += 1;
    }
    hash = hash.wrapping_add(hash << 3);
    hash ^= hash >> 11;
    hash = hash.wrapping_add(hash << 15);
    hash as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lua_hash_key_matches_lua() {
        // GetHashKey('adder') in a Lua client script.
        assert_eq!(lua_hash_key(Some("adder")), -1216765807);
        assert_eq!(lua_hash_key(Some("ADDER")), -1216765807);
        assert_eq!(lua_hash_key(None), 0);
        // ASCII names hash as joaat; other bytes are signed, unlike joaat.
        assert_eq!(
            lua_hash_key(Some("prop_bench_01a")),
            crate::args::joaat("prop_bench_01a") as i32
        );
        assert_ne!(
            lua_hash_key(Some("caffè")),
            crate::args::joaat("caffè") as i32
        );
    }

    #[test]
    fn typed_helpers() {
        assert_eq!(typed_str(None).1, -1);
        let (ptr, len) = typed_str(Some("abc"));
        assert_eq!(len, 3);
        assert!(!ptr.is_null());
        let out = [1.0f32.to_bits(), 2.5f32.to_bits(), (-3.0f32).to_bits(), 7];
        assert_eq!(typed_vector(&out, 0), Vector3::new(1.0, 2.5, -3.0));
        assert_eq!(typed_unavailable::<i32>(), 0);
        assert!(matches!(
            typed_status(),
            Err(Error::Abi {
                code: fivers_sys::ERR_STATE,
                ..
            })
        ));
        assert!(typed_status().is_ok());
    }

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
