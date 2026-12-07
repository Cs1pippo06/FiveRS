---
title: Your first script
---

# Your first script

This page goes from nothing to a Rust script running on a server. New to Rust? [The Rust Book](https://doc.rust-lang.org/book/) teaches the language; the first chapters are enough to write scripts.

## What you need

- **Rust**, from [rustup.rs](https://rustup.rs). On Windows, rustup also needs the C++ build tools of Visual Studio, which `cargo install` uses to build `cargo fivers`: when rustup asks, let it install them, or install the "Desktop development with C++" workload of [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/). Then add the WebAssembly target:

  ```sh
  rustup target add wasm32-wasip1
  ```

- **`cargo fivers`**, which creates and builds scripts:

  ```sh
  cargo install --git https://github.com/Cs1pippo06/FiveRS cargo-fivers
  ```

- A server with the FiveRS runtime, to run the script: see [Installation](../server/installation.md).

## Create the script

```sh
cargo fivers new my_script
cd my_script
```

`cargo fivers new` makes a crate:

```text
my_script/
├── .cargo/
│   └── config.toml
├── Cargo.toml
├── .gitignore
└── src/
    └── lib.rs
```

`Cargo.toml` depends on `fivers` and builds a `cdylib`, the kind of library that becomes a WebAssembly module. Its release profile is made for scripts: optimized for speed, with link-time optimization and `panic = "abort"`, and with function names kept so that backtraces stay readable. `.cargo/config.toml` adds the compiler flags that make scripts faster in the runtime ([build settings](../reference/cargo-fivers.md#build-settings)).

```toml
[package]
name = "my_script"
version = "0.1.0"
edition = "2021"
publish = false

[lib]
crate-type = ["cdylib"]

[dependencies]
fivers = { git = "https://github.com/Cs1pippo06/FiveRS" }

[profile.release]
opt-level = 3
lto = true
panic = "abort"
strip = "debuginfo"
```

`src/lib.rs` is the script:

```rust
use fivers::natives::server as natives;

#[fivers::main]
fn main() {
    let resource = natives::get_current_resource_name().unwrap_or_default();
    println!("{resource} started");
}

/// From Lua: `TriggerEvent('my_script:hello', 'world')`.
#[fivers::event("my_script:hello")]
fn hello(who: String) {
    println!("hello {who}");
}
```

- `#[fivers::main]` runs once when the resource starts, as the body of a Lua script does.
- `#[fivers::event("my_script:hello")]` is `AddEventHandler('my_script:hello', ...)`. The argument is decoded into a `String`; see [Handlers](handlers.md).
- `println!` prints on the server console, under the resource's name.

## Build it

```sh
cargo fivers build
```

```text
Built the resource my_script in target/fivers/my_script (212 KiB)
```

The resource folder holds the module, `script.wasm`, and an `fxmanifest.lua` written from `Cargo.toml`:

```lua
-- Written by cargo fivers build for the package my_script.
fx_version 'cerulean'
game 'common'

version '0.1.0'

server_script 'script.wasm'
```

## Run it

Copy `target/fivers/my_script` into the server's `resources` folder, or build straight into it:

```sh
cargo fivers build --out C:/fxserver-data/resources
```

Add `ensure my_script` to `server.cfg`, or type it in the console:

```text
> ensure my_script
[ script:my_script] my_script started
```

Trigger the event from any Lua resource:

```lua
TriggerEvent('my_script:hello', 'world')
```

```text
[ script:my_script] hello world
```

## Change it

Edit `src/lib.rs`, build again and restart the resource: `restart my_script`. The runtime compiles the new module when the resource starts; a restart with an unchanged module reuses the compiled one.

## Update

A new FiveRS release brings a new `cargo fivers` and a new SDK. Update both:

```sh
cargo install --git https://github.com/Cs1pippo06/FiveRS cargo-fivers --force
cargo update -p fivers
```

`Cargo.lock` keeps the version of the SDK that the first build fetched, so a script keeps building with it until `cargo update -p fivers` moves it to the latest one. Build again and restart the resource. The [changelog](https://github.com/Cs1pippo06/FiveRS/blob/main/CHANGELOG.md) says what changed, and [Compatibility](../reference/compatibility.md) which runtime each version needs.

## A client script

The same steps make a script that runs on each player's game: `cargo fivers new my_script --client`. See [Client scripts](../client/bridge.md).

## Next

- [Resources and fxmanifest](resources.md): the resource folder, your own manifest, and Lua files next to the module.
- [Handlers](handlers.md): the macros, and how arguments and results are converted.
- [From Lua to Rust](../from-lua.md): every Lua construct and its Rust form.
