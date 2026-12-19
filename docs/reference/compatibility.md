---
title: Compatibility
---

# Compatibility

## FiveRS and FXServer builds

The runtime uses internal interfaces of FXServer, so each FiveRS release is built for one FXServer build and tested with it: the official build of that number, from the FXServer artifacts for [Windows](https://runtime.fivem.net/artifacts/fivem/build_server_windows/master/) and for [Linux](https://runtime.fivem.net/artifacts/fivem/build_proot_linux/master/).

| FiveRS | FXServer build | Windows | Linux | Script ABI |
|--------|----------------|---------|-------|------------|
| 0.12.2 | 38435 | yes | yes | 1.1 |
| 0.12.1 | 38435 | yes | yes | 1.1 |
| 0.12.0 | 38435 | yes | yes | 1.1 |
| 0.11.1 | 38435 | yes | not yet | 1.1 |
| 0.11.0 | 38435 | yes | not yet | 1.1 |
| 0.10.0 | 38435 | yes | not yet | 1.1 |
| 0.9.2 | 38435 | yes | not yet | 1.0 |
| 0.9.1 | 38435 | yes | not yet | 1.0 |
| 0.9.0 | 38435 | yes | not yet | 1.0 |

With another FXServer build, the runtime may fail to load or crash the server. When a new FXServer build becomes the recommended one, a FiveRS release for it follows.

## Scripts and runtimes

A script built with the SDK targets a version of the script ABI, the interface between scripts and the runtime. A runtime runs every script of the same major ABI version whose minor version is not newer than its own ([versioning](abi.md#versioning)). A runtime update therefore does not require building scripts again, as long as the major version stays the same.

The SDK reports ABI 1.0 and imports the functions of 1.1, TCP and local time, only when a script uses them. A script that uses neither runs on a 0.9 runtime too; one that uses them needs the runtime of 0.10 or later, and an older one refuses it with an error that names the missing import. The Windows runtime of 0.11.0 to 0.12.1 is the same as that of 0.10: a server on 0.10 runs the server scripts of 0.11 and 0.12. The Linux runtime, since 0.12.0, is built from the same sources and runs the same modules; 0.12.1 copies short blocks of memory faster there. The runtime of 0.12.2 skips the ticks of a script that waits for nothing, when the script exports `fivers_next_tick`, as every script built with the SDK 0.11.0 or later does: older scripts run as before.

## Client scripts

The client bridge runs scripts of ABI 1.0 and 1.1 in FiveM, with every import but TCP. `cargo fivers build` writes the bridge of its own version next to the module, so a client resource carries the bridge it was built with and needs nothing on the server.

The generated client natives of 0.11, `fivers::natives::client`, call the [typed natives](abi.md#typed-natives-client) of the bridge, which the bridge of 0.10 does not have: build client scripts with `cargo fivers` 0.11 or later. A module that uses them, built by an older `cargo fivers`, fails to start in the game with an error that names a missing import of `fivers_native`.

The bridge of 0.11.1 keeps a Rust function alive while a Lua or JS client script holds it: with older bridges, a Rust export called from a Lua client script fails with `Invalid ref call attempt`. Build client scripts again with `cargo fivers` 0.11.1 to get it.

The bridge of 0.12.2 removes its tick handler while a script waits for nothing, so that the JS scheduler has nothing to run for an idle client script. Build client scripts again with `cargo fivers` 0.12.2 to get it.

## Rust

The SDK needs Rust 1.85 or newer, with the `wasm32-wasip1` target. Scripts compile on Windows, Linux and macOS: the module is the same on every platform, and a module built on one runs on a server of any platform FiveRS supports.
