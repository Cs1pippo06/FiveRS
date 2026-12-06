---
title: Client scripts (preview)
---

# Client scripts (preview)

A Rust script can run on each player's game, not only on the server. The game client cannot load the FiveRS runtime, which is a server component, but its JS runtime runs WebAssembly. The **client bridge**, `fivers-client.js`, is a JS client script that loads the module and gives it the same host interface as the server runtime, built on the functions of the JS runtime. The same SDK, the same macros and the same `async` code run on both sides.

Client scripts are a preview in 0.10: they work in FiveM and were checked in the game, but client natives have no generated functions yet, and the list under [Not yet](#not-yet) is still open.

## A first client script

A client script is a script crate with one more setting in `Cargo.toml`:

```toml
[package]
name = "whereami"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
fivers = { git = "https://github.com/Cs1pippo06/FiveRS", tag = "v0.10.0" }

[package.metadata.fivers]
side = "client"
```

The script is written as on the server:

```rust
use fivers::native::{NativeCall, ResultKind};
use fivers::prelude::*;

const PLAYER_PED_ID: u64 = 0xD80958FC74E988A6;
const GET_ENTITY_COORDS: u64 = 0x3FEF770D40960D5A;

#[fivers::main]
fn main() {
    commands::register_command("whereami", false, || {
        let ped = NativeCall::new()
            .invoke(PLAYER_PED_ID, ResultKind::Int)
            .map_or(0, |r| r.int(0));
        let at = NativeCall::new()
            .int(ped.into())
            .bool(true)
            .invoke(GET_ENTITY_COORDS, ResultKind::Vector3)
            .map(|r| r.vector3(0))
            .unwrap_or_default();
        println!("You are at {:.1} {:.1} {:.1}", at.x, at.y, at.z);
        let _ = events::trigger_server_event("whereami:position", &(at.x, at.y, at.z));
    })
    .expect("registering /whereami");
}
```

`cargo fivers build` makes the resource:

```text
whereami/
├── fxmanifest.lua      written by cargo fivers build
├── fivers-client.js    the client bridge
└── script.wasm         the script
```

```lua
-- Written by cargo fivers build for the package whereami.
fx_version 'cerulean'
game 'gta5'

version '0.1.0'

fivers_client_script 'script.wasm'
client_script 'fivers-client.js'
files { 'script.wasm' }
```

Copy the folder to the server's `resources` and `ensure whereami`, as for any resource. The bridge is plain JS and the module a file that the server sends to the players with the resource. `println!` and the logger print in the F8 console of the game.

The complete example, with a task that notices when the player gets into a vehicle and a street name read through out-parameters, is [`examples/whereami`](https://github.com/Cs1pippo06/FiveRS/tree/main/examples/whereami/src/lib.rs).

## What works

Checked in FiveM:

- **Natives** of the game, through `NativeCall` with the hash: integers, floats, strings, vectors, out-parameters, natives with no result.
- **Events**: `#[fivers::net_event]` with events from the server and their arguments (a `Vector3` included), and `events::trigger_server_event` to the server.
- **Commands**, typed in the F8 console: the command handler is a function reference that the game calls.
- **Async**: `spawn` and `wait`, on the ticks of the game.
- **Time**: `fivers::now()` is the game timer, `std::time::Instant` is real time.
- `fivers::is_server()` returns `false`, for code shared by both sides.

The rest of the SDK goes through the same imports, but was not checked on the client yet: exports between client scripts, local events, `fivers::time`.

The server natives of `fivers::natives::server` do not exist on the client: calling one does nothing and returns zero.

## Client and server in one project

`cargo fivers build` makes one resource per crate: a client crate and a server crate make two resources, which talk through net events. Both can live in one Cargo workspace and be built with `-p`. A single resource that holds both modules needs its own `fxmanifest.lua` for now, with the two modules under different names.

## How the bridge works

1. The resource lists `fivers-client.js` as its client script and the module in `files`; the metadata `fivers_client_script` names the module.
2. When the resource starts on a player's game, the bridge reads the module with `readbuffer`, compiles it with `WebAssembly.Module`, and instantiates it with the FiveRS imports and a small set of WASI functions: the clocks, the random source, and stdout and stderr, which go to the F8 console.
3. The `invoke` import turns the argument records of the SDK into a call of `Citizen.invokeNative`, with the same rules as the JS runtime for strings, binary data, out-parameters and results. A tiny WebAssembly module, built by the bridge when it loads, splits the 64-bit native hash into two 32-bit numbers before it reaches JS, which saves turning it into a `BigInt` on every call.
4. Ticks, events and function references come from the hooks of the JS runtime: `setTick`, `addRawEventListener`, which delivers the raw MessagePack of an event, and `Citizen.makeRefFunction`.

The [ABI reference](../reference/abi.md) describes the interface; the bridge implements version 1.1 without the TCP imports, which return an error on the client.

## Differences from the server

- **No deadline.** On the server every call into a script has a time limit (`wasm_callTimeoutMs`). The JS runtime of the client has none: a Rust loop that never ends freezes the game, as a JS one does.
- **No sandbox of its own.** The module runs inside the JS runtime of the game, with what a JS client script can do, no more and no less.
- **The module is public.** Like Lua and JS client scripts, the `.wasm` file is sent to every player. Compiled code is harder to read than a script, but it is not protected.
- **Random numbers** come from `crypto.getRandomValues` when the runtime has it, and from `Math.random` otherwise, which is not a secure source: do not make keys or tokens on the client.
- **No TCP.** `fivers::net` is for the server.

## Performance

Time per call in the game, through the bridge, against the same code in JS: the median of three runs in FiveM on Windows.

![FiveRS on the game client: time per call of JS and Rust](../../benchmarks/results/0.10.0-client-windows-light.svg#gh-light-mode-only)
![FiveRS on the game client: time per call of JS and Rust](../../benchmarks/results/0.10.0-client-windows-dark.svg#gh-dark-mode-only)

| Operation | JS | Rust | Rust compared with JS |
|---|---:|---:|---|
| Sort 1000 numbers | 168 µs | **10.3 µs** | 16.4× faster |
| Build a string of 100 numbers | **1.06 µs** | 2.27 µs | 2.1× slower |
| `GetGameTimer` | **250 ns** | 354 ns | 1.4× slower |
| `GetHashKey('adder')` | **463 ns** | 638 ns | 1.4× slower |
| `DisableControlAction`, no result | **252 ns** | 402 ns | 1.6× slower |
| `GetEntityCoords`, a vector | **778 ns** | 948 ns | 1.2× slower |
| `GetGroundZFor_3dCoord`, an out-parameter | 8.66 µs | 8.79 µs | level |
| `GetCurrentResourceName`, a string back | **696 ns** | 1.07 µs | 1.5× slower |

- **Script logic is 16 times faster than JS**, as on the server.
- **A native call costs 0.1 to 0.4 µs more than from JS**: each call crosses from WebAssembly into JS and then into the game, where a JS script makes only the second step. Natives that do real work in the game, such as the ground height, cost the same. In 0.10 the bridge got about three times faster: `GetHashKey` went from 1.4 to 2 µs to 0.64 µs.
- **Strings cost more**, because they are copied between the module's memory and JS.

A script that calls a few hundred natives per frame spends a fraction of a millisecond on the difference. The benchmark resources are [`benchmarks/client-rust`](https://github.com/Cs1pippo06/FiveRS/tree/main/benchmarks/client-rust) and [`benchmarks/resources/bench-client-js`](https://github.com/Cs1pippo06/FiveRS/tree/main/benchmarks/resources/bench-client-js): build the first with `cargo fivers build`, `ensure` both, and type `/bench_client_rust` and `/bench_client_js` in the F8 console.

## Not yet

- Generated client natives, as `fivers::natives::server` is for the server: today client natives are called by hash.
- NUI: messages to the page, focus and NUI callbacks, for interfaces made with React or any web framework.
- RedM: the bridge should work in its JS runtime too, but it was not tested there.
- One resource with client and server modules built by `cargo fivers build`.
