---
title: Troubleshooting
---

# Troubleshooting

## `wasm_stats` is an unknown command

The runtime is not loaded. Check that:

- the runtime is next to the server binaries: `citizen-scripting-wasm.dll` next to `FXServer.exe` on Windows; `libcitizen-scripting-wasm.so` and `libcitizen-scripting-wasm.json` in `alpine/opt/cfx-server`, next to `FXServer`, on Linux;
- `components.json` in the same folder lists `"citizen:scripting:wasm"`, spelled exactly so. An FXServer update replaces `components.json` and removes the entry: run the installer again;
- the server is the build of the FiveRS release ([Compatibility](../reference/compatibility.md)).

## Linux: the server crashes at start with `Assertion failed: IsObject()`

The assertion comes from `rapidjson`, in `FindMember`: `libcitizen-scripting-wasm.json` is missing next to `libcitizen-scripting-wasm.so`. FXServer reads the description of each component from that file: copy it from the release, or run `install.sh` again.

## The server crashes at start, or when a Rust resource starts

The FXServer build is most likely not the one the FiveRS release is built for. Use the build that [Compatibility](../reference/compatibility.md) names, or a FiveRS release made for your build.

## A resource does not start

Its error is printed on the console when it starts:

| Error | Cause |
|---|---|
| `the module does not export fivers_abi_version: it was not built for the FiveRS ABI` | The `.wasm` file is not a FiveRS script. Build it with `cargo fivers build`, from a crate that depends on `fivers`. |
| `the module targets FiveRS ABI X.Y, this server supports A.B` | The script was built with a newer SDK than the runtime. Update FiveRS on the server, or build the script with the SDK of the server's release. |
| `a resource can load only one .wasm module` | The manifest lists two `.wasm` files. Put each Rust script in its own resource; Lua and JS files can stay next to the module. |
| a missing import is named | The module needs a function the runtime does not provide, such as one from a WASI version other than preview 1. Build it for `wasm32-wasip1`, as `cargo fivers build` does. |

## A call fails

| Error | Cause |
|---|---|
| `the call took longer than wasm_callTimeoutMs (N ms) and was stopped` | A handler ran longer than [`wasm_callTimeoutMs`](configuration.md#convars). Wait with `wait(ms).await` in a task instead of looping, or move long work across ticks. |
| `SCRIPT ERROR: panicked at <file>:<line>: <message>` | The script panicked. The call stops there; later calls work. Return an `Err` instead of panicking where an error is expected. |
| `event <name> was not safe for net` | A client triggered an event the script did not register for the network. Use `#[fivers::net_event]` or `events::on_net`, as `RegisterNetEvent` in Lua. |
| `native <hash> has no type information: only VOID, INT, LONG and FLOAT results are allowed` | A native that FXServer has no declaration for was called for a string or vector result. Such a native can only return numbers to a script; see [Security](security.md). |

## A Rust resource uses a lot of memory

`resmon` and `wasm_stats` show a resource's WebAssembly memory. It grows when the script allocates and does not shrink, as a process's heap. A resource that grows with every event keeps data it no longer needs, such as handlers or callbacks never removed. [`wasm_maxMemoryMb`](configuration.md#convars) caps it.

## Getting help

Open an issue on [GitHub](https://github.com/Cs1pippo06/FiveRS/issues) with the FiveRS release, the FXServer build, the console output and, when possible, the smallest resource that shows the problem. Report vulnerabilities privately, as [Security](security.md#reporting-a-vulnerability) describes.
