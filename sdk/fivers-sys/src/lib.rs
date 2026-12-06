//! Raw bindings to the FiveRS host ABI, version 1.1 (`docs/abi.md`).
//!
//! This crate only declares what the host provides: the imports of the
//! `fivers` module, the layout of argument and result records, and the
//! constants of the ABI. It has no logic. Scripts use the `fivers` crate,
//! which builds a safe API on top of it.
//!
//! On targets other than `wasm32` the imports are replaced by functions that
//! return [`ERR_STATE`], so code that depends on this crate can still be
//! unit-tested on the build machine.

#![no_std]

/// ABI version the guest reports from `fivers_abi_version`: major in the
/// high 16 bits, minor in the low 16 bits.
///
/// The guest reports 1.0, so it runs on every 1.x host: the imports of 1.1
/// (TCP) are only linked when the script uses them, and a host older than
/// 1.1 then refuses the module, naming the missing import.
pub const ABI_VERSION: i32 = 1 << 16;

// --- argument tags -------------------------------------------------------------

/// Integer argument: `value` is an `i64`. Booleans are 0 or 1, nil is 0.
pub const TAG_INT: u32 = 0;
/// Float argument: `value` holds the bits of an `f32` in its low 32 bits.
pub const TAG_FLOAT: u32 = 1;
/// String argument: `value` is the guest address, `len` the length in bytes.
pub const TAG_STRING: u32 = 2;
/// Pointer to an int the native writes; starts with the low 32 bits of `value`.
pub const TAG_OUT_INT: u32 = 3;
/// Pointer to a float the native writes; starts with the `f32` in `value`.
pub const TAG_OUT_FLOAT: u32 = 4;
/// Pointer to a vector the native writes; starts zeroed.
pub const TAG_OUT_VECTOR: u32 = 5;

// --- result kinds --------------------------------------------------------------

/// No primary result.
pub const KIND_VOID: u32 = 0;
/// `i32` in the first 4 bytes of the payload.
pub const KIND_INT: u32 = 1;
/// `i64` in the first 8 bytes of the payload.
pub const KIND_LONG: u32 = 2;
/// `f32` in the first 4 bytes of the payload.
pub const KIND_FLOAT: u32 = 3;
/// Three `f32` (x, y, z) in the first 12 bytes of the payload.
pub const KIND_VECTOR3: u32 = 4;
/// String: `len` bytes in the return buffer, or [`NULL_STRING`].
pub const KIND_STRING: u32 = 5;
/// MessagePack object: `len` bytes in the return buffer.
pub const KIND_OBJECT: u32 = 6;

/// `len` of a string result that is a null pointer.
pub const NULL_STRING: u32 = 0xFFFF_FFFF;

// --- limits --------------------------------------------------------------------

/// Most argument records (slots) one native call may pass.
pub const MAX_ARGS: usize = 32;
/// Most out-params one native call may pass.
pub const MAX_OUT_PARAMS: usize = 15;
/// Most nested guest calls the host allows.
pub const MAX_DEPTH: usize = 16;

// --- status codes --------------------------------------------------------------

pub const OK: i32 = 0;
/// The native raised an error; the message is in the return buffer.
pub const ERR_NATIVE: i32 = -1;
/// A pointer and length are outside linear memory.
pub const ERR_BOUNDS: i32 = -2;
/// Unknown argument tag, or too many arguments or out-params.
pub const ERR_ARGS: i32 = -3;
/// Unknown or forbidden result kind.
pub const ERR_TYPE: i32 = -4;
/// The call is not allowed in this state (for example `ret_set` outside an export).
pub const ERR_STATE: i32 = -5;
/// A function reference failed or is unknown.
pub const ERR_REF: i32 = -6;
/// A TCP read has no data yet, or a TCP write has too much queued: try again
/// after the next tick. The return buffer is left as it was (ABI 1.1).
pub const ERR_WOULD_BLOCK: i32 = -7;

// --- MessagePack extension types -----------------------------------------------

/// Function reference: the payload is the canonical reference string.
pub const EXT_FUNCREF: i8 = 10;
/// Function reference local to the resource.
pub const EXT_LOCALFUNCREF: i8 = 11;
/// `vector2`: two little-endian `f32` (x, y).
pub const EXT_VECTOR2: i8 = 20;
/// `vector3`: three little-endian `f32` (x, y, z).
pub const EXT_VECTOR3: i8 = 21;
/// `vector4`: four little-endian `f32` (x, y, z, w).
pub const EXT_VECTOR4: i8 = 22;
/// `quat`: four little-endian `f32` in the order x, y, z, w.
pub const EXT_QUATERNION: i8 = 23;

// --- records -------------------------------------------------------------------

/// One argument of a native call (16 bytes, align 8).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArgRecord {
    pub tag: u32,
    pub len: u32,
    pub value: u64,
}

/// One result of a native call (24 bytes, align 8): the primary result
/// first (unless the kind is VOID), then the out-params in argument order.
#[repr(C, align(8))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResultRecord {
    pub kind: u32,
    pub len: u32,
    pub payload: [u8; 16],
}

const _: () = {
    assert!(core::mem::size_of::<ArgRecord>() == 16);
    assert!(core::mem::align_of::<ArgRecord>() == 8);
    assert!(core::mem::size_of::<ResultRecord>() == 24);
    assert!(core::mem::align_of::<ResultRecord>() == 8);
};

// --- imports -------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "fivers")]
extern "C" {
    /// Calls the native `hash` with `nargs` records at `args` and writes the
    /// results to `out`. Returns a status code.
    pub fn invoke(hash: u64, args: *const u8, nargs: i32, ret_kind: i32, out: *mut u8) -> i32;
    /// Copies up to `len` bytes of the return buffer to `dst` and returns the
    /// count. The buffer is not consumed.
    pub fn ret_read(dst: *mut u8, len: i32) -> i32;
    /// Sets the result of the export being run (`fivers_call_ref`).
    pub fn ret_set(ptr: *const u8, len: i32) -> i32;
    /// Puts the canonical string of the guest reference `idx` in the return
    /// buffer and returns its length.
    pub fn canonicalize_ref(idx: i32) -> i32;
    /// Calls a function reference with MessagePack arguments. The result
    /// array is in the return buffer; returns its length.
    pub fn invoke_ref(ref_ptr: *const u8, ref_len: i32, args_ptr: *const u8, args_len: i32) -> i32;
    /// Starts a TCP connection to the `host:port` string at `addr` and
    /// returns its handle (1 or more). ABI 1.1.
    pub fn tcp_connect(addr_ptr: *const u8, addr_len: i32) -> i32;
    /// Copies received bytes of the connection to `dst` and returns their
    /// count: 0 at the end of the stream, `ERR_WOULD_BLOCK` when there are
    /// none yet. ABI 1.1.
    pub fn tcp_read(handle: i32, dst: *mut u8, len: i32) -> i32;
    /// Queues bytes for sending and returns their count, or
    /// `ERR_WOULD_BLOCK` when too much is queued. ABI 1.1.
    pub fn tcp_write(handle: i32, src: *const u8, len: i32) -> i32;
    /// Closes the connection. ABI 1.1.
    pub fn tcp_close(handle: i32) -> i32;
    /// The offset of local time from UTC in seconds at `utc_seconds`
    /// (seconds since 1970), daylight saving time included. Cannot fail.
    /// ABI 1.1.
    pub fn local_offset(utc_seconds: i64) -> i32;
}

#[cfg(not(target_arch = "wasm32"))]
mod stubs {
    use super::ERR_STATE;

    /// # Safety
    /// Stub: never touches its arguments.
    pub unsafe fn invoke(_: u64, _: *const u8, _: i32, _: i32, _: *mut u8) -> i32 {
        ERR_STATE
    }
    /// # Safety
    /// Stub: never touches its arguments.
    pub unsafe fn ret_read(_: *mut u8, _: i32) -> i32 {
        0
    }
    /// # Safety
    /// Stub: never touches its arguments.
    pub unsafe fn ret_set(_: *const u8, _: i32) -> i32 {
        ERR_STATE
    }
    /// # Safety
    /// Stub: never touches its arguments.
    pub unsafe fn canonicalize_ref(_: i32) -> i32 {
        ERR_STATE
    }
    /// # Safety
    /// Stub: never touches its arguments.
    pub unsafe fn invoke_ref(_: *const u8, _: i32, _: *const u8, _: i32) -> i32 {
        ERR_STATE
    }
    /// # Safety
    /// Stub: never touches its arguments.
    pub unsafe fn tcp_connect(_: *const u8, _: i32) -> i32 {
        ERR_STATE
    }
    /// # Safety
    /// Stub: never touches its arguments.
    pub unsafe fn tcp_read(_: i32, _: *mut u8, _: i32) -> i32 {
        ERR_STATE
    }
    /// # Safety
    /// Stub: never touches its arguments.
    pub unsafe fn tcp_write(_: i32, _: *const u8, _: i32) -> i32 {
        ERR_STATE
    }
    /// # Safety
    /// Stub: never touches its arguments.
    pub unsafe fn tcp_close(_: i32) -> i32 {
        ERR_STATE
    }
    /// # Safety
    /// Stub: outside the host, local time is UTC.
    pub unsafe fn local_offset(_: i64) -> i32 {
        0
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use stubs::*;
