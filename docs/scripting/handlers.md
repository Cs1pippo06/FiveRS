---
title: Handlers
---

# Handlers

Most of a script is functions that the server calls: event handlers, exports, commands. The SDK registers them with attribute macros and converts their arguments and results.

## The macros

The macros register a function when the script starts, before `main` runs.

| Macro | Lua |
|-------|-----|
| `#[fivers::main]` | the body of the script |
| `#[fivers::event("name")]` | `AddEventHandler('name', fn)` |
| `#[fivers::net_event("name")]` | `RegisterNetEvent('name', fn)` |
| `#[fivers::export]`, `#[fivers::export("name")]` | `exports('name', fn)`; the default name is the function's |
| `#[fivers::command]`, `#[fivers::command("name")]`, `#[fivers::command("name", restricted = true)]` | `RegisterCommand('name', fn, restricted)`; the default name is the function's, and `restricted` is `false` |

The name may also be written as an option, `#[fivers::export(name = "name")]`. A wrong attribute fails the build with a message that says what is wrong, such as `#[event] needs the event name` or `unknown option`. Every macro accepts an `async fn`; see [Async tasks](async.md). `main` may return `()` or a `Result`; an error is printed as a script error.

```rust
use fivers::prelude::*;

#[fivers::main]
async fn main() -> Result<()> {
    wait(1000).await;
    println!("one second after the start");
    Ok(())
}

#[fivers::net_event("shop:buy")]
fn buy(item: String, count: u32) {
    println!("{:?} buys {count} {item}", events::source());
}

#[fivers::export]
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[fivers::command("heal", restricted = true)]
fn heal(source: i32, args: Vec<String>) {
    println!("{source} heals {args:?}");
}
```

The same registrations exist as functions, for handlers added or removed while the script runs: `events::on`, `exports::export`, `commands::register_command` and the others in the following pages.

## Arguments

A handler is a function or closure with up to 12 parameters. Each parameter is decoded from the arguments with `serde`, so it can be:

- a number, `bool` or `String`;
- `Vec<T>`, `HashMap<K, V>` or `BTreeMap<K, V>`, from a Lua table;
- `Vector2`, `Vector3`, `Vector4` or `Quaternion`, from a Lua vector;
- `FuncRef`, from a Lua function;
- `Value`, for any value;
- any struct or enum that derives `Deserialize`.

Lua's rules apply: a missing argument is `nil`, so an `Option` parameter gets `None`, and extra arguments are ignored. An argument that does not decode into its parameter's type fails the call with an error that names the parameter's position.

```rust
use serde::Deserialize;

#[derive(Deserialize)]
struct Order {
    item: String,
    count: u32,
    note: Option<String>,
}

/// From Lua: TriggerEvent('shop:order', { item = 'water', count = 2 })
#[fivers::event("shop:order")]
fn order(order: Order) {
    println!("{} x {}", order.count, order.item);
}
```

## Results

What a handler returns goes back to the caller, such as the resource that called an export:

| Rust return type | What the caller gets |
|---|---|
| `()` | nothing |
| a number, `bool`, `String`, `&'static str`, a vector, `Value` | one value |
| `Vec`, `HashMap`, `BTreeMap` | a table |
| `Option<T>` | the value, or `nil` |
| a tuple of 2 to 8 items | several values, as `return a, b` in Lua |
| `Ret(x)` | any `Serialize` value |
| `Result<T, E>` | `T`, or an error with the text of `E` |

An `Err` reaches the caller as a Lua error would: a Lua caller that uses `pcall` gets the message, and the console prints `SCRIPT ERROR: ...`.

## Panics

A panic ends the current call with a script error, `SCRIPT ERROR: panicked at <file>:<line>: <message>`, and a backtrace. The script keeps running and later calls work, as a Lua script keeps running after an error in a handler. A panic stops the call where it is, so state that the call was changing may be left half done: where an error is expected, return an `Err` instead.
