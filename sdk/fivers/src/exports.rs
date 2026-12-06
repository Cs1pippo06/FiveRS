//! Exports, with the semantics of the Lua runtime's `exports` table.
//!
//! An export of resource `R` named `N` is a handler of the local event
//! `__cfx_export_R_N`: the caller triggers it with a callback, and the
//! exporting resource answers with a reference to its function. Callers keep
//! the reference in a cache until the exporting resource stops. Exports work
//! the same way between FiveRS, Lua and JS resources.
//!
//! ```ignore
//! use fivers::prelude::*;
//!
//! exports::export("add", |a: i32, b: i32| a + b);
//! let sum: i32 = exports::call_export("other", "add", &(1, 2))?;
//! ```

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::future::Future;
use std::rc::Rc;

use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::error::{Error, Result};
use crate::events::{self, EventHandler};
use crate::handler::{FromArgs, Handler, IntoReturn};
use crate::native::{NativeCall, ResultKind};
use crate::refs::{async_fn, sync_fn, Callback, FuncRef, RefFn};

const GET_CURRENT_RESOURCE_NAME: u64 = 0xe5e9ebbb;

/// Errors longer than this are cut in the middle, as in Lua.
const MAX_ERROR_LEN: usize = 2048;
const KEPT_ERROR_LEN: usize = 1024;

#[cfg(feature = "server")]
const RESOURCE_STOP_EVENT: &str = "onServerResourceStop";
#[cfg(not(feature = "server"))]
const RESOURCE_STOP_EVENT: &str = "onClientResourceStop";

thread_local! {
    static RESOURCE_NAME: RefCell<Option<Rc<str>>> = const { RefCell::new(None) };
    static CACHE: RefCell<HashMap<String, HashMap<String, FuncRef>>> =
        RefCell::new(HashMap::new());
    static STOP_HANDLER: Cell<bool> = const { Cell::new(false) };
}

/// Name of the resource this script belongs to. Outside the host it is
/// `test`.
pub(crate) fn current_resource_name() -> Rc<str> {
    if let Some(name) = RESOURCE_NAME.with(|name| name.borrow().clone()) {
        return name;
    }

    let name: Rc<str> = NativeCall::new()
        .invoke(GET_CURRENT_RESOURCE_NAME, ResultKind::String)
        .ok()
        .and_then(|results| results.string())
        .unwrap_or_else(|| "test".into())
        .into();

    RESOURCE_NAME.with(|slot| *slot.borrow_mut() = Some(name.clone()));
    name
}

/// The event that carries an export, `__cfx_export_<resource>_<name>`.
/// txAdmin's exports live in the `monitor` resource.
pub fn export_event_name(resource: &str, name: &str) -> String {
    let resource = if resource == "txAdmin" {
        "monitor"
    } else {
        resource
    };
    format!("__cfx_export_{resource}_{name}")
}

// --- exporting -----------------------------------------------------------------

fn export_fn(name: &str, func: RefFn) -> EventHandler {
    let event = export_event_name(&current_resource_name(), name);

    events::on(&event, move |set_cb: FuncRef| -> Result<()> {
        // A new entry each time, as Lua packs the function again: each caller
        // owns its reference and releasing it does not affect the others.
        let callback = Callback::from_fn(func.clone());
        let result = set_cb.invoke(&(callback.clone(),));
        callback.release_if_unused();
        result
    })
}

/// Exports a function of this resource, like `exports('name', fn)`. Its
/// parameters are decoded from the arguments of the caller and its return
/// value is given back, as with [`Callback::new`].
///
/// Returns the event handler, whose removal withdraws the export.
#[doc(alias = "exports")]
pub fn export<Args, R, H>(name: &str, handler: H) -> EventHandler
where
    H: Handler<Args, R>,
    R: IntoReturn,
{
    export_fn(name, sync_fn(handler))
}

/// Exports an async function. A caller that waits for the result receives
/// it when the task ends, as with [`Callback::new_async`].
#[doc(alias = "exports")]
pub fn export_async<Args, Fut, H>(name: &str, handler: H) -> EventHandler
where
    H: Handler<Args, Fut>,
    Fut: Future + 'static,
    Fut::Output: IntoReturn,
{
    export_fn(name, async_fn(handler))
}

// --- calling -------------------------------------------------------------------

/// Clears the cache of a resource when it stops, so a restarted resource is
/// asked for its exports again. Added on first use, as in Lua.
fn ensure_stop_handler() {
    if STOP_HANDLER.with(|added| added.replace(true)) {
        return;
    }

    events::on(RESOURCE_STOP_EVENT, |resource: String| {
        let removed = CACHE.with(|cache| cache.borrow_mut().remove(&resource));
        // The references are released outside the borrow.
        drop(removed);
    });
}

/// The function behind an export of another resource (or of this one).
///
/// The first lookup asks the resource for it; later ones use the cache. The
/// error, if the resource has no such export, is
/// `No such export NAME in resource RESOURCE`.
pub fn get_export(resource: &str, name: &str) -> Result<FuncRef> {
    ensure_stop_handler();

    let cached = CACHE.with(|cache| {
        cache
            .borrow()
            .get(resource)
            .and_then(|exports| exports.get(name))
            .cloned()
    });
    if let Some(func) = cached {
        return Ok(func);
    }

    let slot: Rc<RefCell<Option<FuncRef>>> = Rc::new(RefCell::new(None));
    let sink = slot.clone();
    let setter = Callback::new(move |func: FuncRef| {
        *sink.borrow_mut() = Some(func);
    });

    let triggered = events::trigger_event(&export_event_name(resource, name), &(setter.clone(),));
    setter.release_if_unused();
    triggered?;

    let Some(func) = slot.borrow_mut().take() else {
        return Err(Error::Export(format!(
            "No such export {name} in resource {resource}"
        )));
    };

    CACHE.with(|cache| {
        cache
            .borrow_mut()
            .entry(resource.to_owned())
            .or_default()
            .insert(name.to_owned(), func.clone())
    });
    Ok(func)
}

/// Prefixes every line but empty trailing ones, as the Lua helper does.
fn prefix_lines(text: &str, prefix: &str) -> String {
    if text.is_empty() {
        return String::new();
    }

    let mut out = String::with_capacity(text.len() + prefix.len());
    out.push_str(prefix);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        if c == '\n' && chars.peek().is_some() {
            out.push_str(prefix);
        }
    }
    out
}

/// Cuts a long message to its first and last 1024 bytes.
fn truncate_error(text: &str) -> String {
    if text.len() <= MAX_ERROR_LEN {
        return text.to_owned();
    }

    let mut head = KEPT_ERROR_LEN;
    while !text.is_char_boundary(head) {
        head -= 1;
    }
    let mut tail = text.len() - KEPT_ERROR_LEN;
    while !text.is_char_boundary(tail) {
        tail += 1;
    }
    format!(
        "{}\n... [large output partially truncated] ...\n{}",
        &text[..head],
        &text[tail..]
    )
}

/// The error of a failed export call, in the shape of the Lua runtime's.
fn call_error(resource: &str, name: &str, error: Error) -> Error {
    let message = match error {
        Error::Ref(message) => message,
        other => other.to_string(),
    };
    Error::Export(format!(
        "\n^5 An error occurred while calling export `{name}` in resource `{resource}`:\n{}\n^5 ---",
        prefix_lines(&truncate_error(&message), "  ")
    ))
}

/// Calls an export and decodes its first return value, like
/// `exports.resource:name(...)`. `args` is a tuple of the arguments.
pub fn call_export<A, R>(resource: &str, name: &str, args: &A) -> Result<R>
where
    A: Serialize + ?Sized,
    R: DeserializeOwned,
{
    get_export(resource, name)?
        .call(args)
        .map_err(|e| call_error(resource, name, e))
}

/// Calls an export and decodes all its return values into a tuple.
pub fn call_export_multi<A, R>(resource: &str, name: &str, args: &A) -> Result<R>
where
    A: Serialize + ?Sized,
    R: FromArgs,
{
    get_export(resource, name)?
        .call_multi(args)
        .map_err(|e| call_error(resource, name, e))
}

/// Calls an export and waits for its result, for an async export of a Lua,
/// JS or FiveRS resource.
pub fn call_export_async<A, R>(
    resource: &str,
    name: &str,
    args: &A,
) -> impl Future<Output = Result<R>> + 'static
where
    A: Serialize + ?Sized,
    R: DeserializeOwned + 'static,
{
    let resource = resource.to_owned();
    let name = name.to_owned();
    let call = get_export(&resource, &name).map(|func| func.call_async::<A, R>(args));

    async move {
        match call {
            Ok(call) => call.await.map_err(|e| call_error(&resource, &name, e)),
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::executor::{self, tests::host_tick, wait};

    #[test]
    fn names() {
        assert_eq!(export_event_name("res", "fn"), "__cfx_export_res_fn");
        assert_eq!(export_event_name("txAdmin", "x"), "__cfx_export_monitor_x");
        assert_eq!(&*current_resource_name(), "test");
    }

    #[test]
    fn export_and_call() {
        let handler = export("t_add", |a: i32, b: i32| a + b);
        assert_eq!(call_export::<_, i32>("test", "t_add", &(2, 3)).unwrap(), 5);
        // Cached: the second call does not ask again.
        assert_eq!(call_export::<_, i32>("test", "t_add", &(4, 5)).unwrap(), 9);

        export("t_pair", |s: String| (s.len(), s));
        let (n, s): (usize, String) = call_export_multi("test", "t_pair", &("abc",)).unwrap();
        assert_eq!((n, s.as_str()), (3, "abc"));

        let err = call_export::<_, i32>("test", "t_missing", &()).unwrap_err();
        assert_eq!(
            err,
            Error::Export("No such export t_missing in resource test".into())
        );

        // Removing the handler withdraws the export for new lookups; the
        // cache is cleared when the resource stops.
        handler.remove();
        assert!(get_export("test", "t_add").is_ok());
        events::trigger_event(RESOURCE_STOP_EVENT, &("test",)).unwrap();
        assert!(get_export("test", "t_add").is_err());
    }

    #[test]
    fn errors() {
        export("t_fail", |_: i32| -> std::result::Result<i32, String> {
            Err("line one\nline two".into())
        });
        let err = call_export::<_, i32>("test", "t_fail", &(1,)).unwrap_err();
        // Outside the host a failing callback gives nil, as across runtimes.
        assert_eq!(
            err.to_string(),
            "\n^5 An error occurred while calling export `t_fail` in resource `test`:\n  \
             the call failed\n^5 ---"
        );

        assert_eq!(prefix_lines("a\nb\n", "  "), "  a\n  b\n");
        assert_eq!(prefix_lines("", "  "), "");
        let long = format!("{}{}", "a".repeat(1500), "b".repeat(1500));
        let cut = truncate_error(&long);
        assert!(cut.starts_with(&"a".repeat(1024)));
        assert!(cut.ends_with(&"b".repeat(1024)));
        assert!(cut.contains("\n... [large output partially truncated] ...\n"));
        assert_eq!(truncate_error("short"), "short");
        let err = call_error("r", "n", Error::Ref("x".into()));
        assert_eq!(
            err.to_string(),
            "\n^5 An error occurred while calling export `n` in resource `r`:\n  x\n^5 ---"
        );
    }

    #[test]
    fn async_exports() {
        executor::set_test_clock(0);
        export_async("t_slow", |a: i32| async move {
            wait(10).await;
            a * 2
        });

        let got = Rc::new(RefCell::new(None));
        let sink = got.clone();
        executor::spawn_now(async move {
            *sink.borrow_mut() = Some(call_export_async::<_, i32>("test", "t_slow", &(21,)).await);
        });
        assert!(got.borrow().is_none());
        host_tick(20);
        assert_eq!(got.borrow_mut().take(), Some(Ok(42)));
    }
}
