# Installing on a server

The FiveRS runtime is a scripting component, `citizen-scripting-wasm.dll`. FXServer loads the components that its `components.json` lists, so installing FiveRS means putting the DLL next to the server's binaries and adding its name to that list. Nothing else of the server changes.

## Which FXServer build

The runtime uses internal interfaces of FXServer, which can change from one build to the next. Each FiveRS release is therefore built for one FXServer build and tested with it:

| FiveRS | FXServer build | Platform |
|--------|----------------|----------|
| 0.9.0 | 38435 (recommended in December 2026) | Windows |

Use the FXServer build that the release names. With another build, the runtime may fail to load or crash the server.

## Installing with the installer

1. Download the official Windows server build from the [FXServer artifacts](https://runtime.fivem.net/artifacts/fivem/build_server_windows/master/) and unpack it, as for any server.
2. Download `fivers-<version>-windows.zip` from the FiveRS release and unpack it into the server folder, next to `FXServer.exe`.
3. Stop the server if it runs, and double-click `install.cmd`.

The installer ([`install/install.ps1`](../install/install.ps1)):

- refuses a server of another FXServer build than the release's (`-Force` overrides it), and a server that is running;
- checks `citizen-scripting-wasm.dll` against `SHA256SUMS`;
- adds `"citizen:scripting:wasm"` to `components.json`, after keeping the original as `components.json.bak`.

Run it again at any time: it changes nothing when FiveRS is installed already. From a command line, `install.cmd -Server <folder>` installs into another folder, and `install.cmd -Uninstall` removes FiveRS: the entry in `components.json` and the DLL.

Then check the installation as in step 5 below.

## Installing by hand

1. Download the official Windows server build from the [FXServer artifacts](https://runtime.fivem.net/artifacts/fivem/build_server_windows/master/) and unpack it, as for any server.
2. Download the FiveRS release and take `citizen-scripting-wasm.dll` from it. Check it against `SHA256SUMS` from the same release:

   ```powershell
   Get-FileHash citizen-scripting-wasm.dll
   ```

3. Put the DLL in the server folder, next to `FXServer.exe`.
4. Open `components.json` in that folder and add `"citizen:scripting:wasm"` after `"citizen:scripting:lua"`:

   ```json
   "citizen:scripting:core",
   "citizen:scripting:lua",
   "citizen:scripting:wasm",
   ```

5. Start the server as usual. In its console, type `wasm_stats`:

   ```text
   wasm_stats: runtimes=0 stores=0 modules=0
   ```

   If the command is unknown, the runtime is not loaded: check the name in `components.json` and that the DLL is next to `FXServer.exe`.

## Updating FXServer

An FXServer update replaces `components.json`, which removes the FiveRS entry, and may need another FiveRS release. Before updating, check that a FiveRS release names the new build. Then run that release's installer, or put its DLL in the server folder and add the entry again.

## Removing FiveRS

Run `install.cmd -Uninstall`, or by hand: remove `"citizen:scripting:wasm"` from `components.json` and delete `citizen-scripting-wasm.dll`. Resources with `.wasm` scripts no longer start; the rest of the server is unchanged.

## Running a Rust resource

A Rust resource is a folder with an `fxmanifest.lua` and a `.wasm` module, which `cargo fivers build` writes:

```lua
fx_version 'cerulean'
game 'common'

server_script 'script.wasm'
```

Start it like any resource: `ensure my_script` in `server.cfg`, or `ensure`, `restart` and `stop` in the console. Its output and its errors are printed in the server console under the resource's name, like a Lua script's.

## Configuration

These convars set the limits of every Rust script. Set them in `server.cfg` with `set`, then restart the server: the runtime reads them when it starts, so a `set` in the console has no effect.

| Convar | Default | Meaning |
|--------|---------|---------|
| `wasm_callTimeoutMs` | `5000` | How long a single call into a script may run. A script that runs longer, such as one stuck in a loop, is stopped with an error and the server goes on. |
| `wasm_maxMemoryMb` | `512` | The memory of one script. A script that asks for more fails as with an allocation failure. |
| `wasm_maxTableElements` | `100000` | The size of a script's function tables. |
| `wasm_cache` | `true` | Keeps compiled modules in memory, so a resource that restarts with the same module does not compile it again. |
| `wasm_allowUntypedResults` | `false` | Lets natives without type information return strings and vectors. For local debugging only: see [Security](security.md). |

## Console commands

`wasm_stats` prints the number of running scripts, their stores and the compiled modules kept in memory, then the memory of each Rust resource:

```text
wasm_stats: runtimes=2 stores=2 modules=2
wasm_stats: my_script memory=1179648
```

The memory of a Rust resource also shows in `resmon`, and `profiler` records its calls like a Lua resource's.
