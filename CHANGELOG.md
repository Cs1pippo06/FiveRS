# Changelog

## 0.12.2

Idle scripts are not ticked, on the server and in the game.

- **Idle server scripts are not ticked.** The runtime entered every Rust server script on every server tick, even one that waited for nothing, so an idle resource never read zero in `resmon`: about 18 µs per tick, measured with the DevTools profiler. The runtime now asks the script, after each call into it, when it next needs a tick, and skips the ticks before then, as Lua leaves a sleeping thread alone. Timers, `wait`, `next_tick`, connections and events wake as before. Modules built with the SDK 0.11.0 or later have what this needs and gain it without a rebuild; older modules tick on every tick as before. The test suite records an idle resource with the profiler for a second: it holds the resource's event and not one tick.
- **Idle client scripts leave no tick handler.** The client bridge already skipped the ticks a script did not need, but it kept a handler in the JS scheduler, called on every frame. It now removes the handler while the script waits for nothing, and puts it back when an event or a call starts a timer or a task. Client resources gain it when they are built again with this `cargo fivers`, which writes the bridge. A Node test runs the schedule of the bridge against a copy of the JS scheduler of the game; it has not been measured in the game yet.

## 0.12.1

Faster on Linux. The Windows runtime is the same as in 0.11.1.

- **Short copies on Linux.** The C library of the Linux server, musl, copies short blocks of memory with instructions that have a high fixed cost, and Wasmtime copies through it each time a WebAssembly module copies memory, as a Rust string does each time it grows. The runtime now copies these blocks itself. Building a string of 100 numbers takes 26% less time, 2.51 ms per 1,000 against 3.40 ms, and Rust is now the fastest of Lua, JS and Rust in every benchmark on Linux too, where 0.12.0 was 1.2 times slower than JS on that one ([results](benchmarks/README.md#on-linux)). Events, exports and serialization gain a little as well.
- The host test checks the new copy against a byte loop for every length up to 300 and every overlap.

## 0.12.0

Linux servers. The server runtime is the same as in 0.10.0 to 0.11.1, now built for Linux too.

- **Linux.** `fivers-0.12.0-linux.tar.gz` holds the runtime for the official Linux server build 38435, `libcitizen-scripting-wasm.so` with its description `libcitizen-scripting-wasm.json`, and `install.sh`, which checks the FXServer build and the files, copies them next to `FXServer` and adds the runtime to `components.json` ([installation](docs/server/installation.md#linux)). The runtime is built from the same sources as on Windows, for the C library that the official build carries, with Wasmtime linked in: it needs nothing from the system. The same `.wasm` modules run on both platforms. The test suites of the runtime pass on Linux, against the official build with the files of the release installed by `install.sh`: Lua, JS and Rust calling each other, the fuzz suite, the examples and the benchmarks.
- **Benchmarks on Linux.** Rust is faster than Lua in every test, 1.4 to 34 times, and faster than JS in all but building a string, where JS is 1.2 times faster ([results](benchmarks/README.md#on-linux)).
- **Windows.** `fivers-0.12.0-windows.zip` has the same DLL as 0.11.1.
- **FiveRS ESX 0.1.0, beta.** [es_extended](esx/README.md), the core of ESX Legacy 1.16.4, with its server and its client written in Rust, in the new `esx/` folder under the GPL 3.0, and as `fivers-esx-0.1.0.zip` attached to the 0.11.1 release. Every server module of es_extended is in Rust, but most of them have not been tried in the game yet: it is published as a beta because its benchmark against Lua ESX was good ([results](esx/README.md#benchmark)).
- **SDK.** `Callback::hold` keeps a callback alive while the script gives it out again and again, such as the methods of an object that other resources receive many times; `CallbackHold` is exported from the crate root. `FuncRef::call_async_all` gives every value that an async function returns, where `call_async` gives the first.

## 0.11.1

A fix of the client bridge. The server runtime is the same as in 0.10.0 and 0.11.0.

- **Client bridge**: a Rust function passed to a Lua or JS client script, such as an export that Lua calls, failed with `Invalid ref call attempt`: the bridge did not tell the module that the JS runtime still held it, and reused refs that the runtime had deleted. The module now keeps the function while the JS runtime holds it, and lets it go when V8 collects it. Checked in FiveM with exports both ways and 1000 callbacks given to Lua and collected.
- Documentation: [Lua, JS and NUI](docs/scripting/lua-js-nui.md), a configuration in Lua read by a Rust script, and NUI from a client script, checked in FiveM.

## 0.11.0

Every client native, generated and typed, and client scripts that beat Lua on an interaction loop.

- **Client natives.** `fivers::natives::client`, behind the new `client` feature of the crate, has the 7087 natives of the game client, generated from the official definitions as the server ones: snake_case names, `Result`, tuples for out-parameters, typed handles and a link to the documentation of each native ([natives](docs/scripting/natives.md)). Each one is a typed import of the client bridge, with its types fixed when the module loads, so a call converts nothing; out-parameters go to the game in small typed arrays, and a string result is written straight into the module's memory.
- **Natives without the game.** `get_hash_key` hashes the name in Rust as the Lua runtime does, `get_current_resource_name` asks once, `get_game_timer`, `get_frame_count`, `get_frame_time` and `get_network_time` ask once per call into the script, as they stand still within a frame, and the math natives (`vdist`, `get_distance_between_coords`, `floor`, `round` and others) are computed in Rust. Each gives the same bits as the game's: `/bench_client_check` compares them in FiveM on thousands of inputs, edges included.
- **Idle scripts cost nothing.** A client script tells the bridge when it next needs a tick, so one whose tasks all wait skips the frames in between, as a sleeping Lua thread does.
- **`cargo fivers new --client`** makes a client crate, with the feature and the metadata it needs.
- **Client benchmarks against Lua.** The client benchmarks now run in Lua too, with an interaction loop that reads the player's position and checks 50 points around it. Rust runs it 1.4 times faster than Lua, sorts 21.7 times faster and builds strings 11.7 times faster; a native that returns a vector, such as `GetEntityCoords`, stays 2.7 times slower, because the game's JS runtime makes an array for each one, and [the bridge page](docs/client/bridge.md#why-some-calls-are-slower-than-lua) explains why a script cannot avoid it.
- **Compatibility.** The server runtime is the same as in 0.10.0, with the same DLL: a server on 0.10 runs the server scripts of 0.11. Client scripts that use the generated natives need the bridge of 0.11: build them with `cargo fivers` 0.11 ([compatibility](docs/reference/compatibility.md#client-scripts)).
- **FiveRS oxmysql 0.1.1.** The same module as 0.1.0, released as `fivers-oxmysql-0.1.1.zip`, with its author, Cs1pippo06, in the manifest. The resource is still named `oxmysql`, so it replaces the original folder with nothing else to change.
- **Benchmarks.** The server results of 0.11 are within a few percent of those of 0.10, as the server runtime has not changed: Rust is still the fastest of Lua, JS and Rust in every test. The client results are in `benchmarks/results/0.11.0-client-windows.json`, the server ones in `0.11.0-windows.json`.

## 0.10.0

TCP connections for scripts, a MySQL driver that replaces oxmysql, and client scripts as a preview.

- **TCP connections (ABI 1.1).** `fivers::net::TcpStream` connects to a database, a cache or another service, without ever blocking the server: the connections run on the event loop of the main thread, and the resource ticks as soon as data arrives, so a reply is handled in the same iteration of the server loop. A script may only connect to the `host:port` entries of the new convar `wasm_allowConnect`, empty by default; each resource may hold 64 connections, with 16 MiB buffered each way ([TCP and local time](docs/scripting/network-and-time.md), [security](docs/server/security.md)).
- **Local time.** `fivers::time` gives the offset of the server's local time from UTC, summer time included, and converts local dates to Unix time, as Lua's `os.time` and JS's `Date` do.
- **FiveRS oxmysql 0.1.0.** [A drop-in replacement of oxmysql](oxmysql/README.md) written in Rust, in the new `oxmysql/` folder under the LGPL 3.0, and as `fivers-oxmysql-0.1.0.zip` in the release: the same exports, the same `MySQL` Lua library and the same results, checked byte for byte against oxmysql 2.14.4 in 88 cases. Under heavy load it runs 2 to 5 times more queries per second, answers a query in 0.15 ms instead of 1.5 ms, and the server uses 2.6 times less CPU and 2.7 times less memory ([performance](docs/performance.md#oxmysql)).
- **Client scripts, preview.** A crate with `package.metadata.fivers.side = "client"` is built by `cargo fivers build` into a client resource, with the client bridge `fivers-client.js` that runs the module in the game's JS runtime. Game natives (called by hash for now), commands, waits and net events work, and `events::trigger_server_event` sends events to the server. Sorting runs 16 times faster than in JS; a native call costs 0.1 to 0.4 µs more ([client scripts](docs/client/bridge.md)). New example: `whereami`.
- **Compatibility.** Scripts built for 0.9 run unchanged. The SDK reports ABI 1.0 and imports the functions of 1.1 only when a script uses them, so scripts built with 0.10 that do not use TCP or local time also run on a 0.9 runtime.
- **Benchmarks.** The Lua, JS and Rust results of 0.10 are within a few percent of those of 0.9.2: Rust is still the fastest in every test, script logic up to 33 times faster than Lua. New: the oxmysql benchmark, and the client benchmarks in `benchmarks/client-rust` and `benchmarks/resources/bench-client-js`, with `client-chart.py`.

## 0.9.2

Rust is now the fastest of Lua, JS and Rust in every benchmark.

- **Scripts are built for speed.** `cargo fivers new` sets `opt-level = 3` instead of `"s"` and writes a `.cargo/config.toml` whose LLVM flags unroll more small loops and inline more small functions: the runtime checks the call deadline on every loop iteration and function entry, so fewer of both make CPU-bound code up to twice as fast. Crates made earlier get the same speed with `opt-level = 3` and that file ([build settings](docs/reference/cargo-fivers.md#build-settings)).
- **Restarts no longer hash the module.** A resource that starts again with the same file reuses its compiled module after comparing the bytes, instead of computing the SHA-256 of the file: about 1 ms less per 300 KB.
- **Benchmarks.** The nearest point goes from 1.35 to 0.72 ms per 1,000 (JS 0.86), building a string from 4.46 to 2.67 ms (JS 2.71), msgpack from 1.10 to 0.53 ms, a restart from 3.2 to 2.8 ms.

## 0.9.1

Faster native calls, and the documentation site.

- **Native calls are about three times faster.** The runtime keeps the handler of each native, as Lua does, reads the module's memory once per call and copies string arguments on the stack; the SDK no longer clears the argument and result slots a call does not use. A native call from Rust now costs about as much as from Lua, or less: `GetGameTimer` 97 ns instead of 286, `GetHashKey` 94 ns instead of 286. Scripts built for 0.9.0 run unchanged and get the runtime part of the gain; building them again with 0.9.1 adds the SDK part.
- **Documentation site.** The pages in `docs/` and the Docusaurus site in `website/`: installation, configuration, troubleshooting and security for servers; a guide to scripting; From Lua to Rust; a reference of every server native by category, generated by `native-gen --reference`; search, versions and release notes. Every Rust example of the pages is compiled in CI.
- **Benchmarks.** `benchmarks/` times the same operations in Lua, JS and Rust on a server and prints the table; `chart.py` draws the chart from the runs. The results open the README.

## 0.9.0 — preview

The first release: the server runtime on Windows, for FXServer build 38435.

- **Runtime.** Rust scripts compiled to WebAssembly run inside FXServer, next to Lua, JS and C#, in a Wasmtime sandbox with limits on time, memory and tables.
- **SDK.** The `fivers` crate covers what a Lua server script uses:
  - all server natives, generated from the official declarations, with typed entity, player and state bag handles;
  - events and net events, exports, commands, and function references in both directions;
  - async tasks, waits and timeouts;
  - state bags, convars, KVP and resource files;
  - msgpack values compatible with Lua, JS and C#, through `serde`.
- **Tools.** `cargo fivers new` creates a script and `cargo fivers build` builds it into a resource.
- **Installer.** `install.cmd` checks the FXServer build and the DLL, and adds the runtime to `components.json`; `-Uninstall` removes it.
- **Examples.** Five resources, each used from Lua.

Not yet: Linux servers (before 1.0) and the client (after 1.0).
