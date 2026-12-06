//! An `async` `#[fivers::main]`: it runs as a task, driven by the ticks, and
//! its error is printed as a script error.

use std::cell::Cell;

use fivers::prelude::*;

thread_local! {
    static STEP: Cell<u32> = const { Cell::new(0) };
}

#[fivers::main]
async fn main() -> Result<()> {
    STEP.with(|step| step.set(1));
    next_tick().await;
    STEP.with(|step| step.set(2));
    // Off wasm the natives fail: the error is printed, nothing panics.
    fivers::natives::server::try_get_num_player_indices()?;
    STEP.with(|step| step.set(3));
    Ok(())
}

#[test]
fn async_main_runs_as_a_task() {
    let step = || STEP.with(Cell::get);
    assert_eq!(step(), 0);
    fivers::start_for_tests();
    assert_eq!(step(), 1);
    assert_eq!(executor::task_count(), 1);
    executor::run_test_tick();
    assert_eq!(step(), 2);
    assert_eq!(executor::task_count(), 0);
}
