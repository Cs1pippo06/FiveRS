---
title: Performance
---

# Performance

Four sets of measurements, each on the same machine, with the runtimes taking turns:

- [The server runtime](#the-server-runtime): the same operations written in Lua, JS and Rust.
- [oxmysql](#oxmysql): the original oxmysql against FiveRS oxmysql, its replacement in Rust, under heavy load on a real database.
- [ESX](#esx): es_extended of ESX Legacy against FiveRS ESX, its rewrite in Rust, a beta.
- [The game client](#the-game-client): client scripts in JS and in Rust, in FiveM.

## The server runtime

![FiveRS performance: Lua, JS and Rust on the same server](../benchmarks/results/0.11.0-windows-light.svg#gh-light-mode-only)
![FiveRS performance: Lua, JS and Rust on the same server](../benchmarks/results/0.11.0-windows-dark.svg#gh-dark-mode-only)

FiveRS 0.11.0 on the official FXServer build 38435, Windows: the median of three runs, each on a freshly started server. Milliseconds per 1,000 operations, the unit of `resmon`, and per restart for restarts; lower is better.

| Operation | Lua | JS | Rust | Rust compared with Lua | Rust compared with JS |
|---|---:|---:|---:|---|---|
| Native call (GetGameTimer) | 0.11 ms | 0.18 ms | **0.09 ms** | 1.1× faster | 2.0× faster |
| Native call (GetHashKey) | 0.17 ms | 0.34 ms | **0.10 ms** | 1.7× faster | 3.4× faster |
| Event, no arguments | 7.35 ms | 6.05 ms | **2.50 ms** | 2.9× faster | 2.4× faster |
| Event with a table | 9.88 ms | 10.4 ms | **4.75 ms** | 2.1× faster | 2.2× faster |
| Export call with a table | 12.3 ms | 13.1 ms | **5.11 ms** | 2.4× faster | 2.6× faster |
| msgpack encode + decode | 2.29 ms | 3.34 ms | **0.59 ms** | 3.9× faster | 5.7× faster |
| JSON encode + decode | 2.34 ms | 1.41 ms | **0.94 ms** | 2.5× faster | 1.5× faster |
| Sort 1000 numbers | 194 ms | 153 ms | **12.3 ms** | 15.8× faster | 12.5× faster |
| Nearest of 500 points | 23.8 ms | 0.88 ms | **0.73 ms** | 32.5× faster | 1.2× faster |
| Build a string of 100 numbers | 16.1 ms | 2.75 ms | **2.67 ms** | 6.0× faster | level |
| Restart a resource (per restart) | 4.10 ms | 57.9 ms | **2.90 ms** | 1.4× faster | 19.9× faster |

### What the numbers mean

- **Script logic is where Rust gains most.** Sorting, searching and building data run 6 to 32 times faster than in Lua. JS, with its JIT compiler, comes closest: Rust is level with it on building a string, 1.2 times faster on the nearest point and 12 times faster on sorting.
- **Events, exports and serialization are 2 to 4 times faster.** Rust encodes its arguments with typed `serde` code, without walking a dynamic table.
- **Native calls are faster than in Lua.** Each call crosses the sandbox and its arguments are checked, yet it costs 0.09 to 0.10 ms per 1,000 calls, against 0.11 and 0.17 ms in Lua.
- **Restarts are 1.4 times faster than Lua.** The compiled module is kept in memory, and a resource that starts again with the same file reuses it. JS starts a new engine each time.
- **The build settings count.** Scripts are built with `opt-level = 3` and the LLVM flags of the `.cargo/config.toml` that `cargo fivers new` writes ([cargo fivers](reference/cargo-fivers.md#build-settings)). With `opt-level = "s"`, the setting of scripts made before 0.9.2, CPU-bound code runs up to twice as slow.

The results of 0.11 are within a few percent of those of 0.10, for the three runtimes alike: the server runtime has not changed, and the run-to-run spread of a machine is of that order.

### On Linux

![FiveRS performance on Linux: Lua, JS and Rust on the same server](../benchmarks/results/0.12.1-linux-light.svg#gh-light-mode-only)
![FiveRS performance on Linux: Lua, JS and Rust on the same server](../benchmarks/results/0.12.1-linux-dark.svg#gh-dark-mode-only)

FiveRS 0.12.1 on the official Linux build 38435 of FXServer, in WSL2 on the same machine as the Windows results, with the server data on the Linux file system: the median of three runs, each on a freshly started server ([results](https://github.com/Cs1pippo06/FiveRS/blob/main/benchmarks/results/0.12.1-linux.json)).

| Operation | Lua | JS | Rust | Rust compared with Lua | Rust compared with JS |
|---|---:|---:|---:|---|---|
| Native call (GetGameTimer) | 0.10 ms | 0.27 ms | **0.07 ms** | 1.4× faster | 3.5× faster |
| Native call (GetHashKey) | 0.15 ms | 0.41 ms | **0.08 ms** | 1.9× faster | 5.2× faster |
| Event, no arguments | 8.14 ms | 8.49 ms | **2.05 ms** | 4.0× faster | 4.1× faster |
| Event with a table | 13.1 ms | 13.2 ms | **4.06 ms** | 3.2× faster | 3.3× faster |
| Export call with a table | 16.1 ms | 16.8 ms | **4.52 ms** | 3.6× faster | 3.7× faster |
| msgpack encode + decode | 3.69 ms | 5.47 ms | **0.55 ms** | 6.8× faster | 10.0× faster |
| JSON encode + decode | 4.20 ms | 1.56 ms | **0.88 ms** | 4.8× faster | 1.8× faster |
| Sort 1000 numbers | 151 ms | 153 ms | **11.3 ms** | 13.4× faster | 13.6× faster |
| Nearest of 500 points | 22.8 ms | 0.84 ms | **0.68 ms** | 33.8× faster | 1.2× faster |
| Build a string of 100 numbers | 21.1 ms | 2.62 ms | **2.51 ms** | 8.4× faster | 1.05× faster |
| Restart a resource (per restart) | 5.05 ms | 73.8 ms | **3.00 ms** | 1.7× faster | 24.6× faster |

Rust is the fastest of the three in every test, as on Windows. Events, exports and serialization gain more over Lua than on Windows, 3.2 to 6.8 times, as Lua and JS run them slower there and Rust as fast or faster.

In 0.12.0, JS built the string 1.2 times faster than Rust on Linux: the C library of the Linux server, musl, copies short blocks slowly, and Wasmtime copies through it each time a Rust string grows. Since 0.12.1 the runtime copies short blocks itself; the string takes 26% less time.

### How it is measured

| Operation | What each runtime does |
|---|---|
| Native call (GetGameTimer) | `GetGameTimer()`: a native with no arguments. |
| Native call (GetHashKey) | `GetHashKey('adder')`: a native with a string. |
| Event, no arguments | `TriggerEvent` of an event that the same resource handles. |
| Event with a table | The same, with a small table: a string, a list, a nested table, a float and an integer. |
| Export call with a table | A call of the resource's own `echo` export, which returns the table. |
| msgpack encode + decode | The table packed and unpacked. |
| JSON encode + decode | The table as JSON and back: `json` in Lua, `JSON` in JS, `serde_json` in Rust. |
| Sort 1000 numbers | A copy of 1000 integers, sorted. |
| Nearest of 500 points | The point nearest to a position, of 500, by squared distance. |
| Build a string of 100 numbers | `0,1,2,...,99` built from the numbers. |
| Restart a resource | `StopResource` and `StartResource` of a small resource of the same language, with an event handler and an export. |

Each operation runs in batches that grow until they take at least 250 ms together. The data is the same in every runtime, made by the same generator from the same seed. The runtimes take turns, Lua, then JS, then Rust, so they never run at the same time.

## oxmysql

[FiveRS oxmysql](https://github.com/Cs1pippo06/FiveRS/tree/main/oxmysql) replaces [oxmysql](https://github.com/overextended/oxmysql), the database resource that ESX, QBCore and ox_core use, with the same exports, the same `MySQL` Lua library and the same results, checked byte for byte in 88 cases. It is written in Rust on the [TCP connections](scripting/network-and-time.md) of FiveRS. Both were driven by the same Lua resource under heavy load, through `MySQL.*`:

![oxmysql in Rust: FiveRS oxmysql against the original](../oxmysql/bench/results/0.1.0-windows-light.svg#gh-light-mode-only)
![oxmysql in Rust: FiveRS oxmysql against the original](../oxmysql/bench/results/0.1.0-windows-dark.svg#gh-dark-mode-only)

oxmysql 2.14.4 and FiveRS oxmysql 0.1.0 on FXServer 38435, Windows, with MariaDB 12.2 on the same machine: the median of three runs of each, taking turns, each on a freshly started server. Operations per second, higher is better:

| Workload | oxmysql (JS) | FiveRS oxmysql | |
|---|---:|---:|---:|
| 20,000 selects by id, at once | 5,444 | **18,151** | 3.3× |
| 10,000 selects by an indexed string | 5,320 | **16,877** | 3.2× |
| 20,000 prepared selects by id | 5,013 | **17,575** | 3.5× |
| 20,000 scalars | 6,567 | **20,804** | 3.2× |
| 10,000 selects with named placeholders | 6,523 | **19,721** | 3.0× |
| 10,000 inserts | 4,001 | **9,383** | 2.3× |
| 5,000 updates | 3,798 | **9,543** | 2.5× |
| 1,000 transactions of 5 queries | 985 | **4,763** | 4.8× |
| A batch of 5,000 prepared inserts | 626 | **1,880** | 3.0× |
| 3,000 selects, one awaited at a time | 590 | **6,161** | 10.4× |
| 128 players loading, saving and logging | 4,219 | **7,876** | 1.9× |
| Rows read, 5,000-row results | 137,047 | **274,848** | 2.0× |
| Rows read, 5,000-row prepared results | 43,413 | **220,885** | 5.1× |
| Rows read, 10 full 10,000-row tables at once | 152,313 | **268,920** | 1.8× |

One query at a time, from the call to the result, and the server for a whole run:

| | oxmysql (JS) | FiveRS oxmysql |
|---|---:|---:|
| Median latency | 1.54 ms | **0.15 ms** |
| 90th percentile | 2.58 ms | **0.19 ms** |
| 99th percentile | 3.29 ms | **0.32 ms** |
| Slowest of 3,000 | 11.6 ms | **0.47 ms** |
| CPU time of the server process | 28.8 s | **11.0 s** |
| Peak memory of the server process | 698 MB | **255 MB** |
| Server hitch warnings per run | 11 | **4** |
| Longest hitch | 660 ms | **238 ms** |
| Longest tick, 10 full tables at once | 656 ms | **166 ms** |

### Where the difference comes from

- **Less work per query.** oxmysql goes through the `mysql2` driver in the JS runtime: it builds a JS object for every row, and the result is then encoded again as MessagePack for Lua. FiveRS oxmysql decodes the rows of the MySQL protocol straight into the MessagePack that Lua receives, with nothing in between.
- **Replies are handled at once.** The connections run on the event loop of the server's main thread, and the runtime ticks the resource as soon as a reply arrives, so a script that awaits a query gets its result in the same iteration of the server loop.
- **Less memory to manage.** The rows of oxmysql live as JS objects until the garbage collector frees them; the Rust module allocates little and frees it as soon as the result is delivered.
- **What is left is Lua.** The remaining hitches come from the Lua resource of the benchmark: it starts up to 20,000 queries in one tick and decodes every large result it receives.

The resources and the steps to run this benchmark on your server are in [`bench/`](https://github.com/Cs1pippo06/FiveRS/tree/main/oxmysql/bench) of the oxmysql folder.

## ESX

[FiveRS ESX](https://github.com/Cs1pippo06/FiveRS/tree/main/esx) is es_extended of ESX Legacy 1.16.4 with its server and its client written in Rust. It is a **beta, not fully tested**: every server module is ported, but most have not been tried in the game yet. The same Lua resource drove both versions through the shared object and the exports, with 100 test players, twice each, on FXServer 38435 and Windows with MariaDB on the same machine; the better run of each. Time per call, lower is better:

| Operation | Lua ESX, oxmysql | FiveRS ESX, FiveRS oxmysql | |
|---|---:|---:|---|
| `xPlayer.getMoney()` | 14.9 µs | **4.6 µs** | 3.2× faster |
| `addMoney` + `removeMoney` | 42.7 µs | **16.3 µs** | 2.6× faster |
| `addInventoryItem` + `removeInventoryItem` | 45.9 µs | **18.1 µs** | 2.5× faster |
| `setMeta` + `getMeta` | 27.8 µs | **11.7 µs** | 2.4× faster |
| `ESX.GetPlayerFromId(id)` | 391 µs | **271 µs** | 1.4× faster |
| `xPlayer.setJob('police', grade)` | 48.9 µs | **37.9 µs** | 1.3× faster |
| 100 players join | 267 ms | **152 ms** | 1.8× faster |
| 100 players leave | 137 ms | **96 ms** | 1.4× faster |
| Save all 100 players | 320 ms | **305 ms** | level |

The full table, the run with the original oxmysql and how to measure it are in the [ESX README](https://github.com/Cs1pippo06/FiveRS/tree/main/esx#benchmark).

## The game client

Client scripts run in the game's JS runtime through the [client bridge](client/bridge.md), a preview. Time per call in FiveM on Windows, the median of three runs in one session:

![FiveRS on the game client: time per call of Lua, JS and Rust](../benchmarks/results/0.11.0-client-windows-light.svg#gh-light-mode-only)
![FiveRS on the game client: time per call of Lua, JS and Rust](../benchmarks/results/0.11.0-client-windows-dark.svg#gh-dark-mode-only)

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

\* The generated natives give these values without calling the game, with the same result.

On the client, Rust runs an interaction loop 1.4 times faster than Lua, script logic 12 to 22 times faster, and natives that do work in the game at the same speed. Natives that a script can answer itself, such as the game timer within a frame or a distance, cost nothing.

### Why a vector is slower than in Lua

`GetEntityCoords` costs 2.7 times more than in Lua. The game cannot run WebAssembly on the client, so the module runs inside the game's JS runtime, and that runtime makes a new JS array for every native that returns a vector, where the Lua runtime puts three numbers on its stack. A JS script pays the same; the bridge cannot ask for the result in another form, and the ways around it either give a different value or need a change to FiveM itself. [Client scripts](client/bridge.md#why-some-calls-are-slower-than-lua) has the details, and why building a string is faster in JS.

## Measure it yourself

Absolute times depend on the machine: compare the runtimes with each other, on the same server.

- **Server runtime**: the resources are in [`benchmarks/`](https://github.com/Cs1pippo06/FiveRS/tree/main/benchmarks). Build the two Rust resources with `cargo fivers build`, copy the Lua and JS ones, `ensure` them, and start the server: the table appears on the console after about half a minute, and `fivers_bench` runs it again.
- **oxmysql**: see [`bench/`](https://github.com/Cs1pippo06/FiveRS/tree/main/oxmysql/bench) in the oxmysql folder.
- **ESX**: see [the benchmark](https://github.com/Cs1pippo06/FiveRS/tree/main/esx#benchmark) in the ESX folder.
- **Client**: build [`benchmarks/client-rust`](https://github.com/Cs1pippo06/FiveRS/tree/main/benchmarks/client-rust), `ensure` it with [`bench-client-lua`](https://github.com/Cs1pippo06/FiveRS/tree/main/benchmarks/resources/bench-client-lua) and [`bench-client-js`](https://github.com/Cs1pippo06/FiveRS/tree/main/benchmarks/resources/bench-client-js), and type `/bench_client_lua`, `/bench_client_js` and `/bench_client_rust` in the F8 console.

The [benchmarks README](https://github.com/Cs1pippo06/FiveRS/tree/main/benchmarks) has the steps and the scripts that draw these charts from your own runs.
