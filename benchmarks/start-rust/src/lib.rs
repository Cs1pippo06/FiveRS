//! What a small script does when it starts: an event handler and an export.

use fivers::prelude::*;

#[fivers::event("bench:start:rust")]
fn start_event(_value: Value) {}

#[fivers::export]
fn ping() -> &'static str {
    "pong"
}
