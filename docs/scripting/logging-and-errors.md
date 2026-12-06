---
title: Logging and errors
---

# Logging and errors

## Printing

`println!` and `eprintln!` print on the server console, under the resource's name, one line at a time. `eprintln!` lines are red.

## Logging

The SDK installs a logger for the [`log`](https://docs.rs/log) crate before `main`:

```rust
fivers::log::info!("shop opened");          // [INFO  my_script] shop opened
fivers::log::warn!("stock is low: {}", 3);
```

The level is `Info` by default; change it with:

```rust
fivers::logger::set_level(fivers::log::LevelFilter::Debug);
```

To use another logger, turn off the `log` feature of `fivers`.

## Errors

The functions of the SDK return `fivers::Result<T>`. `fivers::Error` has a variant per cause:

| Variant | Cause |
|---|---|
| `Native` | a native failed |
| `Decode`, `Encode` | a value did not convert from or to MessagePack, such as an argument of the wrong type |
| `Export` | an export failed; the error names the export and the resource |
| `Ref` | a function reference failed, for example because its resource stopped |
| `Abi` | the runtime refused a call |

`Error` implements `std::error::Error` and `Display`, so handlers and `main` can return `fivers::Result<T>` and use `?`. The error's text is what the caller and the console see:

```rust
use fivers::prelude::*;

#[fivers::export]
fn price(item: String) -> Result<u32> {
    let price: u32 = exports::call_export("catalog", "price", &(item,))?;
    Ok(price * 2)
}
```

A handler can return its own error type too: `Result<T, E>` works with any `E: Display`.

## Script errors

An error returned by a handler, a panic, or a call stopped by [`wasm_callTimeoutMs`](../server/configuration.md#convars) prints a script error with the script's backtrace:

```text
SCRIPT ERROR in my_script (fivers_on_event): ...
```

The function names in the backtrace come from the module's name section, which the release profile of `cargo fivers new` keeps. The script keeps running after a script error, as a Lua script does.
