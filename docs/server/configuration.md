---
title: Configuration
---

# Configuration

## Convars

These convars set the limits of every Rust script. Set them in `server.cfg` with `set`, then restart the server:

```text
set wasm_callTimeoutMs 2000
set wasm_maxMemoryMb 256
```

The runtime reads them from the server's configuration when it starts, like the C# runtime reads its own: a `set` typed in the console later, or a `SetConvar` from a script, has no effect on them.

| Convar | Default | Meaning |
|--------|---------|---------|
| `wasm_callTimeoutMs` | `5000` | How long one call into a script may run, including the calls nested inside it. A script that runs longer, such as one stuck in a loop, is stopped with `the call took longer than wasm_callTimeoutMs (N ms) and was stopped`, and the server goes on. Lua has no such limit: a Lua loop freezes the server. |
| `wasm_maxMemoryMb` | `512` | The memory of one script. A script that asks for more fails as with an allocation failure. |
| `wasm_maxTableElements` | `100000` | The size of a script's function tables. Scripts made with the SDK stay far below it. |
| `wasm_cache` | `true` | Keeps compiled modules in memory, so a resource that restarts with the same module starts without compiling it again. |
| `wasm_allowConnect` | empty | The addresses scripts may open TCP connections to: `host:port` entries, separated by spaces or commas, such as `"127.0.0.1:3306 db.example.com:3306"`. Empty allows none. A database driver such as [FiveRS oxmysql](https://github.com/Cs1pippo06/FiveRS/tree/main/oxmysql) needs its database here. See [TCP and local time](../scripting/network-and-time.md). |
| `wasm_allowUntypedResults` | `false` | Lets natives without type information return strings and vectors. For local debugging only: see [Security](security.md). |

## Console commands

`wasm_stats` prints the number of running scripts, their stores and the compiled modules kept in memory, then the memory of each Rust resource:

```text
wasm_stats: runtimes=2 stores=2 modules=2
wasm_stats: my_script memory=1179648
```

A resource that is stopped and started again comes back to the same numbers: a count that grows with every restart would be a leak.

## Monitoring

Rust resources show in the server's usual tools:

- **`resmon`** shows the memory of a Rust resource: the size of its WebAssembly memory.
- **The profiler.** With `profiler resource <name> <frames>`, each call into a Rust script is a scope named after the event, such as `fivers_on_event (playerJoining)`.
- **Errors** are printed on the console under the resource's name, as `SCRIPT ERROR in <resource> (...)`, with the script's backtrace.
- **Compilation.** With `set developer 1`, the runtime prints whether each module was compiled or reused from memory when its resource starts.
