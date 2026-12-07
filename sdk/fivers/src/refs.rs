//! Function references: [`Callback`] passes a Rust closure to another
//! resource or runtime, [`FuncRef`] calls a function received from one.
//!
//! The semantics are those of the Lua scheduler. A callback lives in a table
//! of the script, index → closure, with a reference count that starts at 0
//! and that other runtimes raise and lower when they keep and release the
//! reference. A received reference is duplicated when it is decoded and
//! deleted when the last clone of the [`FuncRef`] is dropped.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use serde::de::{self, DeserializeOwned, Deserializer, Visitor};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};

use crate::args::FuncArg;
use crate::error::{Error, Result};
use crate::executor::{spawn_now, JoinHandle};
use crate::handler::{single, FromArgs, Handler, IntoReturn};
use crate::msgpack::{self, unpack_args, Value};
use crate::native::{NativeCall, ResultKind};

const EXT_STRUCT: &str = "_ExtStruct";
const EXT_FUNCREF: i8 = 10;
const EXT_LOCAL_FUNCREF: i8 = 11;
const ASYNC_RETVAL: &str = "__cfx_async_retval";

const DUPLICATE_FUNCTION_REFERENCE: u64 = 0xf4e2079d;
const DELETE_FUNCTION_REFERENCE: u64 = 0x1e86f206;

/// MessagePack `nil`, the result of a failed call.
const NIL_RESULT: &[u8] = &[0xC0];

// --- the table of callbacks ----------------------------------------------------

pub(crate) type RefFn = Rc<dyn Fn(&[u8]) -> Result<Vec<u8>, String>>;

/// The raw function of a handler: decodes the argument array, calls the
/// handler and encodes what it returns.
pub(crate) fn sync_fn<Args, R, H>(handler: H) -> RefFn
where
    H: Handler<Args, R>,
    R: IntoReturn,
{
    Rc::new(move |args| {
        let values = unpack_args(args).map_err(|e| e.to_string())?;
        handler
            .call(values)
            .map_err(|e| e.to_string())?
            .into_return()
    })
}

/// The raw function of an async handler, see [`Callback::new_async`].
pub(crate) fn async_fn<Args, Fut, H>(handler: H) -> RefFn
where
    H: Handler<Args, Fut>,
    Fut: Future + 'static,
    Fut::Output: IntoReturn,
{
    Rc::new(move |args| {
        let values = unpack_args(args).map_err(|e| e.to_string())?;
        let future = handler.call(values).map_err(|e| e.to_string())?;
        let handle = spawn_now(async move { future.await.into_return() });

        if handle.is_finished() {
            return handle
                .try_take()
                .unwrap_or_else(|| Err("the task was aborted".into()));
        }

        async_retval(handle)
    })
}

struct RefEntry {
    func: RefFn,
    refs: i32,
}

#[derive(Default)]
struct RefTable {
    next: i32,
    entries: HashMap<i32, RefEntry>,
}

thread_local! {
    static REFS: RefCell<RefTable> = RefCell::new(RefTable::default());
}

fn insert_ref(func: RefFn) -> i32 {
    REFS.with(|table| {
        let mut table = table.borrow_mut();
        let idx = table.next;
        table.next = table.next.wrapping_add(1);
        table.entries.insert(idx, RefEntry { func, refs: 0 });
        idx
    })
}

/// Calls the callback `idx` with a MessagePack argument array and gives its
/// result array. An unknown index is traced and gives nil, as in Lua.
pub(crate) fn call_ref(idx: i32, args: &[u8]) -> Result<Vec<u8>, String> {
    let func = REFS.with(|table| table.borrow().entries.get(&idx).map(|e| e.func.clone()));

    match func {
        // The table is not borrowed while the closure runs: it may make or
        // release references itself.
        Some(func) => func(args),
        None => {
            print!("Invalid ref call attempt: {idx}\n");
            Ok(NIL_RESULT.to_vec())
        }
    }
}

/// Raises the count of `idx`. Returns `idx`, or -1 if it is unknown.
pub(crate) fn duplicate_ref(idx: i32) -> i32 {
    REFS.try_with(|table| match table.borrow_mut().entries.get_mut(&idx) {
        Some(entry) => {
            entry.refs += 1;
            idx
        }
        None => -1,
    })
    .unwrap_or(-1)
}

/// Lowers the count of `idx` and removes it when no reference is left.
///
/// The table may already be gone: when a thread ends, the closures dropped
/// with other thread-locals release the references they hold.
pub(crate) fn remove_ref(idx: i32) {
    let removed = REFS.try_with(|table| {
        let mut table = table.borrow_mut();
        let entry = table.entries.get_mut(&idx)?;
        entry.refs -= 1;
        if entry.refs <= 0 {
            table.entries.remove(&idx)
        } else {
            None
        }
    });

    // The closure is dropped outside the borrow: its captures may hold
    // references whose drop calls the host.
    drop(removed.ok().flatten());
}

/// Number of callbacks in the table.
pub fn ref_count() -> usize {
    REFS.with(|table| table.borrow().entries.len())
}

// --- Callback ------------------------------------------------------------------

/// A Rust closure that other resources and runtimes can call.
///
/// Pass it where a native or event expects a function. It is encoded as
/// MessagePack ext 10, the canonical reference string, so a Lua or JS script
/// receives a callable function. Cloning a `Callback` and dropping it do not
/// change the table: the entry is removed when the other runtimes release
/// every reference they took.
#[derive(Clone)]
pub struct Callback {
    idx: i32,
    ref_string: Rc<str>,
}

impl Callback {
    /// A callback from a function whose arguments are decoded as by a
    /// handler and whose return value is given back to the caller.
    pub fn new<Args, R, H>(handler: H) -> Self
    where
        H: Handler<Args, R>,
        R: IntoReturn,
    {
        Callback::from_fn(sync_fn(handler))
    }

    /// A callback from an async function. It runs at once until it first
    /// waits; if it finishes then, the caller gets its result directly,
    /// otherwise the caller gets the `__cfx_async_retval` object of the Lua
    /// scheduler and is called back with the result when the task ends.
    pub fn new_async<Args, Fut, H>(handler: H) -> Self
    where
        H: Handler<Args, Fut>,
        Fut: Future + 'static,
        Fut::Output: IntoReturn,
    {
        Callback::from_fn(async_fn(handler))
    }

    /// A callback that receives the raw MessagePack argument array and
    /// returns the raw result array, or an error message.
    pub fn raw<F>(func: F) -> Self
    where
        F: Fn(&[u8]) -> Result<Vec<u8>, String> + 'static,
    {
        Callback::from_fn(Rc::new(func))
    }

    /// A new entry for a function that may already have others.
    pub(crate) fn from_fn(func: RefFn) -> Self {
        let idx = insert_ref(func);
        Callback {
            idx,
            ref_string: canonicalize(idx).into(),
        }
    }

    /// Index of the callback in the table of the script.
    pub fn index(&self) -> i32 {
        self.idx
    }

    /// The canonical reference string, `resource:instance:index`.
    pub fn ref_string(&self) -> &str {
        &self.ref_string
    }

    /// Whether the table still holds the callback: false once the other
    /// runtimes released every reference they took, or after
    /// [`release_if_unused`](Callback::release_if_unused) removed it.
    pub fn is_live(&self) -> bool {
        REFS.try_with(|table| table.borrow().entries.contains_key(&self.idx))
            .unwrap_or(false)
    }

    /// Keeps the callback in the table while the returned guard lives, as
    /// if one more runtime held it.
    ///
    /// For a callback that the script gives out again and again, such as a
    /// method of an object that other resources receive many times: without
    /// a hold, the entry goes when the other runtimes release their
    /// references, and the next copy would need a new callback.
    pub fn hold(&self) -> CallbackHold {
        duplicate_ref(self.idx);
        CallbackHold {
            callback: self.clone(),
        }
    }

    /// Removes the entry if no other runtime took a reference to it, for a
    /// callback that was only needed during a synchronous call.
    pub fn release_if_unused(&self) {
        let removed = REFS.try_with(|table| {
            let mut table = table.borrow_mut();
            match table.entries.get(&self.idx) {
                Some(entry) if entry.refs <= 0 => table.entries.remove(&self.idx),
                _ => None,
            }
        });
        drop(removed.ok().flatten());
    }
}

/// A [`Callback`] kept in the table: see [`Callback::hold`]. Dropping the
/// guard releases the hold, and the entry goes once no runtime holds it.
pub struct CallbackHold {
    callback: Callback,
}

impl CallbackHold {
    /// The callback that is held.
    pub fn callback(&self) -> &Callback {
        &self.callback
    }
}

impl std::ops::Deref for CallbackHold {
    type Target = Callback;

    fn deref(&self) -> &Callback {
        &self.callback
    }
}

impl Drop for CallbackHold {
    fn drop(&mut self) {
        remove_ref(self.callback.idx);
    }
}

impl fmt::Debug for CallbackHold {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CallbackHold({})", self.callback.ref_string)
    }
}

impl fmt::Debug for Callback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Callback({})", self.ref_string)
    }
}

fn canonicalize(idx: i32) -> String {
    // SAFETY: no pointer arguments.
    let len = unsafe { fivers_sys::canonicalize_ref(idx) };

    if len < 0 {
        // Only outside the host, in unit tests.
        format!("test:{idx}")
    } else {
        String::from_utf8_lossy(&crate::native::read_return_buffer(len as usize)).into_owned()
    }
}

/// The result of an async callback that is still running: an object with a
/// `__cfx_async_retval` function, which the caller calls with its own
/// callback to receive `(results, nil)` or `(false, error)`.
fn async_retval(handle: JoinHandle<Result<Vec<u8>, String>>) -> Result<Vec<u8>, String> {
    let slot = Rc::new(RefCell::new(Some(handle)));

    let setter = Callback::new(move |reply: FuncRef| {
        let Some(handle) = slot.borrow_mut().take() else {
            return;
        };

        spawn_now(async move {
            let sent = match handle.await {
                Some(Ok(results)) => {
                    let mut args = Vec::with_capacity(results.len() + 1);
                    args.push(0x91);
                    args.extend_from_slice(&results);
                    reply.call_raw(&args)
                }
                Some(Err(message)) => {
                    print_script_error(&message);
                    msgpack::pack(&(false, message)).and_then(|args| reply.call_raw(&args))
                }
                None => msgpack::pack(&(false, "the task was aborted"))
                    .and_then(|args| reply.call_raw(&args)),
            };

            if let Err(error) = sent {
                print_script_error(&error.to_string());
            }
        });
    });

    let mut object = BTreeMap::new();
    object.insert(ASYNC_RETVAL, setter);
    single(&object)
}

pub(crate) fn print_script_error(message: &str) {
    print!("^1SCRIPT ERROR: {message}^7\n");
}

impl Serialize for Callback {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize_ref(&self.ref_string, serializer)
    }
}

impl FuncArg for Callback {
    fn to_ref_string(&self) -> std::borrow::Cow<'_, str> {
        std::borrow::Cow::Borrowed(&self.ref_string)
    }
}

impl IntoReturn for Callback {
    fn into_return(self) -> Result<Vec<u8>, String> {
        single(&self)
    }
}

fn serialize_ref<S: Serializer>(ref_string: &str, serializer: S) -> Result<S::Ok, S::Error> {
    if serializer.is_human_readable() {
        serializer.serialize_str(ref_string)
    } else {
        serializer.serialize_newtype_struct(
            EXT_STRUCT,
            &(EXT_FUNCREF, serde_bytes::Bytes::new(ref_string.as_bytes())),
        )
    }
}

// --- FuncRef -------------------------------------------------------------------

struct FuncRefInner {
    ref_string: String,
}

impl Drop for FuncRefInner {
    fn drop(&mut self) {
        let _ = NativeCall::new()
            .str(&self.ref_string)
            .invoke(DELETE_FUNCTION_REFERENCE, ResultKind::Void);

        #[cfg(not(target_arch = "wasm32"))]
        if let Some(idx) = test_index(&self.ref_string) {
            remove_ref(idx);
        }
    }
}

/// Outside the host, the index of a reference made by [`Callback`]
/// (`test:N`): taking and releasing it changes the local table, as the host
/// does for a reference of this script.
#[cfg(not(target_arch = "wasm32"))]
fn test_index(ref_string: &str) -> Option<i32> {
    ref_string.strip_prefix("test:")?.parse().ok()
}

/// A function of another resource or runtime, received as an argument, an
/// event payload or an export.
///
/// Decoding it takes a reference, which is released when the last clone is
/// dropped. Encoding it passes the same function on.
#[derive(Clone)]
pub struct FuncRef(Rc<FuncRefInner>);

impl FuncRef {
    /// Takes a reference to a function from its canonical string.
    pub fn from_ref_string(ref_string: impl Into<String>) -> Self {
        let ref_string = ref_string.into();
        // As in Lua, the string returned by the native is not used: the
        // reference keeps its original string.
        let _ = NativeCall::new()
            .str(&ref_string)
            .invoke(DUPLICATE_FUNCTION_REFERENCE, ResultKind::String);

        #[cfg(not(target_arch = "wasm32"))]
        if let Some(idx) = test_index(&ref_string) {
            duplicate_ref(idx);
        }

        FuncRef(Rc::new(FuncRefInner { ref_string }))
    }

    /// The canonical reference string.
    pub fn ref_string(&self) -> &str {
        &self.0.ref_string
    }

    /// Calls the function with a MessagePack argument array and gives the
    /// raw result array. A failed call gives MessagePack `nil` (`0xC0`).
    pub fn call_raw(&self, args: &[u8]) -> Result<Vec<u8>> {
        invoke_ref(&self.0.ref_string, args)
    }

    /// Calls the function and decodes its first return value. Missing
    /// values are nil, so `R = ()` or `Option<T>` accept a function that
    /// returns nothing.
    pub fn call<A, R>(&self, args: &A) -> Result<R>
    where
        A: Serialize + ?Sized,
        R: DeserializeOwned,
    {
        let first = self.results(args)?.into_iter().next().unwrap_or(Value::Nil);
        if async_setter(&first).is_some() {
            return Err(Error::Ref(
                "the function is asynchronous: use call_async".into(),
            ));
        }
        msgpack::from_value(first)
    }

    /// Calls the function and decodes all its return values into a tuple.
    pub fn call_multi<A, R>(&self, args: &A) -> Result<R>
    where
        A: Serialize + ?Sized,
        R: FromArgs,
    {
        R::from_args(self.results(args)?)
    }

    /// Calls the function and ignores what it returns.
    pub fn invoke<A: Serialize + ?Sized>(&self, args: &A) -> Result<()> {
        self.results(args).map(drop)
    }

    /// Calls the function and waits for its result: an async Lua or JS
    /// function, or an async callback of another FiveRS script, answers
    /// later. The call itself is made at once.
    pub fn call_async<A, R>(&self, args: &A) -> impl Future<Output = Result<R>> + 'static
    where
        A: Serialize + ?Sized,
        R: DeserializeOwned + 'static,
    {
        let call = self.call_async_all(args);
        async move {
            let first = call.await?.into_iter().next().unwrap_or(Value::Nil);
            msgpack::from_value(first)
        }
    }

    /// Like [`call_async`](FuncRef::call_async), but gives every value the
    /// function returns, for a function with more than one result.
    pub fn call_async_all<A>(&self, args: &A) -> impl Future<Output = Result<Vec<Value>>> + 'static
    where
        A: Serialize + ?Sized,
    {
        let started = self.results(args).and_then(|values| {
            let setter = values.first().and_then(async_setter).cloned();
            match setter {
                None => Ok(Started::Done(values)),
                Some(setter) => {
                    let setter: FuncRef = msgpack::from_value(setter)?;
                    let reply = Oneshot::new();
                    let sender = reply.clone();
                    let callback = Callback::new(move |results: Value, error: Value| {
                        sender.send((results, error));
                    });
                    setter.invoke(&(callback,))?;
                    Ok(Started::Waiting(reply))
                }
            }
        });

        async move {
            match started? {
                Started::Done(values) => Ok(values),
                Started::Waiting(reply) => {
                    let (results, error) = reply.await;
                    match results {
                        Value::Array(values) => Ok(values),
                        Value::Nil | Value::Boolean(false) => Err(Error::Ref(match error {
                            Value::String(s) => s.into_str().unwrap_or_default(),
                            Value::Nil => "the call failed".into(),
                            other => other.to_string(),
                        })),
                        other => Ok(vec![other]),
                    }
                }
            }
        }
    }

    fn results<A: Serialize + ?Sized>(&self, args: &A) -> Result<Vec<Value>> {
        let bytes = self.call_raw(&msgpack::pack_args(args)?)?;

        if bytes.is_empty() || bytes == NIL_RESULT {
            return Err(Error::Ref("the call failed".into()));
        }

        unpack_args(&bytes)
    }
}

enum Started {
    Done(Vec<Value>),
    Waiting(Oneshot<(Value, Value)>),
}

/// The `__cfx_async_retval` function of an async result.
fn async_setter(value: &Value) -> Option<&Value> {
    let Value::Map(entries) = value else {
        return None;
    };
    entries
        .iter()
        .find(|(key, _)| key.as_str() == Some(ASYNC_RETVAL))
        .map(|(_, value)| value)
}

#[cfg(target_arch = "wasm32")]
fn invoke_ref(ref_string: &str, args: &[u8]) -> Result<Vec<u8>> {
    // SAFETY: both spans are valid for the call.
    let len = unsafe {
        fivers_sys::invoke_ref(
            ref_string.as_ptr(),
            ref_string.len() as i32,
            args.as_ptr(),
            args.len() as i32,
        )
    };

    if len < 0 {
        return Err(if len == fivers_sys::ERR_REF {
            Error::Ref(crate::native::read_error())
        } else {
            Error::from_status(len)
        });
    }

    Ok(crate::native::read_return_buffer(len as usize))
}

/// Outside the host, the references made by [`Callback`] (`test:N`) are
/// called directly, so the unit tests cover the whole path.
#[cfg(not(target_arch = "wasm32"))]
fn invoke_ref(ref_string: &str, args: &[u8]) -> Result<Vec<u8>> {
    let idx = test_index(ref_string)
        .ok_or_else(|| Error::Ref(format!("unknown reference {ref_string}")))?;

    Ok(call_ref(idx, args).unwrap_or_else(|message| {
        print_script_error(&message);
        NIL_RESULT.to_vec()
    }))
}

impl fmt::Debug for FuncRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FuncRef({})", self.0.ref_string)
    }
}

impl PartialEq for FuncRef {
    fn eq(&self, other: &Self) -> bool {
        self.0.ref_string == other.0.ref_string
    }
}

impl Serialize for FuncRef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize_ref(&self.0.ref_string, serializer)
    }
}

impl<'de> Deserialize<'de> for FuncRef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct V;

        impl<'de> Visitor<'de> for V {
            type Value = FuncRef;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a function reference")
            }

            fn visit_newtype_struct<D: Deserializer<'de>>(self, d: D) -> Result<FuncRef, D::Error> {
                let (tag, bytes): (i8, serde_bytes::ByteBuf) = Deserialize::deserialize(d)?;

                if tag != EXT_FUNCREF && tag != EXT_LOCAL_FUNCREF {
                    return Err(de::Error::custom(format_args!(
                        "expected a function reference, found MessagePack ext type {tag}"
                    )));
                }

                let ref_string = String::from_utf8(bytes.into_vec())
                    .map_err(|_| de::Error::custom("function reference is not UTF-8"))?;
                Ok(FuncRef::from_ref_string(ref_string))
            }

            fn visit_str<E: de::Error>(self, s: &str) -> Result<FuncRef, E> {
                Ok(FuncRef::from_ref_string(s))
            }
        }

        deserializer.deserialize_any(V)
    }
}

impl FuncArg for FuncRef {
    fn to_ref_string(&self) -> std::borrow::Cow<'_, str> {
        std::borrow::Cow::Borrowed(&self.0.ref_string)
    }
}

impl IntoReturn for FuncRef {
    fn into_return(self) -> Result<Vec<u8>, String> {
        single(&self)
    }
}

// --- one-shot channel ----------------------------------------------------------

struct OneshotState<T> {
    value: Option<T>,
    waker: Option<Waker>,
}

/// A value sent once from a callback to the task that waits for it.
struct Oneshot<T>(Rc<RefCell<OneshotState<T>>>);

impl<T> Clone for Oneshot<T> {
    fn clone(&self) -> Self {
        Oneshot(self.0.clone())
    }
}

impl<T> Oneshot<T> {
    fn new() -> Self {
        Oneshot(Rc::new(RefCell::new(OneshotState {
            value: None,
            waker: None,
        })))
    }

    fn send(&self, value: T) {
        let waker = {
            let mut state = self.0.borrow_mut();
            if state.value.is_some() {
                return;
            }
            state.value = Some(value);
            state.waker.take()
        };

        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl<T> Future for Oneshot<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        let mut state = self.0.borrow_mut();
        match state.value.take() {
            Some(value) => Poll::Ready(value),
            None => {
                state.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::executor::{self, tests::host_tick, wait};

    fn fref(cb: &Callback) -> FuncRef {
        FuncRef::from_ref_string(cb.ref_string())
    }

    #[test]
    fn table_counts() {
        let cb = Callback::new(|a: i32| a * 2);
        let idx = cb.index();
        assert_eq!(cb.ref_string(), format!("test:{idx}"));

        assert_eq!(duplicate_ref(idx), idx);
        assert_eq!(duplicate_ref(idx), idx);
        remove_ref(idx);
        assert!(cb.is_live());
        remove_ref(idx);
        assert!(!cb.is_live());
        assert_eq!(duplicate_ref(idx), -1);

        let unused = Callback::new(|| ());
        assert!(unused.is_live());
        unused.release_if_unused();
        assert!(!unused.is_live());
        assert_eq!(duplicate_ref(unused.index()), -1);

        let kept = Callback::new(|| ());
        duplicate_ref(kept.index());
        kept.release_if_unused();
        assert_eq!(duplicate_ref(kept.index()), kept.index());
    }

    #[test]
    fn holds() {
        let cb = Callback::new(|| ());
        let idx = cb.index();
        let hold = cb.hold();

        // Another runtime takes the callback and lets it go, twice: the hold
        // keeps it for the next copy.
        for _ in 0..2 {
            assert_eq!(duplicate_ref(idx), idx);
            remove_ref(idx);
            assert!(cb.is_live());
        }
        cb.release_if_unused();
        assert!(cb.is_live());

        // Held by another runtime when the hold goes: it stays until that
        // runtime lets go too.
        assert_eq!(duplicate_ref(idx), idx);
        drop(hold);
        assert!(cb.is_live());
        remove_ref(idx);
        assert!(!cb.is_live());
    }

    #[test]
    fn calls() {
        let cb = Callback::new(|a: i32, b: Option<String>| (a + 1, b.unwrap_or_default()));
        let f = fref(&cb);
        let r: i32 = f.call(&(1,)).unwrap();
        assert_eq!(r, 2);
        let (n, s): (i32, String) = f.call_multi(&(4, "x")).unwrap();
        assert_eq!((n, s.as_str()), (5, "x"));

        // Raw call: the argument array comes in, the result array goes out.
        assert_eq!(
            call_ref(cb.index(), &[0x91, 1]).unwrap(),
            vec![0x92, 2, 0xA0]
        );

        // A failing callback gives nil to the caller.
        let failing = Callback::new(|| Err::<i32, _>("broken"));
        assert_eq!(call_ref(failing.index(), &[0x90]).unwrap_err(), "broken");
        let err = fref(&failing).call::<_, i32>(&()).unwrap_err();
        assert_eq!(err, Error::Ref("the call failed".into()));

        // Bad arguments fail the call with the decoding error.
        let err = call_ref(cb.index(), &[0x91, 0xA1, b'x']).unwrap_err();
        assert!(err.starts_with("cannot decode value: argument 1:"), "{err}");

        // Unknown index: nil.
        assert_eq!(call_ref(-5, &[0x90]).unwrap(), NIL_RESULT.to_vec());
    }

    #[test]
    fn encoding() {
        let cb = Callback::new(|| ());
        let bytes = msgpack::pack(&cb).unwrap();
        let s = cb.ref_string().as_bytes();
        // ext8, length, type 10, string.
        assert_eq!(&bytes[..3], &[0xC7, s.len() as u8, 10]);
        assert_eq!(&bytes[3..], s);

        let back: FuncRef = msgpack::unpack(&bytes).unwrap();
        assert_eq!(back.ref_string(), cb.ref_string());
        assert_eq!(msgpack::pack(&back).unwrap(), bytes);

        let mut local = bytes.clone();
        local[2] = 11;
        let back: FuncRef = msgpack::unpack(&local).unwrap();
        assert_eq!(back.ref_string(), cb.ref_string());

        let v = crate::types::vector3(1.0, 2.0, 3.0);
        assert!(msgpack::unpack::<FuncRef>(&msgpack::pack(&v).unwrap()).is_err());

        // A callback passed in arguments is received as a FuncRef.
        let outer = Callback::new(|f: FuncRef| f.call::<_, i32>(&(20,)));
        let inner = Callback::new(|a: i32| a + 1);
        let r: i32 = fref(&outer).call(&(inner.clone(),)).unwrap();
        assert_eq!(r, 21);
    }

    #[test]
    fn async_callbacks() {
        executor::set_test_clock(0);

        // Finishes without waiting: the result is direct.
        let quick = Callback::new_async(|a: i32| async move { a * 3 });
        assert_eq!(fref(&quick).call::<_, i32>(&(2,)).unwrap(), 6);

        // Waits: the caller gets an async result.
        let slow = Callback::new_async(|a: i32| async move {
            wait(100).await;
            a + 1
        });
        // One reference for both calls: releasing the last one removes the
        // callback, as in Lua.
        let f = fref(&slow);
        let err = f.call::<_, i32>(&(1,)).unwrap_err();
        assert!(matches!(err, Error::Ref(m) if m.contains("call_async")));

        let got = Rc::new(RefCell::new(None));
        let sink = got.clone();
        executor::spawn_now(async move {
            let r: Result<i32> = f.call_async(&(41,)).await;
            *sink.borrow_mut() = Some(r);
        });
        host_tick(50);
        assert!(got.borrow().is_none());
        host_tick(100);
        assert_eq!(got.borrow_mut().take(), Some(Ok(42)));

        // Errors of an async callback reach the waiting caller.
        let failing = Callback::new_async(|| async {
            wait(10).await;
            Err::<i32, _>("nope")
        });
        let f = fref(&failing);
        let sink = got.clone();
        executor::spawn_now(async move {
            *sink.borrow_mut() = Some(f.call_async::<_, i32>(&()).await);
        });
        host_tick(200);
        assert_eq!(
            got.borrow_mut().take(),
            Some(Err(Error::Ref("nope".into())))
        );

        // call_async also works with a synchronous function.
        let sync = Callback::new(|| 9);
        let f = fref(&sync);
        let sink = got.clone();
        executor::spawn_now(async move {
            *sink.borrow_mut() = Some(f.call_async::<_, i32>(&()).await);
        });
        assert_eq!(got.borrow_mut().take(), Some(Ok(9)));

        // call_async_all gives every result, direct or after a wait.
        let all = Rc::new(RefCell::new(None));
        let two = Callback::new(|| (1, "a"));
        let f = fref(&two);
        let sink = all.clone();
        executor::spawn_now(async move {
            *sink.borrow_mut() = Some(f.call_async_all(&()).await);
        });
        assert_eq!(
            all.borrow_mut().take(),
            Some(Ok(vec![Value::from(1), Value::from("a")]))
        );
        let later = Callback::new_async(|| async {
            wait(10).await;
            (true, "detail")
        });
        let f = fref(&later);
        let sink = all.clone();
        executor::spawn_now(async move {
            *sink.borrow_mut() = Some(f.call_async_all(&()).await);
        });
        host_tick(300);
        assert_eq!(
            all.borrow_mut().take(),
            Some(Ok(vec![Value::Boolean(true), Value::from("detail")]))
        );
    }
}
