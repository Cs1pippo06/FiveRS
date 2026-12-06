# Security

This page describes what the WebAssembly runtime of FiveRS protects against and what it does not. The [ABI reference](../reference/abi.md) has the exact behaviour of each import and limit.

## What the sandbox protects

A Rust script runs as a WebAssembly module in Wasmtime. The runtime keeps the server process safe from the module's code:

- **Memory.** The module only sees its own linear memory. Every span the module gives the runtime, whether arguments, strings, result records or buffers, is checked against the memory size before it is read or written. The runtime never hands the module a pointer into its own memory.
- **Natives.** The module calls natives through the same invoker as Lua and JS. Strings are copies, out-parameters are invoker fields, and the runtime decides how a result is read from the native's type information, not the module. A native without type information can only return numbers to the module, unless `wasm_allowUntypedResults` is set for local debugging ([ABI, Result kinds](../reference/abi.md#result-kinds)).
- **Time.** Every call into the module has a deadline, `wasm_callTimeoutMs` (default 5000 ms). An infinite loop ends with an error instead of blocking the server thread. Calls nested through events stop at 16 levels.
- **Space.** The linear memory is capped by `wasm_maxMemoryMb` (default 512) and table size by `wasm_maxTableElements` (default 100000); a module may define one memory and at most 8 tables.
- **WASI.** The module gets the clock, the random source, and stdout and stderr, which go to the resource's console channel. It gets no files, directories, environment variables, arguments, sockets or processes.
- **Network.** A module opens no connection unless the server owner lists its address in `wasm_allowConnect`, which is empty by default. The runtime compares the host name and port the module asks for with the list before resolving the name, so a module cannot reach another address through a name of its own. Each resource may hold 64 connections, with at most 16 MiB buffered each way on each, and they all close when the resource stops ([ABI, TCP](../reference/abi.md#tcp)).
- **Errors.** A trap or a panic ends the current call and is printed as a script error. The server and the other resources keep running.

Before a release, the runtime is tested with random and malformed arguments to every import and with damaged modules, also under the AddressSanitizer, for hours with new seeds.

## What it does not protect

The sandbox protects the server from the module's code. It does not reduce what a script is allowed to do on the server. A Rust script can call every server native, exactly like a Lua or JS script: it can change players, entities, convars and resource files, run commands that its resource's ACE principal allows, and use whatever the natives can reach. Install a Rust resource only if you would install the same resource written in Lua.

Wasmtime itself is part of what is trusted. FiveRS uses a long-term support release of Wasmtime and moves to its security fixes.

## Compiled modules

A compiled module is machine code, which runs outside the sandbox. The runtime therefore compiles modules itself from the `.wasm` file and keeps them in memory only, for the rest of the server's life: it never writes compiled modules to disk or loads them from disk.

## Reporting a vulnerability

Do not open a public issue for a vulnerability. Use GitHub's private vulnerability reporting on this repository (Security, Report a vulnerability).
