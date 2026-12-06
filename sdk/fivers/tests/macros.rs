//! The attribute macros, off wasm: the constructors run when the test binary
//! loads, and `start` registers the functions on the thread of each test.

use std::cell::RefCell;

use fivers::events::{self, Source};
use fivers::exports::export_event_name;
use fivers::prelude::*;

thread_local! {
    static SEEN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn see(text: impl Into<String>) {
    SEEN.with(|seen| seen.borrow_mut().push(text.into()));
}

fn seen() -> Vec<String> {
    SEEN.with(|seen| seen.borrow().clone())
}

#[fivers::main]
fn main() {
    // The handlers of the attributes are registered before main.
    see(format!("main {}", events::handler_count("t:local")));
}

#[fivers::event("t:local")]
fn local(a: i32, b: String) {
    see(format!("local {a} {b} {:?}", events::source()));
}

#[fivers::event("t:fails")]
fn fails(ok: bool) -> std::result::Result<(), String> {
    see(format!("fails {ok}"));
    if ok {
        Ok(())
    } else {
        Err("no".into())
    }
}

#[fivers::event("t:async")]
async fn later(text: String) {
    see(format!("async start {text}"));
    next_tick().await;
    see(format!("async end {text}"));
}

#[fivers::net_event("t:net")]
fn from_client(value: u8) {
    see(format!("net {value}"));
}

#[fivers::export]
fn r#add(a: i32, b: i32) -> i32 {
    a + b
}

#[fivers::export("named")]
async fn exported_async() -> String {
    "named".into()
}

#[fivers::command("t_cmd", restricted = true)]
fn command(source: i32) {
    see(format!("command {source}"));
}

#[test]
fn functions_are_registered_when_the_script_starts() {
    assert_eq!(events::handler_count("t:local"), 0);
    fivers::start_for_tests();
    // Once per thread.
    fivers::start_for_tests();
    assert_eq!(events::handler_count("t:local"), 1);

    for event in ["t:local", "t:fails", "t:async", "t:net"] {
        assert_eq!(events::handler_count(event), 1, "{event}");
    }
    // Exports are handlers of their events; the resource is `test` here.
    assert_eq!(events::handler_count(&export_event_name("test", "add")), 1);
    assert_eq!(
        events::handler_count(&export_event_name("test", "named")),
        1
    );
    assert_eq!(
        events::handler_count(&export_event_name("test", "exported_async")),
        0
    );

    events::trigger_event("t:local", &(1, "x")).unwrap();
    events::trigger_event("t:fails", &(true,)).unwrap();
    events::trigger_event("t:fails", &(false,)).unwrap();
    events::trigger_event("t:net", &(7,)).unwrap();
    events::trigger_event("t:async", &("a",)).unwrap();

    let seen = seen();
    assert!(seen[0].starts_with("main "), "{seen:?}");
    assert_eq!(
        &seen[1..],
        [
            format!("local 1 x {:?}", Source::None),
            "fails true".into(),
            "fails false".into(),
            "net 7".into(),
            "async start a".into(),
        ]
    );

    executor::run_test_tick();
    assert_eq!(seen.len() + 1, self::seen().len());
    assert_eq!(self::seen().last().unwrap(), "async end a");
}

#[test]
fn main_sees_its_handlers() {
    fivers::start_for_tests();
    assert_eq!(seen().first().map(String::as_str), Some("main 1"));
}

#[test]
fn exports_answer_callers() {
    fivers::start_for_tests();
    let sum: i32 = exports::call_export("test", "add", &(2, 3)).unwrap();
    assert_eq!(sum, 5);

    let task = spawn(async {
        let text: String = exports::call_export_async("test", "named", &())
            .await
            .unwrap();
        see(format!("export {text}"));
    });
    executor::run_test_tick();
    assert!(task.is_finished());
    assert_eq!(seen().last().map(String::as_str), Some("export named"));
}
