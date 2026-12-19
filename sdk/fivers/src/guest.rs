//! The exports the host calls (see `docs/abi.md`) and the start of the
//! script.
//!
//! The functions marked with the attribute macros of `fivers-macros` are
//! registered by constructors (`.init_array`), which the host runs through
//! `_initialize` before `fivers_main`. `fivers_main` then installs the panic
//! hook, runs the registrations in order and calls the `main` of the script.

use std::cell::{Cell, RefCell};
use std::sync::Mutex;

use crate::events::EventResult;
use crate::executor;
use crate::refs::print_script_error;

/// What the constructors registered, in their order. The constructors run
/// on the main thread before anything else, while events and tasks belong
/// to a thread: the list is shared, and each thread that starts the script
/// (one in wasm, one per test off wasm) runs it for itself.
static REGISTRATIONS: Mutex<Vec<Registration>> = Mutex::new(Vec::new());

thread_local! {
    /// The calls into the script that are running, innermost last: for
    /// each, how many task polls were running when it started.
    static CALLS: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
    static STARTED: Cell<bool> = const { Cell::new(false) };
}

/// What a constructor of the macros registers.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub enum Registration {
    /// An event handler, export or command, registered before `main`.
    Item(fn()),
    /// The `main` of the script; there is at most one.
    Main(fn()),
}

/// Called by the constructors that the macros emit.
#[doc(hidden)]
pub fn register(registration: Registration) {
    lock().push(registration);
}

fn lock() -> std::sync::MutexGuard<'static, Vec<Registration>> {
    // The list holds plain function pointers: a panic cannot leave it
    // half written.
    REGISTRATIONS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Prints the error of a `main` or of a registration as a script error.
#[doc(hidden)]
pub fn report<R: EventResult>(context: &str, result: R) {
    if let Err(message) = result.into_event_result() {
        print_script_error(&format!("{context}: {message}"));
    }
}

/// Runs a call from the host: the game time is read again on the outermost
/// call, and the tasks woken by the call run before it returns to the host.
pub(crate) fn enter<R>(f: impl FnOnce() -> R) -> R {
    let polls = executor::poll_depth();
    let depth = CALLS.with(|calls| {
        let mut calls = calls.borrow_mut();
        calls.push(polls);
        calls.len() - 1
    });
    if depth == 0 {
        executor::reset_clock();
    }

    let result = f();

    // Calls inside this one that a trap cut short left their entries and
    // polls behind; the panic hook normally cleared them already.
    abandon_calls(depth + 1);
    // The tasks run inside the outermost call: calls they make into the
    // script are nested, and a panic in one of them ends this call.
    if depth == 0 {
        executor::run_ready();
    }
    abandon_calls(depth);
    result
}

/// Ends the calls into the script from `depth` up, which a trap cut short,
/// with the task polls they ran.
fn abandon_calls(depth: usize) {
    let polls = CALLS.try_with(|calls| {
        let mut calls = calls.try_borrow_mut().ok()?;
        let polls = calls.get(depth).copied();
        calls.truncate(depth);
        polls
    });
    if let Ok(Some(polls)) = polls {
        executor::abandon_polls(polls);
    }
}

/// Ends the innermost call into the script, which a panic is about to trap.
fn abandon_innermost_call() {
    let depth = CALLS.try_with(|calls| calls.try_borrow().map_or(0, |calls| calls.len()));
    if let Ok(depth) = depth {
        abandon_calls(depth.saturating_sub(1));
    }
}

/// Starts the script: runs the registrations, then `main`. Runs once per
/// thread.
#[doc(hidden)]
pub fn start() {
    if STARTED.with(|started| started.replace(true)) {
        return;
    }

    // Copied, so the lock is not held while the script runs.
    let registrations = lock().clone();
    let (items, main) = plan(&registrations);
    for register in items {
        register();
    }
    match main {
        Ok(Some(main)) => main(),
        Ok(None) => {}
        Err(message) => print_script_error(&message),
    }
}

/// The `main` of the script, if it has one, or why none runs.
type Main = Result<Option<fn()>, String>;

/// The registrations to run, in order, and the `main`. The constructors run
/// in no set order, so two mains are an error rather than a choice.
fn plan(registrations: &[Registration]) -> (Vec<fn()>, Main) {
    let mut items = Vec::new();
    let mut mains = Vec::new();
    for registration in registrations {
        match *registration {
            Registration::Item(register) => items.push(register),
            Registration::Main(main) => mains.push(main),
        }
    }
    let main = match mains.as_slice() {
        [] => Ok(None),
        [main] => Ok(Some(*main)),
        _ => Err(format!(
            "the script has {} #[fivers::main] functions: none of them runs",
            mains.len()
        )),
    };
    (items, main)
}

/// The text of a panic, as a script error with its location.
pub(crate) fn panic_message(info: &std::panic::PanicHookInfo<'_>) -> String {
    let payload = info.payload();
    let message = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("Box<dyn Any>");
    match info.location() {
        Some(location) => format!(
            "^1SCRIPT ERROR: panicked at {}:{}: {message}^7",
            location.file(),
            location.line()
        ),
        None => format!("^1SCRIPT ERROR: panicked: {message}^7"),
    }
}

/// Prints panics as script errors. On wasm a panic aborts, which traps the
/// innermost call from the host into the script: that call ends, with the
/// tasks it was polling, while the calls further out go on.
fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        abandon_innermost_call();
        println!("{}", panic_message(info));
    }));
}

#[cfg(target_arch = "wasm32")]
mod exports {
    use super::*;
    use crate::{events, refs};

    /// # Safety
    ///
    /// Unless `len` is 0 or `ptr` is null, `ptr` must point to `len` readable
    /// bytes that stay valid and unchanged for `'a`.
    unsafe fn bytes<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
        if len == 0 || ptr.is_null() {
            &[]
        } else {
            std::slice::from_raw_parts(ptr, len)
        }
    }

    fn set_return(bytes: &[u8]) {
        // SAFETY: the span is valid for the call, and the host copies the
        // bytes before it returns.
        unsafe {
            fivers_sys::ret_set(bytes.as_ptr(), bytes.len() as i32);
        }
    }

    #[no_mangle]
    pub extern "C" fn fivers_abi_version() -> i32 {
        fivers_sys::ABI_VERSION
    }

    #[no_mangle]
    pub extern "C" fn fivers_alloc(size: i32, align: i32) -> i32 {
        let (Ok(size), Ok(align)) = (usize::try_from(size), usize::try_from(align)) else {
            return 0;
        };
        if size == 0 {
            return 0;
        }
        match std::alloc::Layout::from_size_align(size, align.max(1)) {
            // SAFETY: `layout` has a non-zero size.
            Ok(layout) => unsafe { std::alloc::alloc(layout) as i32 },
            Err(_) => 0,
        }
    }

    /// # Safety
    ///
    /// `ptr`, `size` and `align` must come from one earlier `fivers_alloc`
    /// call whose block was not freed yet. The host only frees what it
    /// allocated.
    #[no_mangle]
    pub unsafe extern "C" fn fivers_free(ptr: i32, size: i32, align: i32) {
        let (Ok(size), Ok(align)) = (usize::try_from(size), usize::try_from(align)) else {
            return;
        };
        if ptr == 0 || size == 0 {
            return;
        }
        if let Ok(layout) = std::alloc::Layout::from_size_align(size, align.max(1)) {
            std::alloc::dealloc(ptr as *mut u8, layout);
        }
    }

    #[no_mangle]
    pub extern "C" fn fivers_main() {
        install_panic_hook();
        #[cfg(feature = "log")]
        crate::logger::install();
        enter(start);
    }

    /// # Safety
    ///
    /// Each pointer and length pair must be a readable span of the module's
    /// memory, as the host passes it, valid until the call returns.
    #[no_mangle]
    pub unsafe extern "C" fn fivers_on_event(
        name_ptr: *const u8,
        name_len: usize,
        payload_ptr: *const u8,
        payload_len: usize,
        source_ptr: *const u8,
        source_len: usize,
    ) {
        let name = String::from_utf8_lossy(bytes(name_ptr, name_len));
        let payload = bytes(payload_ptr, payload_len);
        let source = String::from_utf8_lossy(bytes(source_ptr, source_len));
        enter(|| events::dispatch(&name, payload, &source));
    }

    /// When the script next needs a tick, in game time: see
    /// `executor::next_tick_at`. The server runtime and the client bridge
    /// skip the ticks before it, as the Lua scheduler skips its sleeping
    /// threads.
    #[no_mangle]
    pub extern "C" fn fivers_next_tick() -> f64 {
        executor::next_tick_at()
    }

    #[no_mangle]
    pub extern "C" fn fivers_on_tick() {
        // Ticks only come from the top of the host's stack: calls that a
        // timeout cut are over.
        abandon_calls(0);
        enter(executor::tick);
    }

    /// # Safety
    ///
    /// `args_ptr` and `args_len` must be a readable span of the module's
    /// memory, as the host passes it, valid until the call returns.
    #[no_mangle]
    pub unsafe extern "C" fn fivers_call_ref(
        idx: i32,
        args_ptr: *const u8,
        args_len: usize,
    ) -> i32 {
        let args = bytes(args_ptr, args_len);
        match enter(|| refs::call_ref(idx, args)) {
            Ok(result) => {
                set_return(&result);
                0
            }
            Err(message) => {
                set_return(message.as_bytes());
                1
            }
        }
    }

    #[no_mangle]
    pub extern "C" fn fivers_duplicate_ref(idx: i32) -> i32 {
        refs::duplicate_ref(idx)
    }

    #[no_mangle]
    pub extern "C" fn fivers_remove_ref(idx: i32) {
        enter(|| refs::remove_ref(idx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    thread_local! {
        static ORDER: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    fn push(name: &'static str) {
        ORDER.with(|order| order.borrow_mut().push(name));
    }

    #[test]
    fn registrations_run_before_main() {
        register(Registration::Main(|| push("main")));
        register(Registration::Item(|| push("a")));
        register(Registration::Item(|| push("b")));
        start();
        start();
        assert_eq!(
            ORDER.with(|order| order.borrow().clone()),
            ["a", "b", "main"]
        );
    }

    #[test]
    fn two_mains_run_neither() {
        fn noop() {}
        let (items, main) = plan(&[
            Registration::Main(noop),
            Registration::Item(noop),
            Registration::Main(noop),
        ]);
        assert_eq!(items.len(), 1);
        assert_eq!(
            main.unwrap_err(),
            "the script has 2 #[fivers::main] functions: none of them runs"
        );

        let (items, main) = plan(&[Registration::Item(noop)]);
        assert_eq!(items.len(), 1);
        assert!(main.unwrap().is_none());
    }

    #[test]
    fn enter_runs_woken_tasks() {
        let ran = Rc::new(Cell::new(0));
        let inner = ran.clone();
        enter(|| {
            let nested = inner.clone();
            executor::spawn(async move { nested.set(nested.get() + 1) });
            // Moves the task to the ready queue.
            executor::tick();
            // Nested calls do not run the tasks; the outermost one does.
            enter(|| ());
            assert_eq!(inner.get(), 0);
        });
        assert_eq!(ran.get(), 1);
    }

    // Off wasm a panic unwinds: the tests below stand for a trap by calling
    // what the panic hook calls, then let the frames return as if gone.

    #[test]
    fn a_panic_in_a_task_ends_the_task() {
        let lost = executor::spawn(async {
            abandon_innermost_call();
            std::future::pending::<()>().await;
        });
        let seen = Rc::new(Cell::new(None));
        let out = seen.clone();
        executor::spawn(async move { out.set(Some(lost.await)) });

        executor::run_test_tick();
        // The handle gives None, as for an aborted task, and the waiting
        // task ran in the same call.
        assert_eq!(seen.get(), Some(None));
        assert_eq!(executor::task_count(), 0);
        assert!(CALLS.with(|calls| calls.borrow().is_empty()));
    }

    #[test]
    fn a_panic_in_a_nested_call_keeps_the_outer_call() {
        let ran = Rc::new(Cell::new(0));
        let count = ran.clone();
        let task = executor::spawn(async move {
            // A call into the script made while the task runs, as when it
            // calls a function reference that triggers an event of the
            // script: only that call is cut.
            enter(|| {
                assert_eq!(CALLS.with(|calls| calls.borrow().len()), 2);
                abandon_innermost_call();
            });
            assert_eq!(CALLS.with(|calls| calls.borrow().len()), 1);
            count.set(count.get() + 1);
            executor::next_tick().await;
            count.set(count.get() + 1);
        });

        executor::run_test_tick();
        assert_eq!(ran.get(), 1);
        executor::run_test_tick();
        assert_eq!(ran.get(), 2);
        assert!(task.is_finished());
        assert_eq!(executor::task_count(), 0);
    }

    #[test]
    fn calls_cut_without_the_hook_end_with_the_outer_call() {
        // A timeout traps without a panic: the outer call clears the inner
        // call's entry and the task it was polling when it returns.
        let inner = Rc::new(RefCell::new(None));
        let handle = inner.clone();
        enter(|| {
            CALLS.with(|calls| calls.borrow_mut().push(executor::poll_depth()));
            *handle.borrow_mut() = Some(executor::spawn_now(async {
                // The inner call is still on the stack, as after a trap.
                std::future::pending::<()>().await;
            }));
            assert_eq!(CALLS.with(|calls| calls.borrow().len()), 2);
        });
        assert!(CALLS.with(|calls| calls.borrow().is_empty()));
        // spawn_now's poll returned normally here, so its task lives on.
        let task = inner.borrow_mut().take().unwrap();
        assert!(!task.is_finished());
        task.abort();
        assert_eq!(executor::task_count(), 0);
    }

    #[test]
    fn panic_text() {
        static TEXT: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|info| {
            let message = panic_message(info);
            if message.contains("boom") {
                *TEXT.lock().unwrap() = message;
            }
        }));
        let _ = std::panic::catch_unwind(|| panic!("boom {}", 1));
        std::panic::set_hook(previous);
        let text = TEXT.lock().unwrap();
        assert!(text.starts_with("^1SCRIPT ERROR: panicked at "), "{text}");
        assert!(text.contains("guest.rs:"), "{text}");
        assert!(text.ends_with(": boom 1^7"), "{text}");
    }
}
