# FiveRS: Rust scripts for FiveM servers

FiveRS lets you write FiveM server scripts in Rust, and, as a preview, client scripts. A script is compiled to WebAssembly and runs in a sandbox inside FXServer, next to Lua, JS and C#. It uses the same natives, events, exports, commands, function references, state bags, convars and KVP as a Lua script, so a Rust resource and a Lua resource can call each other without knowing what the other is written in.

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

> **Version 0.12.1, preview.** The server runtime is complete on **Windows and Linux**. It works with the official FXServer build **38435**. Scripts can open TCP connections to the addresses the server owner allows, and [client scripts](docs/client/bridge.md) run in the game as a preview, with all the client natives generated.

## Performance

![FiveRS performance: Lua, JS and Rust on the same server](benchmarks/results/0.11.0-windows-light.svg#gh-light-mode-only)
![FiveRS performance: Lua, JS and Rust on the same server](benchmarks/results/0.11.0-windows-dark.svg#gh-dark-mode-only)

The same operations, written in Lua, JS and Rust and timed in turns on the same server. Rust is the fastest of the three in every test. Against Lua: script logic up to **32 times faster**, events, exports and serialization **2 to 4 times faster**, native calls up to **1.7 times faster**, restarts **1.4 times faster**. Against JS it is level on building a string and ahead everywhere else, up to 20 times. On Linux Rust is also the fastest in every test, and gains more over Lua: events and exports 3.2 to 4 times faster ([Linux results](benchmarks/README.md#on-linux)).

### oxmysql, rewritten in Rust

![oxmysql in Rust: FiveRS oxmysql against the original](oxmysql/bench/results/0.1.0-windows-light.svg#gh-light-mode-only)
![oxmysql in Rust: FiveRS oxmysql against the original](oxmysql/bench/results/0.1.0-windows-dark.svg#gh-dark-mode-only)

[FiveRS oxmysql](oxmysql/README.md), in [`oxmysql/`](oxmysql), is a drop-in replacement of oxmysql written with FiveRS: the same exports, the same `MySQL` Lua library and the same results, byte for byte. On the same server and database it runs **2 to 5 times more queries per second**, answers a query in **0.15 ms instead of 1.5 ms**, and the server uses **2.6 times less CPU** and **2.7 times less memory**.

### ESX, rewritten in Rust (beta)

[FiveRS ESX](esx/README.md), in [`esx/`](esx), is es_extended of ESX Legacy 1.16.4 with its server and its client written in Rust, as a replacement of the `es_extended` folder. With FiveRS oxmysql, against Lua ESX with the original oxmysql, the xPlayer methods run **1.3 to 3.2 times faster** and 100 players join **1.8 times faster** ([benchmark](esx/README.md#benchmark)). It is a **beta, not fully tested**: every server module is ported, but most have not been tried in the game yet, and ox_inventory is not supported yet. It is published because the speed results were good; try it on a test server first.

### On the game client

[Client scripts](docs/client/bridge.md), a preview, run an interaction loop **1.4 times faster than Lua** and script logic **12 to 22 times faster**; natives that do work in the game cost the same. One kind of call is slower: a native that returns a vector, such as `GetEntityCoords`, costs **2.7 times more than in Lua**. On the client the module runs inside the game's JS runtime, which makes a new JS array for every vector result, where Lua puts three numbers on its stack; JS scripts pay the same, and no script can avoid it without a change to FiveM itself. [Why some calls are slower than Lua](docs/client/bridge.md#why-some-calls-are-slower-than-lua) explains it.

The resources, the full results, the client measurements and how to measure them on your own server are in [`benchmarks/`](benchmarks/README.md) and [Performance](docs/performance.md).

## How it works

FiveRS has two parts:

- **The runtime**, `citizen-scripting-wasm.dll` on Windows and `libcitizen-scripting-wasm.so` on Linux, a scripting component that you add to FXServer next to the Lua, JS and C# runtimes. It runs WebAssembly modules with [Wasmtime](https://wasmtime.dev). It is distributed as a binary, in the [releases](../../releases).
- **The SDK**, in this repository: the `fivers` crate that scripts depend on, the `cargo fivers` command that creates and builds them, and examples.

## Install the runtime on a server

On Windows:

1. Download the official Windows server build **38435** from the [FXServer artifacts](https://runtime.fivem.net/artifacts/fivem/build_server_windows/master/).
2. Download `fivers-0.12.1-windows.zip` from the release and unpack it into the server folder, next to `FXServer.exe`.
3. Stop the server if it runs, and double-click `install.cmd`. It checks the FXServer build and the DLL, then adds the runtime to `components.json`.

On Linux:

1. Download the official Linux server build **38435** from the [FXServer artifacts](https://runtime.fivem.net/artifacts/fivem/build_proot_linux/master/) and unpack it.
2. Download `fivers-0.12.1-linux.tar.gz` from the release and unpack it into the server folder, the one with `run.sh`.
3. Stop the server if it runs, and run `sh install.sh`. It checks the FXServer build and the files, copies them next to `FXServer` and adds the runtime to `components.json`.

Then start the server and type `wasm_stats` in its console. It prints `wasm_stats: runtimes=0 stores=0 modules=0` when the runtime is loaded.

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

For a client script, `cargo fivers new my_script --client` makes a crate that `cargo fivers build` turns into a client resource.

[Your first script](docs/scripting/getting-started.md) goes on from here, and [From Lua to Rust](docs/from-lua.md) puts each Lua construct next to its Rust form. The API reference is in the crate documentation: `cargo doc -p fivers --open`.

## Natives

Every native that a Lua script has is a Rust function, generated from the same official declarations as the Lua, JS and C# wrappers:

- **385 server natives** in `fivers::natives::server`, and **7,087 client natives** in `fivers::natives::client`, with the `client` feature of the crate.
- **Lua names, in snake_case**: `GetEntityCoords` is `get_entity_coords`, and searching the API documentation for the Lua name finds it. `fivers::raw` has the same functions under their Lua names, for code ported from Lua.
- **Typed**: strings, hashes, vectors and entity handles are Rust types, and a native that writes through pointers returns the values it writes in a tuple, after its result.
- **Errors as in Lua**: each native panics when it fails, as Lua raises an error, and its `try_` form returns a `Result` instead.
- **Linked to the official documentation**: each function links to its page on docs.fivem.net.

```rust
use fivers::natives::client as natives;

let ped = natives::player_ped_id();
let coords = natives::get_entity_coords(ped, true);
let (found, ground) = natives::get_ground_z_for_3d_coord(coords.x, coords.y, coords.z, false);
```

On the client, some natives give their value without calling the game, with the same result: `GetHashKey`, the game timer and the other values that stand still within a frame, and math natives such as `GetDistanceBetweenCoords`. [Natives](docs/scripting/natives.md) has the details, and the [natives reference](docs/natives/index.md) lists every server native by category.

## Examples

[`examples/`](examples/README.md) has six resources: five for the server, each used from Lua through its exports, events, state bags and commands, and one for the client:

| Example | What it shows |
|---------|---------------|
| [`hello`](examples/hello/src/lib.rs) | Commands, an ace, convars and their changes, an export. |
| [`notes`](examples/notes/src/lib.rs) | KVP, resource files, exports that fail with a typed error. |
| [`announcer`](examples/announcer/src/lib.rs) | Cancellable events, function references from Lua, net events. |
| [`timers`](examples/timers/src/lib.rs) | Async tasks, waits, timeouts, async exports. |
| [`garage`](examples/garage/src/lib.rs) | Server entities with typed handles, entity state bags, `GlobalState`. |
| [`whereami`](examples/whereami/src/lib.rs) | A client script: game natives, a command, a task, an event to the server. |

## Compatibility with Lua

The same scenarios run in Lua, JS and Rust on a real server, and their results are compared: natives, events, exports, commands, function references, state bags, convars, KVP and resource restarts. The results must match before a release. Errors reach the caller as script errors, as from Lua, and values pass between the three runtimes in msgpack, as Lua and JS pass them.

What a script can do is also the same: see [Security](docs/server/security.md).

## Documentation

The documentation is at **[cs1pippo06.github.io/FiveRS](https://cs1pippo06.github.io/FiveRS/)**, with search and versions. Its pages are in [`docs/`](docs/intro.md) and the site in `website/`.

- Server: [installation](docs/server/installation.md), [configuration](docs/server/configuration.md), [troubleshooting](docs/server/troubleshooting.md), [security](docs/server/security.md)
- Scripting: [your first script](docs/scripting/getting-started.md), [resources and fxmanifest](docs/scripting/resources.md), [Lua, JS and NUI](docs/scripting/lua-js-nui.md), [events](docs/scripting/events.md), [exports](docs/scripting/exports.md), [natives](docs/scripting/natives.md), [async tasks](docs/scripting/async.md), [state bags](docs/scripting/state-bags.md), [TCP and local time](docs/scripting/network-and-time.md) and more
- [Client scripts](docs/client/bridge.md), a preview: how the client bridge runs Rust in the game
- [From Lua to Rust](docs/from-lua.md)
- [Natives reference](docs/natives/index.md): every server native, by category, with its Rust signature
- [Performance](docs/performance.md)
- [ABI reference](docs/reference/abi.md): the interface between the runtime and a module, for those who write their own bindings
- [FAQ](docs/reference/faq.md) and [changelog](CHANGELOG.md)

Questions, help and news are on the **[Discord server](https://discord.gg/nQubfkTcus)**. Contributions are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md). Report security problems privately, as [SECURITY.md](SECURITY.md) describes.

## License

The SDK, the tools and the examples in this repository are licensed under either of [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option. [`oxmysql/`](oxmysql) is licensed under the LGPL 3.0 or later, as the oxmysql it replaces, and [`esx/`](esx) under the GPL 3.0, as es_extended. The runtime binary is distributed separately, with its own terms.

FiveRS is an independent project. It is not affiliated with or endorsed by Cfx.re or Rockstar Games. FiveM and FXServer are their trademarks.
