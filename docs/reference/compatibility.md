---
title: Compatibility
---

# Compatibility

## FiveRS and FXServer builds

The runtime uses internal interfaces of FXServer, so each FiveRS release is built for one FXServer build and tested with it: the official Windows build of that number, from the [FXServer artifacts](https://runtime.fivem.net/artifacts/fivem/build_server_windows/master/).

| FiveRS | FXServer build | Windows | Linux | Script ABI |
|--------|----------------|---------|-------|------------|
| 0.10.0 | 38435 | yes | not yet | 1.1 |
| 0.9.2 | 38435 | yes | not yet | 1.0 |
| 0.9.1 | 38435 | yes | not yet | 1.0 |
| 0.9.0 | 38435 | yes | not yet | 1.0 |

With another FXServer build, the runtime may fail to load or crash the server. When a new FXServer build becomes the recommended one, a FiveRS release for it follows.

## Scripts and runtimes

A script built with the SDK targets a version of the script ABI, the interface between scripts and the runtime. A runtime runs every script of the same major ABI version whose minor version is not newer than its own ([versioning](abi.md#versioning)). A runtime update therefore does not require building scripts again, as long as the major version stays the same.

The SDK of 0.10 reports ABI 1.0 and imports the functions of 1.1, TCP and local time, only when a script uses them. A script built with 0.10 that uses neither runs on a 0.9 runtime too; one that uses them needs the 0.10 runtime, and an older one refuses it with an error that names the missing import.

## Client scripts

The client bridge of 0.10 runs scripts of ABI 1.0 and 1.1 in FiveM, with every import but TCP. `cargo fivers build` writes the bridge of its own version next to the module, so a client resource carries the bridge it was built with and needs nothing on the server.

## Rust

The SDK needs Rust 1.85 or newer, with the `wasm32-wasip1` target. Scripts compile on Windows, Linux and macOS: the module is the same on every platform, and a module built on one runs on a server of any platform FiveRS supports.
