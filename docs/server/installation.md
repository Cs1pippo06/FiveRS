---
title: Installation
---

# Installation

The FiveRS runtime is a scripting component, `citizen-scripting-wasm.dll`. FXServer loads the components that its `components.json` lists, so installing FiveRS means putting the DLL next to the server's binaries and adding its name to that list. Nothing else of the server changes.

## Which FXServer build

The runtime uses internal interfaces of FXServer, which can change from one build to the next. Each FiveRS release is therefore built for one FXServer build and tested with it. [Compatibility](../reference/compatibility.md) lists them:

| FiveRS | FXServer build | Platform |
|--------|----------------|----------|
| 0.11.1 | 38435 | Windows |
| 0.11.0 | 38435 | Windows |
| 0.10.0 | 38435 | Windows |
| 0.9.2 | 38435 | Windows |
| 0.9.1 | 38435 | Windows |
| 0.9.0 | 38435 | Windows |

Use the FXServer build that the release names. With another build, the runtime may fail to load or crash the server; the installer refuses it.

## With the installer

1. Download the official Windows server build from the [FXServer artifacts](https://runtime.fivem.net/artifacts/fivem/build_server_windows/master/) and unpack it, as for any server.
2. Download `fivers-<version>-windows.zip` from the [FiveRS release](https://github.com/Cs1pippo06/FiveRS/releases) and unpack it into the server folder, next to `FXServer.exe`.
3. Stop the server if it runs, and double-click `install.cmd`.

The installer:

- refuses a server of another FXServer build than the release's, and a server that is running;
- checks `citizen-scripting-wasm.dll` against `SHA256SUMS`;
- adds `"citizen:scripting:wasm"` to `components.json`, after keeping the original as `components.json.bak`.

Running it again changes nothing when FiveRS is installed already. From a command line:

```powershell
install.cmd -Server D:\fxserver   # install into another folder
install.cmd -Uninstall            # remove FiveRS
install.cmd -Force                # install on another FXServer build (not recommended)
```

Then [check the installation](#check-the-installation).

## By hand

1. Download the official Windows server build and unpack it.
2. Take `citizen-scripting-wasm.dll` from the FiveRS release and check it against `SHA256SUMS` from the same release:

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

## Check the installation

Start the server as usual. In its console, type `wasm_stats`:

```text
wasm_stats: runtimes=0 stores=0 modules=0
```

If the command is unknown, the runtime is not loaded; see [Troubleshooting](troubleshooting.md#wasm_stats-is-an-unknown-command).

To try a script, build one of the [examples](../examples.md) or [your first script](../scripting/getting-started.md), copy its folder into `resources` and `ensure` it.

## Updating FXServer

An FXServer update replaces `components.json`, which removes the FiveRS entry, and may need another FiveRS release. Before updating:

1. check in [Compatibility](../reference/compatibility.md) that a FiveRS release supports the new build;
2. update FXServer;
3. run the installer of that FiveRS release, or put its DLL in the server folder and add the entry again.

## Updating FiveRS

Stop the server, unpack the new release into the server folder and run its `install.cmd`. Rust resources do not need to be built again for a new release of the same major version: the runtime accepts modules built with an older SDK of the same ABI ([versioning](../reference/abi.md#versioning)).

## Removing FiveRS

Run `install.cmd -Uninstall`, or by hand remove `"citizen:scripting:wasm"` from `components.json` and delete `citizen-scripting-wasm.dll`. Resources with `.wasm` scripts no longer start; the rest of the server is unchanged.
