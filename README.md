# FiveRS: Rust scripts for FiveM servers

FiveRS lets you write FiveM server scripts in Rust. A script is compiled to WebAssembly and runs in a sandbox inside FXServer, next to Lua, JS and C#. It uses the same natives, events, exports, commands, function references, state bags, convars and KVP as a Lua script, so a Rust resource and a Lua resource can call each other without knowing what the other is written in.

```rust
use fivers::natives::server as natives;
use fivers::prelude::*;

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

/// From Lua: `exports.my_script:add(2, 3)`.
#[fivers::export]
fn add(a: i64, b: i64) -> i64 {
    a + b
}
```

> **Version 0.9, preview.** The server runtime is complete on Windows. It works with the official FXServer build **38435**. Linux comes before 1.0. The client is planned after 1.0.

## How it works

FiveRS has two parts:

- **The runtime**, `citizen-scripting-wasm.dll`, a scripting component that you add to FXServer next to the Lua, JS and C# runtimes. It runs WebAssembly modules with [Wasmtime](https://wasmtime.dev). It is distributed as a binary, in the [releases](../../releases).
- **The SDK**, in this repository: the `fivers` crate that scripts depend on, the `cargo fivers` command that creates and builds them, and examples.

## Install the runtime on a server

1. Download the official Windows server build **38435** from the [FXServer artifacts](https://runtime.fivem.net/artifacts/fivem/build_server_windows/master/).
2. Download `fivers-0.9.0-windows.zip` from the release and unpack it into the server folder, next to `FXServer.exe`.
3. Stop the server if it runs, and double-click `install.cmd`. It checks the FXServer build and the DLL, then adds the runtime to `components.json`.
4. Start the server and type `wasm_stats` in its console. It prints `wasm_stats: runtimes=0 stores=0 modules=0` when the runtime is loaded.

[Installing on a server](docs/server.md) has the installation by hand, the updates of FXServer, the convars and how to remove FiveRS.

## Write a script

You need [Rust](https://rustup.rs) with the `wasm32-wasip1` target:

```sh
rustup target add wasm32-wasip1
cargo install --git https://github.com/Cs1pippo06/FiveRS cargo-fivers
cargo fivers new my_script
cd my_script
cargo fivers build
```

`cargo fivers build` writes the resource to `target/fivers/my_script/`: the module `script.wasm` and an `fxmanifest.lua`. Copy the folder into the server's `resources` and `ensure my_script`.

[Writing scripts with the SDK](docs/sdk.md) is a tour of the SDK: events, exports, commands, function references, natives, async tasks, state bags, KVP and logging. The API reference is in the crate documentation: `cargo doc -p fivers --open`.

## Examples

[`examples/`](examples/README.md) has five resources, each used from Lua through its exports, events, state bags and commands:

| Example | What it shows |
|---------|---------------|
| [`hello`](examples/hello/src/lib.rs) | Commands, an ace, convars and their changes, an export. |
| [`notes`](examples/notes/src/lib.rs) | KVP, resource files, exports that fail with a typed error. |
| [`announcer`](examples/announcer/src/lib.rs) | Cancellable events, function references from Lua, net events. |
| [`timers`](examples/timers/src/lib.rs) | Async tasks, waits, timeouts, async exports. |
| [`garage`](examples/garage/src/lib.rs) | Server entities with typed handles, entity state bags, `GlobalState`. |

## Compatibility with Lua

The same scenarios run in Lua, JS and Rust on a real server, and their results are compared: natives, events, exports, commands, function references, state bags, convars, KVP and resource restarts. The results must match before a release. Errors reach the caller as script errors, as from Lua, and values pass between the three runtimes in msgpack, as Lua and JS pass them.

What a script can do is also the same: see [Security](docs/security.md).

## Performance

The same operations, timed on the same server in turns, in nanoseconds per call (lower is better):

| Operation | Lua | JS | Rust |
|-----------|----:|---:|-----:|
| Event with no arguments | 8 824 | 7 782 | 3 705 |
| Event with a payload | 12 647 | 12 549 | 7 267 |
| Export call | 15 992 | 14 324 | 7 904 |
| msgpack encoding | 2 908 | 4 102 | 1 343 |
| Native call (`GetHashKey`) | 200 | 414 | 432 |
| Resource restart (µs) | 5 400 | 69 450 | 4 500 |

Events, exports and data handling are about twice as fast as in Lua. A single native call costs more than in Lua, because every argument crosses the sandbox boundary. These numbers come from one Windows machine; they show the proportions, not what your server will measure.

## Documentation

- [Installing on a server](docs/server.md)
- [Writing scripts with the SDK](docs/sdk.md)
- [Security](docs/security.md): what the sandbox protects and what it does not
- [ABI reference](docs/abi.md): the interface between the runtime and a module, for those who write their own bindings
- [Changelog](CHANGELOG.md)

## License

The SDK, the tools and the examples in this repository are licensed under either of [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option. The runtime binary is distributed separately, with its own terms.

FiveRS is an independent project. It is not affiliated with or endorsed by Cfx.re or Rockstar Games. FiveM and FXServer are their trademarks.
