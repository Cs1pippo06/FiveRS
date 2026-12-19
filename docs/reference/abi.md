# FiveRS host↔guest ABI, version 1.1

This document specifies the interface between the host component `citizen-scripting-wasm` (C++, inside FXServer) and a FiveRS guest module (Rust compiled to WebAssembly). The `fivers` crate (`sdk/fivers`) implements the guest side for scripts.

Error messages quoted in this document are the host's exact text.

## Goals

- **Same behaviour as Lua and JS.** Native calls go through the same `fx::ScriptNativeContext` invoker and the same type information (PAS) as the official runtimes. Events, refs and exports use the same `IScriptHost` calls and the same MessagePack encoding.
- **The guest is untrusted.** Every value that comes from the guest is validated by the host. A guest bug or a malicious module can break its own resource, never the server.
- **Small surface.** Anything that can be done through an existing native is done through `invoke`. For example, `TriggerEventInternal` is called through `invoke` instead of a dedicated import.

## Module format

- A core WebAssembly module (not a component) targeting `wasm32-wasip1`, built as a reactor: a Rust `cdylib`.
- The host runs it with Wasmtime. Each resource gets one store with one instance.
- A resource loads its module with `server_script 'name.wasm'` in `fxmanifest.lua`. The runtime claims files ending in `.wasm` (`IScriptFileHandlingRuntime::HandlesFile`).
- In v1 a resource can load **one** `.wasm` file. A second one is rejected with a clear error. Lua and JS scripts in the same resource keep working, because they run in their own runtimes.

### WASI

The host provides a restricted WASI preview 1 context:

| Feature | Behaviour |
|---|---|
| stdout, stderr | Forwarded line by line to the server console on the resource's channel; stderr lines are printed in red. Output is flushed around every import and every call into the guest, and a line longer than 1 MiB is split. |
| stdin | Empty. |
| Clocks, random | Available. |
| Filesystem | No preopened directories: every file operation fails. Resource files are read through natives (`LoadResourceFile`). |
| Arguments, environment | Empty. |
| `proc_exit` | Ends the current call with the error `guest exited with status N`. The instance is then treated like an instance after a trap. |

## Startup

1. The host compiles the module and links the WASI imports and the imports listed below. A module that imports a function the host does not provide fails to instantiate. The error names the missing import.
2. The host instantiates the module. A start function, if any, runs under the same deadline as any other call into the guest. It runs before the host knows the module's memory and outside any guest export: an import that reads or writes guest memory (`invoke`, `ret_read`, `invoke_ref`) returns `ERR_BOUNDS`, `ret_set` returns `ERR_STATE`, and `canonicalize_ref` works.
3. The host checks the required exports and calls `fivers_abi_version`. If it is missing, the error says that the module was not built for the FiveRS ABI and names the version the server supports. If it is incompatible, the error is `the module targets FiveRS ABI X.Y, this server supports A.B`.
4. If the module exports `_initialize`, the host calls it. This runs the WASI reactor constructors; a Rust `cdylib` for `wasm32-wasip1` exports it.
5. The host calls `fivers_main`.

If any step fails, the resource fails to start and the error is printed on the console.

### Versioning

`fivers_abi_version() -> i32` returns `(major << 16) | minor`.

- The host accepts a guest when the major versions are equal and the guest's minor version is less than or equal to the host's.
- A minor version only adds things: new imports, or new optional exports that the host calls only when they are present.
- Any other change is a new major version.

The current version is **1.1**: 1.0 plus the [TCP](#tcp) imports and [`local_offset`](#local_offset). The `fivers` crate reports 1.0 and imports these functions only when the script uses them, so a script that does not runs on every 1.x host, and one that does fails to instantiate on a 1.0 host with an error that names the missing import.

- The host accepts a guest when the major versions are equal and the guest's minor version is less than or equal to the host's.
- A minor version only adds things: new imports, or new optional exports that the host calls only when they are present.
- Any other change is a new major version.

## Types and conventions

- `i32`/`i64` are WebAssembly value types. "Pointer" means a `u32` offset into the guest's linear memory, passed as `i32`.
- A byte span `(ptr, len)` is valid when `ptr + len <= memory_size`. The host computes this in 64 bits, so it cannot overflow. All guest memory access goes through one helper that performs this check. Spans may be empty. An empty span is valid even when `ptr` is 0.
- The host never keeps a pointer into guest memory across a call into the guest. A call into the guest can grow memory and move it.
- Little-endian, as WebAssembly.
- Strings are UTF-8 byte spans, not NUL-terminated. The host adds the terminator when it copies a string.
- Status codes: `0` means success. A negative value is an error, listed in [Errors](#errors).

### Return buffer

Several imports return a byte array whose size the guest cannot know in advance, such as a native's string result, an error message, a canonical ref or a ref call result. The host keeps these bytes in a per-instance **return buffer**:

- the import returns the length;
- the guest allocates space and calls `ret_read` to copy the bytes.

The buffer holds the bytes of the most recent import that produced any. An import that produces bytes replaces them. An import that produces no bytes leaves them untouched.

Bytes going the other way, from a guest export back to the host, use `ret_set`. They belong to the innermost guest call that is still running, so a nested call cannot overwrite the result of an outer one.

## Host imports

All imports are in the module `fivers`.

### `invoke`

```
invoke(hash: i64, args_ptr: i32, nargs: i32, ret_kind: i32, out_ptr: i32) -> i32
```

Calls a native through `fx::ScriptNativeContext`, like `Citizen.InvokeNative` in Lua.

- `hash` is the native hash. Cfx natives use their 32-bit hash, zero-extended.
- `args_ptr` points to `nargs` argument records.
- `ret_kind` is the kind of the primary result.
- On success the host writes the result records to `out_ptr`. On failure it writes nothing, returns a negative status and puts the error message in the return buffer.

#### Argument records

Each record is 16 bytes, aligned to 8:

| Offset | Type | Field |
|---|---|---|
| 0 | `u32` | `tag` |
| 4 | `u32` | `len` |
| 8 | `u64` | `value` |

| `tag` | Name | Meaning | Pushed with |
|---|---|---|---|
| 0 | `INT` | `value` is an `i64`. Booleans are `0`/`1`. A missing value (Lua `nil`) is `0`. | `Push(int64)` |
| 1 | `FLOAT` | The low 32 bits of `value` are an `f32`. | `Push(float)` |
| 2 | `STRING` | `value` is a pointer, `len` the length in bytes. The host copies the bytes into its own scratch storage and adds a NUL. Interior NULs are allowed, as in binary payloads. | `Push(char*, len)`, the same as Lua |
| 3 | `OUT_INT` | Out-param initialised with the low 32 bits of `value`. | `PushMetaPointer(GetPointerField(PointerValueInteger, value))` |
| 4 | `OUT_FLOAT` | Out-param initialised with the `f32` in the low 32 bits of `value`. | `PushMetaPointer(GetPointerField(PointerValueFloat, value))` |
| 5 | `OUT_VECTOR` | Vector3 out-param, initialised to zero. | `PushMetaPointer(GetMetaField(PointerValueVector))` |

Vectors and quaternions passed as arguments become consecutive `FLOAT` records, as in Lua.

Limits come from the invoker:

- at most 32 argument slots;
- at most 15 out-params, because there are 16 return values including the primary one.

The host checks every record before pushing anything, and calls the native only when all of them are valid:

- an unknown tag, more than 32 arguments or more than 15 out-params returns `ERR_ARGS`;
- an argument array, a string or the result records outside guest memory return `ERR_BOUNDS`;
- an unknown `ret_kind` returns `ERR_TYPE`.

The native itself never receives an address derived from guest memory:

- strings are host copies;
- out-params are invoker pointer fields;
- untyped pointer arguments are isolated by the invoker.

#### Result kinds

| `ret_kind` | Name | Invoker metafield | Result record |
|---|---|---|---|
| 0 | `VOID` | none | none, only the out-params |
| 1 | `INT` | `ResultAsInteger` | `i32` |
| 2 | `LONG` | `ResultAsLong` | `i64` |
| 3 | `FLOAT` | `ResultAsFloat` | `f32` |
| 4 | `VECTOR3` | `ResultAsVector` | three `f32` |
| 5 | `STRING` | `ResultAsString` | length; the bytes are in the return buffer |
| 6 | `OBJECT` | `ResultAsObject` | length; the bytes (MessagePack) are in the return buffer |

Booleans are `INT`, and the SDK compares them with zero.

The result kind is checked against the PAS type info:

- **Natives with type info:** the invoker already rejects a `STRING`, `VECTOR3` or `OBJECT` result that does not match the declared type. The host relies on that check.
- **Natives without type info:** the host only allows `VOID`, `INT`, `LONG` and `FLOAT`. Otherwise it returns `ERR_TYPE` without calling the native. A string or vector result of an unknown native would make the host read memory through a pointer returned by the native. The invoker also truncates `LONG` to 32 bits and rejects `OBJECT` here.
- The convar `wasm_allowUntypedResults` (default `false`) lifts the restriction for local debugging only.

#### Result records

The host writes one record for the primary result, when `ret_kind` is not `VOID`, followed by one record per out-param in argument order. The guest must provide room for all of them. Each record is 24 bytes, aligned to 8:

| Offset | Type | Field |
|---|---|---|
| 0 | `u32` | `kind`, the same values as `ret_kind`; out-params use `INT`, `FLOAT` or `VECTOR3` |
| 4 | `u32` | `len`, the byte length for `STRING`/`OBJECT`, otherwise 0 |
| 8 | 16 bytes | payload: `i32`, `i64`, `f32` or `f32[3]` at offset 8 |

A `STRING` result that is a null pointer is reported with `len = 0xFFFFFFFF`, so the SDK can tell `None` from an empty string. Only one result per call can carry bytes, so the return buffer is never ambiguous.

### `ret_read`

```
ret_read(dst_ptr: i32, dst_len: i32) -> i32
```

Copies `min(dst_len, buffer length)` bytes from the return buffer to `dst_ptr` and returns how many it copied. The buffer is not consumed, so it can be read again. If the span is out of bounds it returns `ERR_BOUNDS`; this is the only error that leaves the return buffer untouched and sets no message.

### `ret_set`

```
ret_set(ptr: i32, len: i32) -> i32
```

Sets the bytes returned by the export that is currently running, such as the result or error message of `fivers_call_ref`. The host copies them immediately. Calling it outside an export returns `ERR_STATE`; a span out of bounds returns `ERR_BOUNDS`.

### `canonicalize_ref`

```
canonicalize_ref(ref_idx: i32) -> i32
```

Turns a guest-local ref index into the global ref string through `IScriptHost::CanonicalizeRef(ref_idx, instance_id)`. The string goes in the return buffer, and the import returns its length. If the call fails it returns `ERR_REF`. The guest manages ref indices itself; see [Function refs](#function-refs).

### `invoke_ref`

```
invoke_ref(ref_ptr: i32, ref_len: i32, args_ptr: i32, args_len: i32) -> i32
```

Calls a function reference owned by any runtime through `IScriptHost::InvokeFunctionReference`. The arguments are a MessagePack array. The result, a MessagePack array, goes in the return buffer, and the import returns its length. A span out of bounds returns `ERR_BOUNDS`; a failed call returns `ERR_REF` with the message `Execution of function reference in script host failed: ...`.

### `local_offset`

```
local_offset(utc_seconds: i64) -> i32
```

ABI 1.1. The offset of the server's local time from UTC, in seconds, at `utc_seconds` (seconds since 1970), daylight saving time included, as the C library of the machine gives it: `localtime_s` and `_mkgmtime` on Windows, `tm_gmtoff` on Linux. Times before 1970 or after the year 3000 use those ends. It cannot fail and touches neither guest memory nor the return buffer.

WASI gives the module the time in UTC only. Lua's `os.date` and JS's `Date` use the local time of the server, and so does MySQL for `DATETIME` values: this import lets a script convert as they do.

### TCP

ABI 1.1. A script may open TCP connections to the addresses the server owner lists, and to nothing else:

```cfg
set wasm_allowConnect "127.0.0.1:3306 db.example.com:3306"
```

`wasm_allowConnect` holds `host:port` entries (`[ipv6]:port` for IPv6 addresses), separated by spaces, commas or semicolons. It is empty by default, which allows no connection. The host matches the host name and port of `tcp_connect` against the entries, ignoring case, before resolving the name: a script cannot reach an address through a name the list does not hold. The convar is read at each `tcp_connect`, so a change applies to the next connection.

Connections run on the libuv loop of the server's main thread. Nothing blocks: name resolution, connecting, reading and writing go on in the background, and when a connection connects, receives data, finishes sending or fails, the resource ticks at once, as after `ScheduleResourceTick`, so the script's waiting tasks go on in the same iteration of the loop.

Limits for each resource: 64 connections at a time; 16 MiB received and not yet read for each connection, beyond which the host stops reading from the network until the script reads; 16 MiB queued for sending for each connection. Every connection is closed when the resource stops. `TCP_NODELAY` is set on every connection.

```
tcp_connect(addr_ptr: i32, addr_len: i32) -> i32
```

Starts a connection to the `host:port` string and returns its handle, 1 or more. An address that is not `host:port` returns `ERR_ARGS`; an address not in `wasm_allowConnect` returns `ERR_NATIVE` with `connecting to <address> is not allowed: add it to the convar wasm_allowConnect`, as does a 65th connection. Resolution and connection errors come later, from `tcp_read` and `tcp_write`.

```
tcp_read(handle: i32, dst_ptr: i32, dst_len: i32) -> i32
```

Copies up to `dst_len` received bytes to `dst_ptr` and returns their count. It returns 0 once the peer has closed the connection and every byte was read, and `ERR_WOULD_BLOCK` while there is nothing to read yet. A failed connection returns `ERR_NATIVE` with the error of the system; an unknown handle returns `ERR_ARGS`.

```
tcp_write(handle: i32, src_ptr: i32, src_len: i32) -> i32
```

Queues the bytes for sending and returns `src_len`. It may be called while the connection is still being made. It returns `ERR_WOULD_BLOCK` when 16 MiB are queued already: the script tries again after the next tick. Errors as for `tcp_read`.

```
tcp_close(handle: i32) -> i32
```

Closes the connection and forgets its handle. Bytes still queued are dropped. An unknown handle returns `ERR_ARGS`.

A span out of bounds returns `ERR_BOUNDS` in every TCP import. `ERR_WOULD_BLOCK` leaves the return buffer as it was; the other errors put their message in it.

## Guest exports

| Export | Required | Purpose |
|---|---|---|
| `memory` | yes | Linear memory. |
| `fivers_abi_version() -> i32` | yes | See [Versioning](#versioning). |
| `fivers_alloc(size: i32, align: i32) -> i32` | yes | Allocates guest memory for data sent by the host. Returns 0 on failure. |
| `fivers_free(ptr: i32, size: i32, align: i32)` | yes | Frees memory allocated with `fivers_alloc`. |
| `fivers_main()` | yes | Called once after instantiation. |
| `fivers_on_event(name_ptr, name_len, payload_ptr, payload_len, source_ptr, source_len)` | yes | An event was triggered. All arguments are `i32`. |
| `fivers_on_tick()` | yes | Called on a server tick when the module needs it, as `fivers_next_tick` tells; on every tick when the module does not export `fivers_next_tick`. |
| `fivers_call_ref(ref_idx: i32, args_ptr: i32, args_len: i32) -> i32` | yes | Calls a guest-owned function ref. |
| `fivers_duplicate_ref(ref_idx: i32) -> i32` | yes | Returns a new index for the same function. |
| `fivers_remove_ref(ref_idx: i32)` | yes | Releases a ref index. |
| `_initialize()` | no | WASI reactor constructors. |
| `fivers_native_status() -> i32` | no | Client bridge: the address of the status cell of the typed natives. See [Typed natives](#typed-natives-client). |
| `fivers_next_tick() -> f64` | no | The game time (`GetGameTimer`) of the next tick the module needs: 0 for the next one, infinity when nothing waits for time. The server runtime and the client bridge ask it again after each call into the module, and skip the ticks before it, so an idle module costs no call at all. On the server a connection event ticks the module whatever it answered. |

### Typed natives (client)

The [client bridge](../client/bridge.md) also gives a module the import module `fivers_native`: one function per native, typed, so that a call converts nothing. The server runtime does not provide it, and a module imports only the natives it calls. Each import is named by the native's hash, 16 lowercase hex digits, and its signature:

```text
<hash>:<parameters>><result>      3fef770d40960d5a:ii>V   (GET_ENTITY_COORDS)
```

| Parameter | Wasm | Meaning |
|---|---|---|
| `i` | `i32` | An int, a bool, an entity or a hash. |
| `f` | `f32` | A float. |
| `s` | `i32, i32` | A string as pointer and length; length -1 is nil. |
| `I` | `i32` | An int out-parameter, given its initial value. |
| `F` | `f32` | A float out-parameter, given its initial value. |
| `V` | none | A vector out-parameter. |

| Result | Wasm | Meaning |
|---|---|---|
| `v` | none | No result. |
| `i` | `i32` | An int or a bool. |
| `f` | `f32` | A float. |
| `V` | none | A vector, written to the out area. |
| `s` | `i32` | A string: written at `(dst, cap)`, the last two parameters, when its UTF-8 fits, else to the return buffer. The function returns its length (above `cap` when it is in the return buffer), or -1 for nil. |

A native with out-parameters or a vector result takes the address of its out area after the parameters: the vector result first, then each out-parameter in order, 4 bytes for an int or a float and 12 for a vector. A native that fails returns zero and writes its status to the `i32` at the address that `fivers_native_status` returned, with the message in the return buffer; the module reads the cell and sets it back to 0.

### Data passed to the guest

When the host passes bytes, as for an event, it:

1. allocates one block with `fivers_alloc`;
2. copies all the spans into it;
3. calls the export;
4. frees the block with `fivers_free` after the export returns.

The guest must not keep these pointers after it returns. If `fivers_alloc` returns 0 or a span out of bounds, the call is aborted with an error on the console.

### Events

The runtime implements `IScriptEventRuntime::TriggerEvent`. Every event delivered to the resource reaches `fivers_on_event` with:

- `name`: the event name;
- `payload`: the MessagePack-encoded argument array, unchanged;
- `source`: the source string, such as `net:1`, or empty for local events.

The guest decides which handlers to run, the same way the Lua and JS schedulers do. Handlers are registered with the existing natives (`RegisterResourceAsEventHandler`), so the server only forwards events the resource asked for.

`CancelEvent` and `WasEventCanceled` are natives, called through `invoke`.

### Function refs

The guest keeps its own table of refs: index → closure, with a reference count. To pass a closure to another runtime, as for an export or a callback, the guest:

1. stores it in the table;
2. calls `canonicalize_ref`;
3. encodes the returned string as MessagePack ext type 10 (`EXT_FUNCREF`), the same as Lua and JS.

The host calls `fivers_call_ref` when another runtime calls the ref. The guest:

- decodes the arguments;
- calls the closure;
- encodes the result as a MessagePack array;
- passes it with `ret_set` and returns 0.

On error it passes the error message with `ret_set` and returns a non-zero value. The host prints `SCRIPT ERROR in <resource> (call reference N): <message>` and returns MessagePack `nil` (`0xC0`) to the caller, as Lua does. The caller gets the same `nil` when the guest traps, the instance is not loaded, or the guest returns 0 with an empty result: an empty buffer is not MessagePack, and the other runtimes could not decode it.

`fivers_duplicate_ref` and `fivers_remove_ref` implement `IScriptRefRuntime::DuplicateRef` and `RemoveRef`.

### Exports

Resource exports need nothing beyond refs and events. They use the upstream `__cfx_export_<resource>_<name>` events, which carry a callback ref, exactly as the Lua and JS schedulers do: the guest registers the event and answers it by calling the callback with a ref to its function. The WASM test calls a guest export this way from Lua.

### MessagePack

The encoding is the same as the official runtimes:

| Ext type | Meaning | Payload |
|---|---|---|
| 10 | function ref | canonical ref string |
| 11 | local function ref | canonical ref string |
| 20 | vector2 | 2 × `f32` |
| 21 | vector3 | 3 × `f32` |
| 22 | vector4 | 4 × `f32` |
| 23 | quaternion | 4 × `f32` |

The components are little-endian `f32` in the order x, y, z, w. A Lua `quat(w, x, y, z)` is therefore sent as x, y, z, w. The SDK test sends vectors and a quaternion from Lua to Rust and back.

## Calls into the guest

- **Re-entrancy.** A native called through `invoke` can deliver an event synchronously, for example `TriggerEvent` with a local handler. The host then calls `fivers_on_event` while the guest is still inside `invoke`. The guest must be re-entrant: the SDK never holds a borrow across a host call. The host supports up to 16 nested calls. A deeper call is not made: the host prints `nested guest calls exceed the limit of 16` and treats it as a failed call into the guest, so the guest code that is already running continues.
- **Timeout.** Every call from the host into the guest has a deadline, enforced with Wasmtime epoch interruption. The deadline is set by the convar `wasm_callTimeoutMs`, default 5000, and is checked every 10 ms. One deadline covers the outermost call and every call nested inside it. When it expires, the call traps with `the call took longer than wasm_callTimeoutMs (N ms) and was stopped`. An infinite loop therefore produces an error instead of hanging the server, which is the main difference from Lua.
- **Memory limit.** Linear memory is limited by the convar `wasm_maxMemoryMb`, default 512. Growth beyond the limit fails inside the guest, like an allocation failure (`memory.grow` returns -1).
- **Other store limits.** A module may define one linear memory and at most 8 tables, and each table may hold at most `wasm_maxTableElements` elements (convar, default 100000). A table that grows past the limit fails like a memory (`table.grow` returns -1). A module that starts above any limit is not loaded: the host prints `Error loading script <file> in resource <name>: instantiating the module: ...`.
- **Compiled module cache.** Compiling a module with Cranelift takes time, so the host keeps compiled modules in memory until the server exits, keyed by the SHA-256 of the `.wasm` file. A resource that restarts with the same file, or another resource with the same file, starts without compiling it. Each resource holds the module of its last start; a module that no resource holds any more is freed. The convar `wasm_cache` (default `true`) turns the cache off. With `developer 1` the host prints for each module whether it was compiled or reused. Compiled modules are never written to or read from disk, because loading one runs its machine code outside the sandbox ([security](../server/security.md#compiled-modules)). The first start of each resource after the server starts therefore compiles its module.
- **Setting the convars.** The host reads `wasm_callTimeoutMs`, `wasm_maxMemoryMb`, `wasm_maxTableElements`, `wasm_allowUntypedResults` and `wasm_cache` from the global console context, as the Mono runtime does with its own convars. A `set` line in the server config reaches them, because FXServer copies the config's `set` lines there when it starts. A `set` typed in the server console later, or a `SetConvar` from a script, changes only the server's own context and has no effect on the host. To change one of them, edit the config and restart the server.
- **Stopping a resource.** Stopping a resource destroys its instance, its store and its linear memory; only its compiled module is kept, and starting it again instantiates the module in a new store. A function ref that points into a stopped instance can no longer be called: the call fails with `Execution of function reference in script host failed`. The console command `wasm_stats` prints how many WASM runtimes and stores are alive and how many compiled modules are kept. The tests use it to check that a resource stopped and started 20 times gives back its runtime and its store every time and adds no module.
- **Traps.** A trap, such as a panic, out-of-bounds access, timeout or `unreachable`, ends the current call. The host prints `SCRIPT ERROR in <resource> (<export>): <message>` with the guest backtrace. The instance is kept, as Lua keeps running after an error in a handler, and later calls work. The host does not restore anything: the stack pointer, the heap and the guest's own panic state stay as the failed call left them, so guest state touched by that call may be inconsistent. Restarting the resource restores a clean state.
- **Panics in the SDK.** Scripts are built with `panic = "abort"`, so a panic is a trap of the innermost call from the host into the script. The SDK prints `SCRIPT ERROR: panicked at <file>:<line>: <message>`, the host prints the trap with the backtrace, and the calls further out go on. The async tasks that the trapped call was polling end: awaiting their `JoinHandle` gives `None`, as for an aborted task. Other tasks keep running.
- **Tooling.** The host implements the interfaces that server tooling uses with Lua and JS:
  - *Stack traces.* A stack trace that crosses the script, such as one from `FORMAT_STACK_TRACE` in Lua, holds one entry for each call from the host into the script that is still running. The entry is the innermost guest frame of that call: its name comes from the name section of the module (crate hashes removed), the file is `@<resource>/<file>` and the line is the offset of the frame in the module. A guest that calls one of its own `fivers_*` exports as an ordinary function can make the host count calls wrongly, so its entries may show the wrong frame.
  - *Profiler.* With `profiler resource <name> <frames>`, each call into the script is a scope named `<export> (<event>)`, for example `fivers_on_event (playerJoining)`, or the export alone when there is no event.
  - *Memory information.* The memory a resource reports, as in `resmon`, is the size of its linear memory. `wasm_stats` prints it for each WASM resource as `wasm_stats: <resource> memory=<bytes>`.
  - *Warnings.* A warning that a native reports for the script, such as `PRINT_STRUCTURED_TRACE` with invalid JSON, is printed in the channel of the script as `[<channel>] <message>`.
- **Host safety.** No guest action can corrupt host memory or crash the server:
  - every span is bounds-checked;
  - natives only receive host copies or invoker buffers;
  - exceptions thrown by the invoker or by a native are caught inside the import and returned as status codes.

## Errors

| Code | Name | Meaning |
|---|---|---|
| 0 | `OK` | Success. |
| -1 | `ERR_NATIVE` | The native or the invoker reported an error, or threw. The message is `native <hash>: <text>`, for example `Argument at index 0 was null.` |
| -2 | `ERR_BOUNDS` | A span is outside guest memory. |
| -3 | `ERR_ARGS` | Invalid argument records: unknown tag, too many arguments or too many out-params. |
| -4 | `ERR_TYPE` | Unknown result kind, or a result kind not allowed for this native. |
| -5 | `ERR_STATE` | Import called in the wrong context. |
| -6 | `ERR_REF` | `CanonicalizeRef` or `InvokeFunctionReference` failed. |
| -7 | `ERR_WOULD_BLOCK` | ABI 1.1. A TCP read has no data yet, or a TCP write has too much queued: try again after the next tick. |

For every negative status, the return buffer holds a UTF-8 error message. The exceptions are `ERR_BOUNDS` from `ret_read` and `ERR_WOULD_BLOCK`, which leave the buffer as it was.

An unknown native hash is not an error. As in Lua and JS, the call does nothing and every result is zero.
