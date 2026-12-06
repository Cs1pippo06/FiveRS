---
title: Performance
---

# Performance

The same operations, written in Lua, JS and Rust, timed in turns on the same server.

![FiveRS performance: Lua, JS and Rust on the same server](../benchmarks/results/0.9.2-windows-light.svg#gh-light-mode-only)
![FiveRS performance: Lua, JS and Rust on the same server](../benchmarks/results/0.9.2-windows-dark.svg#gh-dark-mode-only)

## Results

FiveRS 0.9.2 on the official FXServer build 38435, Windows: the median of three runs, each on a freshly started server. Milliseconds per 1,000 operations, the unit of `resmon`, and per restart for restarts; lower is better.

| Operation | Lua | JS | Rust | Rust compared with Lua |
|---|---:|---:|---:|---|
| Native call (GetGameTimer) | 0.11 ms | 0.18 ms | **0.09 ms** | 1.2× faster |
| Native call (GetHashKey) | 0.17 ms | 0.33 ms | **0.09 ms** | 1.8× faster |
| Event, no arguments | 7.05 ms | 6.05 ms | **2.41 ms** | 2.9× faster |
| Event with a table | 9.84 ms | 9.77 ms | **4.60 ms** | 2.1× faster |
| Export call with a table | 12.0 ms | 11.9 ms | **5.00 ms** | 2.4× faster |
| msgpack encode + decode | 2.27 ms | 3.30 ms | **0.53 ms** | 4.3× faster |
| JSON encode + decode | 2.30 ms | 1.40 ms | **0.92 ms** | 2.5× faster |
| Sort 1000 numbers | 190 ms | 152 ms | **11.4 ms** | 16.6× faster |
| Nearest of 500 points | 23.0 ms | 0.86 ms | **0.72 ms** | 31.8× faster |
| Build a string of 100 numbers | 16.0 ms | 2.71 ms | **2.67 ms** | 6.0× faster |
| Restart a resource (per restart) | 4.10 ms | 56.7 ms | **2.75 ms** | 1.5× faster |

## What the numbers mean

- **Script logic is where Rust gains most.** Sorting, searching and building data run 6 to 32 times faster than in Lua. JS, with its JIT compiler, comes closest: Rust is level with it on building a string, 1.2 times faster on the nearest point and 13 times faster on sorting.
- **Events, exports and serialization are 2 to 4 times faster.** Rust encodes its arguments with typed `serde` code, without walking a dynamic table.
- **Native calls are faster than in Lua.** Each call crosses the sandbox and its arguments are checked, yet it costs about 0.09 ms per 1,000 calls, against 0.11 ms (`GetGameTimer`) and 0.17 ms (`GetHashKey`) in Lua. Before 0.9.1 they cost about three times more.
- **Restarts are 1.5 times faster than Lua.** The compiled module is kept in memory, and a resource that starts again with the same file reuses it: neither compiling nor hashing the file. JS starts a new engine each time.
- **The build settings count.** Scripts are built with `opt-level = 3` and the LLVM flags of the `.cargo/config.toml` that `cargo fivers new` writes ([cargo fivers](reference/cargo-fivers.md#build-settings)). With `opt-level = "s"`, the setting of scripts made before 0.9.2, CPU-bound code runs up to twice as slow.

In practice: nothing a script does is slower than in Lua or JS, and the more work it does, the more it gains.

## How it is measured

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

Absolute times depend on the machine: compare the runtimes with each other, on the same server.

## Measure it yourself

The benchmark resources are in [`benchmarks/`](https://github.com/Cs1pippo06/FiveRS/tree/main/benchmarks) in the repository. Build the two Rust resources with `cargo fivers build`, copy the Lua and JS ones, `ensure` them, and start the server: the table appears on the console after about half a minute, and `fivers_bench` runs it again. The folder's README has the steps and a script that draws this chart from your own runs.
