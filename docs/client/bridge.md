---
title: Client scripts (preview)
---

# Client scripts (preview)

A Rust script can run on each player's game, not only on the server. The game client cannot load the FiveRS runtime, which is a server component, but its JS runtime runs WebAssembly. The **client bridge**, `fivers-client.js`, is a JS client script that loads the module and gives it the same host interface as the server runtime, built on the functions of the JS runtime. The same SDK, the same macros and the same `async` code run on both sides.

Client scripts are a preview: they work in FiveM and were checked in the game, and the list under [Not yet](#not-yet) is still open.

## A first client script

`cargo fivers new --client` makes a client script crate:

```text
cargo fivers new whereami --client
```

A client script is a script crate with the `client` feature of `fivers`, which adds the natives of the game, and one more setting in `Cargo.toml`:

```toml
[package]
name = "whereami"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
fivers = { git = "https://github.com/Cs1pippo06/FiveRS", features = ["client"] }

[package.metadata.fivers]
side = "client"
```

The script is written as on the server:

```rust
use fivers::natives::client as natives;
use fivers::prelude::*;

#[fivers::main]
fn main() {
    commands::register_command("whereami", false, || {
        let at = natives::get_entity_coords(natives::player_ped_id(), true);
        println!("You are at {:.1} {:.1} {:.1}", at.x, at.y, at.z);
        let _ = events::trigger_server_event("whereami:position", &(at.x, at.y, at.z));
    })
    .expect("registering /whereami");
}
```

`fivers::natives::client` holds the 7,087 natives of the game client with the parameters and results of the Lua functions, as `fivers::natives::server` does on the server; `fivers::raw::client` gives them under their Lua names, `GetEntityCoords`.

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

- **Natives** of the game, through `fivers::natives::client`, or `NativeCall` with the hash: integers, floats, strings, vectors, out-parameters, natives with no result.
- **Events**: `#[fivers::net_event]` with events from the server and their arguments (a `Vector3` included), and `events::trigger_server_event` to the server.
- **Commands**, typed in the F8 console: the command handler is a function reference that the game calls.
- **Lua client scripts**: local events both ways, exports both ways, and Rust functions passed to Lua, which Rust keeps while Lua holds them.
- **NUI**: messages to the page, focus, and NUI callbacks with their reply. See [Lua, JS and NUI](../scripting/lua-js-nui.md#nui).
- **Async**: `spawn` and `wait`, on the ticks of the game.
- **Time**: `fivers::now()` is the game timer, `std::time::Instant` is real time.
- `fivers::is_server()` returns `false`, for code shared by both sides.

The rest of the SDK goes through the same imports, but was not checked on the client yet: `fivers::time`, and JS client scripts, which use the same events and exports as Lua.

The server natives of `fivers::natives::server` do not exist on the client: calling one does nothing and returns zero.

## Client and server in one project

`cargo fivers build` makes one resource per crate: a client crate and a server crate make two resources, which talk through net events. Both can live in one Cargo workspace and be built with `-p`.

One resource can also hold both modules, but `cargo fivers build` names every module `script.wasm`, so the second build would replace the first. Build each crate into its own folder, copy the two modules into the resource under different names, and give the resource a manifest of its own:

```lua
fx_version 'cerulean'
game 'gta5'

server_script 'server.wasm'

fivers_client_script 'client.wasm'
client_script 'fivers-client.js'
files { 'client.wasm' }
```

`fivers-client.js` comes from the folder of the client build. Building both into one resource directly is planned.

## How the bridge works

1. The resource lists `fivers-client.js` as its client script and the module in `files`; the metadata `fivers_client_script` names the module.
2. When the resource starts on a player's game, the bridge reads the module with `readbuffer`, compiles it with `WebAssembly.Module`, and instantiates it with the FiveRS imports and a small set of WASI functions: the clocks, the random source, and stdout and stderr, which go to the F8 console.
3. Each native of `fivers::natives::client` that the script calls is an import of its own, named by the native's hash and types. The bridge makes a JS function for each one when it loads the module, with the types fixed, which calls `Citizen.invokeNativeByHash` with no conversion left to decide. Out-parameters go to the game in small typed arrays that the function keeps, so the game's JS runtime builds no array of results for them, and a string result is written straight into the module's memory.
4. The `invoke` import, which `NativeCall` uses, turns the argument records of the SDK into a call of `Citizen.invokeNativeByHash`, with the same rules as the JS runtime for strings, binary data, out-parameters and results.
5. Ticks, events and function references come from the hooks of the JS runtime: `setTick`, `addRawEventListener`, which delivers the raw MessagePack of an event, and `Citizen.makeRefFunction`. A script tells the bridge when it next needs a tick: one whose tasks all wait is not entered on the frames in between, as a sleeping Lua thread, and one that waits for nothing has no tick handler at all, as a JS resource with no ticks, until an event or a call starts a timer or a task.

Some natives give their value without calling the game, with the same result:

- `get_hash_key` hashes the name in Rust, as the Lua runtime does.
- `get_current_resource_name` asks once, as the resource of a script never changes.
- `get_game_timer`, `get_frame_count`, `get_frame_time` and `get_network_time` ask once per call into the script, as they stand still within a frame of the game.
- The math natives `vdist`, `vdist2`, `vmag`, `vmag2`, `get_distance_between_coords`, `absf`, `absi`, `sqrt`, `to_float`, `floor`, `ceil`, `round`, `shift_left` and `shift_right` are computed in Rust. Each gives the same bits as the game's, edges included, such as `floor` of a number too big for an int; `/bench_client_check` of the client benchmarks compares them in the game on thousands of inputs. `pow`, `sin`, `cos` and the like differ from the game's in the last bit, so they stay calls of the game.

The [ABI reference](../reference/abi.md) describes the interface, with the [typed natives](../reference/abi.md#typed-natives-client) of the client; the bridge implements version 1.1 without the TCP imports, which return an error on the client.

## Differences from the server

- **No deadline.** On the server every call into a script has a time limit (`wasm_callTimeoutMs`). The JS runtime of the client has none: a Rust loop that never ends freezes the game, as a JS one does.
- **No sandbox of its own.** The module runs inside the JS runtime of the game, with what a JS client script can do, no more and no less.
- **The module is public.** Like Lua and JS client scripts, the `.wasm` file is sent to every player. Compiled code is much harder to read than a script, but it is not protected: see [Who can read your code](../scripting/your-code.md).
- **Random numbers** come from `crypto.getRandomValues` when the runtime has it, and from `Math.random` otherwise, which is not a secure source: do not make keys or tokens on the client.
- **No TCP.** `fivers::net` is for the server.

## Performance

Time per call in the game, through the bridge, against the same code in Lua and JS: the median of three runs in FiveM on Windows, all in one session.

![FiveRS on the game client: time per call of Lua, JS and Rust](../../benchmarks/results/0.11.0-client-windows-light.svg#gh-light-mode-only)
![FiveRS on the game client: time per call of Lua, JS and Rust](../../benchmarks/results/0.11.0-client-windows-dark.svg#gh-dark-mode-only)

| Operation | Lua | JS | Rust | Rust compared with Lua |
|---|---:|---:|---:|---|
| Interaction loop, 50 points | 4.50 µs | 3.26 µs | **3.20 µs** | 1.4× faster |
| Sort 1000 numbers | 220 µs | 165 µs | **10.1 µs** | 21.7× faster |
| Build a string of 100 numbers | 26.2 µs | **1.06 µs** | 2.24 µs | 11.7× faster |
| `GetGameTimer` * | 202 ns | 238 ns | **1 ns** | 202× faster |
| `GetHashKey('adder')` * | 161 ns | 443 ns | **7 ns** | 23× faster |
| `DisableControlAction`, no result | 248 ns | 248 ns | 244 ns | level |
| `GetEntityCoords`, a vector | **304 ns** | 806 ns | 810 ns | 2.7× slower |
| `GetGroundZFor_3dCoord`, an out-parameter | 8.40 µs | 8.63 µs | 8.33 µs | level |
| `GetCurrentResourceName`, a string back * | 562 ns | 656 ns | **28 ns** | 20× faster |
| `GetDistanceBetweenCoords` * | 232 ns | 291 ns | **1 ns** | 232× faster |

\* The generated natives give these values without calling the game, with the same result: see [How the bridge works](#how-the-bridge-works).

The interaction loop is what a client script does on every frame: it reads the player's position, checks 50 points around it and asks for a key on the near ones. Rust runs it 1.4 times faster than Lua, and script logic 12 to 22 times faster.

### Why some calls are slower than Lua

**A native that returns a vector, such as `GetEntityCoords`, costs 2.7 times more than in Lua, and a script cannot fix it.** The game has no way to run WebAssembly on the client, so the module runs inside the game's JS runtime and every native goes through it. That runtime turns a vector result into a new JS array of three numbers on every call, which its garbage collector frees later; the Lua runtime puts the three numbers on its stack, with nothing to allocate. The cost is in the game's JS runtime, not in the bridge: a JS script pays the same, 806 ns against 810 ns. The runtime builds the array for every native that returns a vector, and has no other form to ask for. The ways around it do not work:

- **A native that writes the position into out-parameters**, which the bridge reads without an array: `GetEntityMatrix` does, and costs 627 ns instead of 778 ns, but it gave another position than `GetEntityCoords` for one entity in 42 in the test, so it is not the same value.
- **Calling the native from a Lua script**: each call between resources costs more than the vector saves.
- **Code of its own in the game process**, outside the script runtimes: a resource cannot ship it, and the game's rules do not allow it.
- **A JS runtime that returns vectors without an array**: that is a change to FiveM itself.

A script that reads a few positions per frame spends about half a microsecond more per position than in Lua, and wins it back on its logic, as the interaction loop shows.

**Building a string is 11.7 times faster than Lua, but 2.1 times slower than JS.** The bridge has no part in it, as it calls no native. V8, the JS engine, joins short strings without copying them and has its own fast code for small numbers; Rust formats each number with `write!` into a buffer that grows, in WebAssembly, which V8 compiles with fewer shortcuts than its own string code.

**Natives that do work in the game cost the same in all three**, such as `DisableControlAction` and the ground height: the time goes into the game and into the runtime's call, which every language pays, and the bridge adds a few nanoseconds.

The benchmark resources are [`benchmarks/client-rust`](https://github.com/Cs1pippo06/FiveRS/tree/main/benchmarks/client-rust), [`bench-client-lua`](https://github.com/Cs1pippo06/FiveRS/tree/main/benchmarks/resources/bench-client-lua) and [`bench-client-js`](https://github.com/Cs1pippo06/FiveRS/tree/main/benchmarks/resources/bench-client-js): build the first with `cargo fivers build`, `ensure` all three, and type `/bench_client_lua`, `/bench_client_js` and `/bench_client_rust` in the F8 console.

## Not yet

- One resource with client and server modules built by `cargo fivers build`.
