---
title: Introduction
slug: /
---

# FiveRS

FiveRS lets you write FiveM server scripts in Rust. A script is compiled to WebAssembly and runs in a sandbox inside FXServer, next to the Lua, JS and C# runtimes. It uses the same natives, events, exports, commands, function references, state bags, convars and KVP as a Lua script, so Rust and Lua resources call each other without knowing what the other is written in.

```rust
use fivers::prelude::*;

/// From Lua: `TriggerEvent('shop:buy', 'water', 2)`.
#[fivers::event("shop:buy")]
fn buy(item: String, count: u32) {
    println!("buying {count} {item}");
}

/// From Lua: `exports.shop:price('water')`.
#[fivers::export]
fn price(item: String) -> Option<u32> {
    match item.as_str() {
        "water" => Some(5),
        _ => None,
    }
}
```

## How it works

FiveRS has two parts:

- **The runtime**, `citizen-scripting-wasm.dll` on Windows and `libcitizen-scripting-wasm.so` on Linux. FXServer loads its scripting runtimes as components: Lua, JS and C# are components, and FiveRS adds one more. It runs WebAssembly modules with [Wasmtime](https://wasmtime.dev), checks every call a script makes, and stops a script that runs too long or uses too much memory. Server owners install it once; see [Installation](server/installation.md).
- **The SDK**, the `fivers` crate, with `cargo fivers` to create and build scripts. A script is a normal Rust crate: Cargo, crates.io, `serde`, tests and your editor work as usual. See [Your first script](scripting/getting-started.md).

A Rust resource is a folder with an `fxmanifest.lua` and a `.wasm` module, started with `ensure` like any other. A resource can hold a Rust module and Lua or JS scripts together.

## Why Rust

- **Types.** Event arguments, exports and state bag values are Rust types decoded with `serde`: a wrong argument is an error you see, not a `nil` that travels.
- **Speed.** Events, exports and data handling run about twice as fast as in Lua; see the [benchmarks](reference/faq.md#how-fast-is-it).
- **Safety.** A panic or an endless loop stops the call with a script error. The server and the other resources keep running.
- **Crates.** A script can use crates from crates.io that build for `wasm32-wasip1` and need no threads, files or sockets, such as `serde_json`, which the examples use.

## Status

Version 0.12 is a preview: the server runtime is complete on Windows and Linux, for the official FXServer build 38435 ([compatibility](reference/compatibility.md)), and scripts can open TCP connections to the addresses the owner allows. [Client scripts](client/bridge.md) run in the game as a preview, with all the client natives generated.

## Where to go next

| You want to | Read |
|---|---|
| Install FiveRS on a server | [Installation](server/installation.md) |
| Write a first script | [Your first script](scripting/getting-started.md) |
| Port a Lua script | [From Lua to Rust](from-lua.md) |
| Find a native | [Natives](natives/index.md) |
| See complete resources | [Examples](examples.md) |
