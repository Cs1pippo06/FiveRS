# Benchmarks

The same operations, written in Lua, JS and Rust, timed on the same server, and the same operations in JS and Rust on the game client. Every number here can be measured again with these resources. The benchmark of oxmysql against FiveRS oxmysql is in [`oxmysql/bench`](../oxmysql/bench); its results are in [Performance](../docs/performance.md#oxmysql).

![Speed compared with Lua](results/0.10.0-windows-light.svg#gh-light-mode-only)
![Speed compared with Lua](results/0.10.0-windows-dark.svg#gh-dark-mode-only)

## What is measured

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

Each operation runs in batches that grow until they take at least 250 ms together. The results are milliseconds per 1,000 operations, the unit of `resmon`, and per restart for restarts: lower is better. The data is the same in every runtime, made by the same generator from the same seed. The runtimes take turns, Lua, then JS, then Rust, so they never run at the same time.

## Results

FiveRS 0.10.0 on the official FXServer build 38435, Windows. The median of three runs, each on a freshly started server ([results/0.10.0-windows.json](results/0.10.0-windows.json)). The results of earlier versions are in [results/](results/).

| Operation | Lua | JS | Rust | Rust compared with Lua |
|---|---:|---:|---:|---|
| Native call (GetGameTimer) | 0.12 ms | 0.18 ms | **0.09 ms** | 1.3× faster |
| Native call (GetHashKey) | 0.17 ms | 0.33 ms | **0.10 ms** | 1.7× faster |
| Event, no arguments | 7.55 ms | 6.25 ms | **2.48 ms** | 3.0× faster |
| Event with a table | 10.3 ms | 9.77 ms | **4.62 ms** | 2.2× faster |
| Export call with a table | 12.4 ms | 12.1 ms | **4.98 ms** | 2.5× faster |
| msgpack encode + decode | 2.38 ms | 3.39 ms | **0.53 ms** | 4.5× faster |
| JSON encode + decode | 2.38 ms | 1.42 ms | **0.92 ms** | 2.6× faster |
| Sort 1000 numbers | 196 ms | 153 ms | **12.4 ms** | 15.9× faster |
| Nearest of 500 points | 24.1 ms | 0.89 ms | **0.72 ms** | 33.4× faster |
| Build a string of 100 numbers | 16.2 ms | 2.79 ms | **2.61 ms** | 6.2× faster |
| Restart a resource (per restart) | 4.40 ms | 57.9 ms | **2.80 ms** | 1.6× faster |

## Reading the results

- **Script logic is where Rust gains most.** Sorting, searching and building data run 6 to 33 times faster than in Lua. JS, with its JIT compiler, comes closest: Rust is level with it on building a string, 1.2 times faster on the nearest point and 12 times faster on sorting.
- **Events, exports and serialization are 2 to 4.5 times faster.** Rust encodes its arguments with typed `serde` code, without walking a dynamic table.
- **Native calls are faster than in Lua.** Each call crosses the sandbox and its arguments are checked, yet it costs 0.09 to 0.10 ms per 1,000 calls, against 0.12 ms (`GetGameTimer`) and 0.17 ms (`GetHashKey`) in Lua. Before 0.9.1 they cost about three times more.
- **Restarts are 1.6 times faster than Lua.** The compiled module is kept in memory, and a resource that starts again with the same file reuses it: neither compiling nor hashing the file. JS starts a new engine each time.
- **The build settings count.** Scripts are built with `opt-level = 3` and the LLVM flags of the `.cargo/config.toml` that `cargo fivers new` writes ([cargo fivers](../docs/reference/cargo-fivers.md#build-settings)). With `opt-level = "s"`, the setting of scripts made before 0.9.2, CPU-bound code runs up to twice as slow.

Absolute times depend on the machine: compare the runtimes with each other, on the same server.

## Running them

You need a server with FiveRS installed ([installation](https://cs1pippo06.github.io/FiveRS/docs/server/installation)) and Rust with `cargo fivers`.

1. Build the two Rust resources, from a checkout of this repository:

   ```sh
   cargo fivers build -p bench-rust --out <server-data>/resources
   cargo fivers build -p bench-start-rust --out <server-data>/resources
   ```

2. Copy the four folders of [`resources/`](resources) into `<server-data>/resources`.
3. Add them to `server.cfg`, with no other resources if you can, so nothing else runs during the measurements:

   ```cfg
   ensure bench-start-lua
   ensure bench-start-js
   ensure bench-start-rust
   ensure bench-js
   ensure bench-rust
   ensure bench-lua
   ```

4. Start the server. A few seconds after it starts, the benchmarks run for about half a minute and print the table on the console. `fivers_bench` in the server console runs them again.

To make a chart from your own runs, save the console output of each run to a file and run:

```sh
python benchmarks/chart.py benchmarks/results/mine.json run1.log run2.log run3.log
```

It writes the median of the runs to `mine.json` and draws `mine-light.svg` and `mine-dark.svg`.

## On the game client

The same operations in a JS client script and in a Rust one, run through the [client bridge](../docs/client/bridge.md) in FiveM. FiveRS 0.10.0 on Windows, the median of three runs ([results/0.10.0-client-windows.json](results/0.10.0-client-windows.json)), time per call:

![FiveRS on the game client](results/0.10.0-client-windows-light.svg#gh-light-mode-only)
![FiveRS on the game client](results/0.10.0-client-windows-dark.svg#gh-dark-mode-only)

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

To run them, build the Rust side and copy the JS one into the resources of any server:

```sh
cargo fivers build -p bench-client-rust --out <server-data>/resources
```

```cfg
ensure bench-client-rust
ensure bench-client-js
```

Join the server, open the F8 console and type `/bench_client_rust` and `/bench_client_js`; each prints one line, `bench-client rust: ...` and `bench-client js: ...`. Stand still while they run: each takes about two seconds and freezes the game meanwhile. Save the two lines of each run to a text file and draw the chart:

```sh
python benchmarks/client-chart.py benchmarks/results/mine-client.json run1.txt run2.txt run3.txt
```

## Contents

| Path | What it is |
|---|---|
| [`resources/bench-lua`](resources/bench-lua) | The Lua side. It starts the turns and prints the table. |
| [`resources/bench-js`](resources/bench-js) | The JS side. |
| [`rust`](rust) | The Rust side, the crate `bench-rust`. |
| [`resources/bench-start-lua`](resources/bench-start-lua), [`resources/bench-start-js`](resources/bench-start-js), [`start-rust`](start-rust) | The small resources that are restarted. |
| [`client-rust`](client-rust), [`resources/bench-client-js`](resources/bench-client-js) | The client benchmarks: the Rust side, the crate `bench-client-rust`, and the JS side. |
| [`chart.py`](chart.py) | Turns runs into results and charts. |
| [`client-chart.py`](client-chart.py) | The same for the client benchmarks. |
| [`results/`](results) | The published results. |
