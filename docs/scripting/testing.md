---
title: Testing
---

# Testing

A script's unit tests run on your machine with `cargo test`, where there is no server.

`fivers::start_for_tests()` starts the script as the runtime would: the functions of the macros are registered and `main` runs, once per test thread. Events, exports and function references then work inside the script; natives fail with `Error::Abi`. In tests the script's resource is named `test`, so it calls its own exports as `("test", name)`.

```rust
#[cfg(test)]
mod tests {
    use fivers::prelude::*;

    #[test]
    fn hello_is_registered() {
        fivers::start_for_tests();
        assert_eq!(events::handler_count("my_script:hello"), 1);
    }

    #[test]
    fn add_works() {
        fivers::start_for_tests();
        let sum: i64 = exports::call_export("test", "add", &(2, 3)).unwrap();
        assert_eq!(sum, 5);
    }
}
```

## Time

`executor::set_test_clock(ms)` sets the game time, and `executor::run_test_tick()` runs a tick: the tasks whose waits are over go on.

```rust
#[test]
fn reminder_fires_after_a_second() {
    fivers::start_for_tests();
    executor::set_test_clock(0);
    let fired = std::rc::Rc::new(std::cell::Cell::new(false));
    let flag = fired.clone();
    set_timeout(1000, move || flag.set(true));

    executor::set_test_clock(999);
    executor::run_test_tick();
    assert!(!fired.get());

    executor::set_test_clock(1000);
    executor::run_test_tick();
    assert!(fired.get());
}
```

## Logic without the SDK

Code that does not touch the server, such as parsing, prices or rules, is plain Rust: keep it in functions that take and return values, and test it as any Rust code.
