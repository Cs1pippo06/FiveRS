# Benchmarks

The same operations, written in Lua, JS and Rust, timed on the same server, and the same operations in JS and Rust on the game client. Every number here can be measured again with these resources. The benchmark of oxmysql against FiveRS oxmysql is in [`oxmysql/bench`](../oxmysql/bench); its results are in [Performance](../docs/performance.md#oxmysql). The benchmark of ESX against FiveRS ESX is in [`esx/bench`](../esx/bench), with its results in the [ESX README](../esx/README.md#benchmark).

![Speed compared with Lua](results/0.11.0-windows-light.svg#gh-light-mode-only)
![Speed compared with Lua](results/0.11.0-windows-dark.svg#gh-dark-mode-only)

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

FiveRS 0.11.0 on the official FXServer build 38435, Windows. The median of three runs, each on a freshly started server ([results/0.11.0-windows.json](results/0.11.0-windows.json)). The results of earlier versions are in [results/](results/).

| Operation | Lua | JS | Rust | Rust compared with Lua |
|---|---:|---:|---:|---|
| Native call (GetGameTimer) | 0.11 ms | 0.18 ms | **0.09 ms** | 1.1× faster |
| Native call (GetHashKey) | 0.17 ms | 0.34 ms | **0.10 ms** | 1.7× faster |
| Event, no arguments | 7.35 ms | 6.05 ms | **2.50 ms** | 2.9× faster |
| Event with a table | 9.88 ms | 10.4 ms | **4.75 ms** | 2.1× faster |
| Export call with a table | 12.3 ms | 13.1 ms | **5.11 ms** | 2.4× faster |
| msgpack encode + decode | 2.29 ms | 3.34 ms | **0.59 ms** | 3.9× faster |
| JSON encode + decode | 2.34 ms | 1.41 ms | **0.94 ms** | 2.5× faster |
| Sort 1000 numbers | 194 ms | 153 ms | **12.3 ms** | 15.8× faster |
| Nearest of 500 points | 23.8 ms | 0.88 ms | **0.73 ms** | 32.5× faster |
| Build a string of 100 numbers | 16.1 ms | 2.75 ms | **2.67 ms** | 6.0× faster |
| Restart a resource (per restart) | 4.10 ms | 57.9 ms | **2.90 ms** | 1.4× faster |

### On Linux

![Speed compared with Lua, on Linux](results/0.12.1-linux-light.svg#gh-light-mode-only)
![Speed compared with Lua, on Linux](results/0.12.1-linux-dark.svg#gh-dark-mode-only)

FiveRS 0.12.1 on the official Linux build 38435 of FXServer, in WSL2 on the same machine as the Windows results, with the server data on the Linux file system: the median of three runs, each on a freshly started server ([results/0.12.1-linux.json](results/0.12.1-linux.json)).

| Operation | Lua | JS | Rust | Rust compared with Lua |
|---|---:|---:|---:|---|
| Native call (GetGameTimer) | 0.10 ms | 0.27 ms | **0.07 ms** | 1.4× faster |
| Native call (GetHashKey) | 0.15 ms | 0.41 ms | **0.08 ms** | 1.9× faster |
| Event, no arguments | 8.14 ms | 8.49 ms | **2.05 ms** | 4.0× faster |
| Event with a table | 13.1 ms | 13.2 ms | **4.06 ms** | 3.2× faster |
| Export call with a table | 16.1 ms | 16.8 ms | **4.52 ms** | 3.6× faster |
| msgpack encode + decode | 3.69 ms | 5.47 ms | **0.55 ms** | 6.8× faster |
| JSON encode + decode | 4.20 ms | 1.56 ms | **0.88 ms** | 4.8× faster |
| Sort 1000 numbers | 151 ms | 153 ms | **11.3 ms** | 13.4× faster |
| Nearest of 500 points | 22.8 ms | 0.84 ms | **0.68 ms** | 33.8× faster |
| Build a string of 100 numbers | 21.1 ms | 2.62 ms | **2.51 ms** | 8.4× faster |
| Restart a resource (per restart) | 5.05 ms | 73.8 ms | **3.00 ms** | 1.7× faster |

Rust is the fastest of the three in every test, as on Windows. Events, exports and serialization gain more over Lua than on Windows, 3.2 to 6.8 times, as Lua and JS run them slower there and Rust as fast or faster.

In 0.12.0, JS built the string 1.2 times faster than Rust on Linux: the C library of the Linux server, musl, copies short blocks slowly, and Wasmtime copies through it each time a Rust string grows. Since 0.12.1 the runtime copies short blocks itself; the string takes 26% less time.

## Reading the results

- **Script logic is where Rust gains most.** Sorting, searching and building data run 6 to 32 times faster than in Lua. JS, with its JIT compiler, comes closest: Rust is level with it on building a string, 1.2 times faster on the nearest point and 12 times faster on sorting.
- **Events, exports and serialization are 2 to 4 times faster.** Rust encodes its arguments with typed `serde` code, without walking a dynamic table.
- **Native calls are faster than in Lua.** Each call crosses the sandbox and its arguments are checked, yet it costs 0.09 to 0.10 ms per 1,000 calls, against 0.11 ms (`GetGameTimer`) and 0.17 ms (`GetHashKey`) in Lua. Before 0.9.1 they cost about three times more.
- **Restarts are 1.4 times faster than Lua.** The compiled module is kept in memory, and a resource that starts again with the same file reuses it: neither compiling nor hashing the file. JS starts a new engine each time.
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

The same operations in a Lua client script, a JS one and a Rust one, run through the [client bridge](../docs/client/bridge.md) in FiveM. FiveRS 0.11.0 on Windows, the median of three runs in one session ([results/0.11.0-client-windows.json](results/0.11.0-client-windows.json)), time per call:

![FiveRS on the game client](results/0.11.0-client-windows-light.svg#gh-light-mode-only)
![FiveRS on the game client](results/0.11.0-client-windows-dark.svg#gh-dark-mode-only)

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

Rust is ahead of Lua everywhere but on `GetEntityCoords`, and ahead of JS everywhere but on building a string. A native that returns a vector is 2.7 times slower than in Lua because the client runs the module inside the game's JS runtime, which makes a new JS array for every vector result, where Lua puts three numbers on its stack; JS scripts pay the same, and no script can avoid it. [Why some calls are slower than Lua](../docs/client/bridge.md#why-some-calls-are-slower-than-lua) explains it, with the ways around it that were measured.

The measurements of 0.10.0, against JS only, are in [results/0.10.0-client-windows.json](results/0.10.0-client-windows.json).

To run them, build the Rust side and copy the Lua and JS ones into the resources of any server:

```sh
cargo fivers build -p bench-client-rust --out <server-data>/resources
```

```cfg
ensure bench-client-js
ensure bench-client-lua
ensure bench-client-rust
```

Join the server, open the F8 console and type `/bench_client_lua`, `/bench_client_js` and `/bench_client_rust`; each prints one line, `bench-client lua: ...` and so on. The Lua side reads the time from an export of `bench-client-js`, as the Lua runtime of the client has no clock of real time. Stand still while they run: each takes a few seconds and freezes the game meanwhile. Save the three lines of each run to a text file and draw the chart:

```sh
python benchmarks/client-chart.py benchmarks/results/mine-client.json run1.txt run2.txt run3.txt
```

`/bench_client_check` compares natives that a script could compute itself, such as `Vdist` and `Floor`, with the game's own on thousands of inputs, and tells whether values such as the game timer change within a frame.

## Contents

| Path | What it is |
|---|---|
| [`resources/bench-lua`](resources/bench-lua) | The Lua side. It starts the turns and prints the table. |
| [`resources/bench-js`](resources/bench-js) | The JS side. |
| [`rust`](rust) | The Rust side, the crate `bench-rust`. |
| [`resources/bench-start-lua`](resources/bench-start-lua), [`resources/bench-start-js`](resources/bench-start-js), [`start-rust`](start-rust) | The small resources that are restarted. |
| [`client-rust`](client-rust), [`resources/bench-client-lua`](resources/bench-client-lua), [`resources/bench-client-js`](resources/bench-client-js) | The client benchmarks: the Rust side, the crate `bench-client-rust`, and the Lua and JS sides. |
| [`chart.py`](chart.py) | Turns runs into results and charts. |
| [`client-chart.py`](client-chart.py) | The same for the client benchmarks. |
| [`results/`](results) | The published results. |
