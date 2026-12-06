---
title: Performance
---

# Performance

The same operations, written in Lua, JS and Rust, timed in turns on the same server.

![FiveRS performance: Lua, JS and Rust on the same server](../benchmarks/results/0.9.1-windows-light.svg#gh-light-mode-only)
![FiveRS performance: Lua, JS and Rust on the same server](../benchmarks/results/0.9.1-windows-dark.svg#gh-dark-mode-only)

## Results

FiveRS 0.9.1 on the official FXServer build 38435, Windows: the median of three runs, each on a freshly started server. Milliseconds per 1,000 operations, the unit of `resmon`, and per restart for restarts; lower is better.

| Operation | Lua | JS | Rust | Rust compared with Lua |
|---|---:|---:|---:|---|
| Native call (GetGameTimer) | 0.11 ms | 0.18 ms | **0.10 ms** | 1.1× faster |
| Native call (GetHashKey) | 0.16 ms | 0.34 ms | **0.10 ms** | 1.7× faster |
| Event, no arguments | 7.32 ms | 6.18 ms | **2.73 ms** | 2.7× faster |
| Event with a table | 10.2 ms | 9.58 ms | **5.53 ms** | 1.8× faster |
| Export call with a table | 12.1 ms | 12.4 ms | **6.53 ms** | 1.9× faster |
| msgpack encode + decode | 2.34 ms | 3.49 ms | **1.10 ms** | 2.1× faster |
| JSON encode + decode | 2.38 ms | 1.41 ms | **1.35 ms** | 1.8× faster |
| Sort 1000 numbers | 195 ms | 155 ms | **11.9 ms** | 16.4× faster |
| Nearest of 500 points | 23.2 ms | 0.85 ms | **1.35 ms** | 17.2× faster |
| Build a string of 100 numbers | 16.2 ms | 2.67 ms | **4.46 ms** | 3.6× faster |
| Restart a resource (per restart) | 4.05 ms | 57.5 ms | **3.20 ms** | 1.3× faster |

## What the numbers mean

- **Script logic is where Rust gains most.** Sorting, searching and building data run 3.6 to 17 times faster than in Lua. JS, with its JIT compiler, is close to Rust or ahead of it on the simplest loops.
- **Events, exports and serialization are about twice as fast.** Rust encodes its arguments with typed `serde` code, without walking a dynamic table.
- **Native calls are as fast as Lua or faster.** Each call crosses the sandbox and its arguments are checked, yet it costs about 0.10 ms per 1,000 calls, against 0.11 ms (`GetGameTimer`) and 0.16 ms (`GetHashKey`) in Lua. Before 0.9.1 they cost about three times more.
- **Restarts are faster than Lua.** The compiled module is cached in memory, so starting a resource again does not compile it again. JS starts a new engine each time.

In practice: the more work a script does, the more it gains, and nothing it does is slower than in Lua.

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
