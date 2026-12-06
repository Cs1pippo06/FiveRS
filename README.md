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

> **Version 0.9.2, preview.** The server runtime is complete on Windows. It works with the official FXServer build **38435**. Linux comes before 1.0. The client is planned after 1.0.

## Performance

![FiveRS performance: Lua, JS and Rust on the same server](benchmarks/results/0.9.2-windows-light.svg#gh-light-mode-only)
![FiveRS performance: Lua, JS and Rust on the same server](benchmarks/results/0.9.2-windows-dark.svg#gh-dark-mode-only)

The same operations, written in Lua, JS and Rust and timed in turns on the same server. Rust is the fastest of the three in every test. Against Lua: script logic up to **32 times faster**, events, exports and serialization **2 to 4 times faster**, native calls up to **1.8 times faster**, restarts **1.5 times faster**. Against JS it is level on building a string and ahead everywhere else, up to 13 times.

The resources, the full results and how to measure them on your own server are in [`benchmarks/`](benchmarks/README.md).

## How it works

FiveRS has two parts:

- **The runtime**, `citizen-scripting-wasm.dll`, a scripting component that you add to FXServer next to the Lua, JS and C# runtimes. It runs WebAssembly modules with [Wasmtime](https://wasmtime.dev). It is distributed as a binary, in the [releases](../../releases).
- **The SDK**, in this repository: the `fivers` crate that scripts depend on, the `cargo fivers` command that creates and builds them, and examples.

## Install the runtime on a server

1. Download the official Windows server build **38435** from the [FXServer artifacts](https://runtime.fivem.net/artifacts/fivem/build_server_windows/master/).
2. Download `fivers-0.9.2-windows.zip` from the release and unpack it into the server folder, next to `FXServer.exe`.
3. Stop the server if it runs, and double-click `install.cmd`. It checks the FXServer build and the DLL, then adds the runtime to `components.json`.
4. Start the server and type `wasm_stats` in its console. It prints `wasm_stats: runtimes=0 stores=0 modules=0` when the runtime is loaded.

[Installation](docs/server/installation.md) has the installation by hand, the updates of FXServer and how to remove FiveRS; [Configuration](docs/server/configuration.md) has the convars and console commands.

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

[Your first script](docs/scripting/getting-started.md) goes on from here, and [From Lua to Rust](docs/from-lua.md) puts each Lua construct next to its Rust form. The API reference is in the crate documentation: `cargo doc -p fivers --open`.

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

What a script can do is also the same: see [Security](docs/server/security.md).

## Documentation

The documentation is at **[cs1pippo06.github.io/FiveRS](https://cs1pippo06.github.io/FiveRS/)**, with search and versions. Its pages are in [`docs/`](docs/intro.md) and the site in `website/`.

- Server: [installation](docs/server/installation.md), [configuration](docs/server/configuration.md), [troubleshooting](docs/server/troubleshooting.md), [security](docs/server/security.md)
- Scripting: [your first script](docs/scripting/getting-started.md), [resources and fxmanifest](docs/scripting/resources.md), [events](docs/scripting/events.md), [exports](docs/scripting/exports.md), [natives](docs/scripting/natives.md), [async tasks](docs/scripting/async.md), [state bags](docs/scripting/state-bags.md) and more
- [From Lua to Rust](docs/from-lua.md)
- [Natives reference](docs/natives/index.md): every server native, by category, with its Rust signature
- [Performance](docs/performance.md)
- [ABI reference](docs/reference/abi.md): the interface between the runtime and a module, for those who write their own bindings
- [FAQ](docs/reference/faq.md) and [changelog](CHANGELOG.md)

Contributions are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md). Report security problems privately, as [SECURITY.md](SECURITY.md) describes.

## License

The SDK, the tools and the examples in this repository are licensed under either of [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option. The runtime binary is distributed separately, with its own terms.

FiveRS is an independent project. It is not affiliated with or endorsed by Cfx.re or Rockstar Games. FiveM and FXServer are their trademarks.
