# Changelog

## 0.9.0 — preview

The first release: the server runtime on Windows, for FXServer build 38435.

- **Runtime.** Rust scripts compiled to WebAssembly run inside FXServer, next to Lua, JS and C#, in a Wasmtime sandbox with limits on time, memory and tables.
- **SDK.** The `fivers` crate covers what a Lua server script uses:
  - all server natives, generated from the official declarations, with typed entity, player and state bag handles;
  - events and net events, exports, commands, and function references in both directions;
  - async tasks, waits and timeouts;
  - state bags, convars, KVP and resource files;
  - msgpack values compatible with Lua, JS and C#, through `serde`.
- **Tools.** `cargo fivers new` creates a script and `cargo fivers build` builds it into a resource.
- **Installer.** `install.cmd` checks the FXServer build and the DLL, and adds the runtime to `components.json`; `-Uninstall` removes it.
- **Examples.** Five resources, each used from Lua.

Not yet: Linux servers (before 1.0) and the client (after 1.0).
