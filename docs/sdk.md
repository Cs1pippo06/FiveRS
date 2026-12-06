# Writing scripts with the SDK

A FiveRS script is a Rust crate compiled to WebAssembly. The `fivers` crate (`sdk/fivers`) gives it what the Lua runtime gives a Lua script: events, exports, commands, function references, natives, state bags and timers. The semantics are the same as in Lua, so a Rust resource works with Lua, JS and C# resources: it can trigger their events, call their exports and be called by them.

This page is a tour of the SDK. The API reference is in the crate documentation: `cargo doc -p fivers --open`. The ABI between the script and the host is in [`abi.md`](abi.md); a script does not need it.

## Getting started

`cargo-fivers` (`tools/cargo-fivers`) creates and builds scripts. Install it with Cargo:

```sh
cargo install --git https://github.com/Cs1pippo06/FiveRS cargo-fivers
```

or `cargo install --path tools/cargo-fivers` from a checkout of this repository. The scripts run on a server that has the FiveRS runtime installed: see [Installing on a server](server.md).

Create a script:

```sh
cargo fivers new my_script
```

The crate depends on `fivers` from the FiveRS repository. With `--sdk-path <dir>` it uses a local checkout instead (the checkout or its `sdk/fivers` folder). `--name` sets the package name when it differs from the folder name.

The new crate is a `cdylib` with a release profile made for WebAssembly: `opt-level = "s"`, LTO, `panic = "abort"`, and only the debug info stripped, so backtraces keep function names. Its `src/lib.rs`:

```rust
use fivers::natives::server as natives;

#[fivers::main]
fn main() {
    let resource = natives::get_current_resource_name().unwrap_or_default();
    println!("{resource} started");
}

/// From Lua: `TriggerEvent('my_script:hello', 'world')`.
#[fivers::event("my_script:hello")]
fn hello(who: String) {
    println!("hello {who}");
}
```

Build it:

```sh
cargo fivers build
```

The script is compiled in release mode for `wasm32-wasip1`, and the resource is written to `<target dir>/fivers/<resource>/`: the module `script.wasm` and an `fxmanifest.lua`. The manifest is generated from the package name, version and description, unless the crate has its own `fxmanifest.lua`, which is then copied. Copy the folder into the server's resources and `ensure` it like any resource.

Options: `-p <package>` in a workspace, `--manifest-path <Cargo.toml>`, `--out <dir>` for another output folder, `--debug` for a debug build, and anything after `--` goes to `cargo build`. The resource name is the package name; `resource = "name"` under `[package.metadata.fivers]` in `Cargo.toml` overrides it.

`cargo-fivers` is a normal binary too: `cargo-fivers build` works where `cargo fivers build` does.

### The prelude

```rust
use fivers::prelude::*;
```

brings in the modules used most (`commands`, `events`, `executor`, `exports`, `state`), the functions `wait`, `next_tick`, `spawn`, `spawn_now`, `set_timeout`, `joaat`, `vector2`, `vector3`, `vector4` and `quat`, and the types `Callback`, `FuncRef`, `EventHandler`, `Source`, `JoinHandle`, `Value`, `Ret`, `Error`, `Result`, the vectors and `Quaternion`, `Entity`, `Ped`, `Vehicle`, `Object`, `Player` and `StateBag`.

### Features

`fivers` has three default features: `server` (the server natives, entities, players and state bags), `macros` (the attribute macros) and `log` (the console logger, see [Logging](#logging)).

## Attribute macros

The macros register a function when the script starts, before `main` runs.

| Macro | Lua equivalent |
|-------|----------------|
| `#[fivers::main]` | the body of the script |
| `#[fivers::event("name")]` | `AddEventHandler('name', fn)` |
| `#[fivers::net_event("name")]` | `RegisterNetEvent('name', fn)` |
| `#[fivers::export]`, `#[fivers::export("name")]` | `exports('name', fn)`; the default name is the function's |
| `#[fivers::command("name")]`, `#[fivers::command("name", restricted = true)]` | `RegisterCommand('name', fn, restricted)` |

Every one of them accepts an `async fn` (see [Async tasks](#async-tasks)). `main` may return `()` or a `Result`; an error is printed as a script error.

```rust
use fivers::prelude::*;

#[fivers::main]
async fn main() -> Result<()> {
    wait(1000).await;
    println!("one second after the start");
    Ok(())
}

#[fivers::net_event("shop:buy")]
fn buy(item: String, count: u32) {
    println!("{:?} buys {count} {item}", events::source());
}

#[fivers::export]
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[fivers::command("heal", restricted = true)]
fn heal(source: i32, args: Vec<String>) {
    println!("{source} heals {args:?}");
}
```

A command handler takes up to three parameters, in this order, as in Lua: the source (`0` for the server console), the arguments split on spaces, and the raw command line. A restricted command needs the ace `command.<name>`.

## Handlers and return values

A handler is any function or closure with up to 12 parameters. Each parameter is decoded from the MessagePack arguments with serde, so it can be a number, `bool`, `String`, `Vec`, `HashMap`, a vector, `Value`, `FuncRef` or any type that implements `Deserialize`. Lua's rules apply: a missing argument is `nil`, so an `Option` parameter gets `None`, and extra arguments are ignored.

What a handler returns goes back to the caller (an export, a function reference):

- `()` returns nothing.
- A number, `bool`, `String`, `&'static str`, `Value`, a vector or `Quaternion` returns one value.
- `Vec`, `Option`, `HashMap` and `BTreeMap` return one value, a Lua table or `nil`.
- A tuple of 2 to 8 items returns several values, like `return a, b` in Lua.
- `Ret(x)` returns any serializable value as one value.
- `Result<T, E>` returns `T`, or fails with the text of `E` (any `Display`). The caller sees the error as it would see a Lua error, and the console prints `SCRIPT ERROR: ...`.

A panic ends the current call with a script error, `SCRIPT ERROR: panicked at <file>:<line>: <message>`, followed by the host's backtrace. The script keeps running and later calls work, as in Lua after an error. Since a panic stops the call where it is, state that the call was changing may be left half done; prefer returning an `Err`.

## Events

```rust
use fivers::prelude::*;

let handler = events::on("my:event", |name: String, count: u32| {
    println!("{name} {count}");
});

events::trigger_event("my:event", &("hello", 3))?;
handler.remove();
```

- `events::on(name, handler)` and `events::on_async` are `AddEventHandler`. They return an `EventHandler` with `name()` and `remove()`; `events::remove_event_handler(&handler)` does the same.
- `events::register_net_event(name)` allows clients to trigger an event. `events::on_net` and `events::on_net_async` register it and add the handler at once. An event that clients trigger without it is refused with `event NAME was not safe for net`, as in Lua.
- `events::trigger_event(name, &args)` triggers an event in every resource. `args` is a tuple for several arguments, or one value. The handlers of this script have run when it returns.
- `events::trigger_client_event(name, target, &args)` sends an event to a client: `target` is a player id, or `-1` for every player. `events::trigger_latent_client_event(name, target, bps, &args)` sends it in the background.
- `events::cancel_event()` and `events::was_event_canceled()` are `CancelEvent` and `WasEventCanceled`.
- `events::source()` is `source` in Lua: `Source::Player(id)` for an event from a client, `Source::None` for an event from the server, `Source::Other(text)` for anything else. `source().player()` gives the id, `is_remote()` tells whether the event came from a client.
- `events::handler_count(name)` counts this script's handlers for an event.

## Exports

```rust
use fivers::prelude::*;

exports::export("greet", |name: String| format!("hello {name}"));

let sum: i32 = exports::call_export("other_resource", "add", &(2, 3))?;
```

- `exports::export(name, handler)` and `exports::export_async` are `exports('name', fn)`. The `#[fivers::export]` macro does the same for a function.
- `exports::call_export::<A, R>(resource, name, &args)` calls an export and decodes its first return value; `call_export_multi` decodes all of them into a tuple; `call_export_async` awaits an async export, such as a Lua export that uses `Citizen.Await`.
- `exports::get_export(resource, name)` gives the export as a `FuncRef`, to call it several times.

Exports use the same `__cfx_export_<resource>_<name>` protocol as Lua and JS (`exports::export_event_name` builds the name), so an export of a Rust resource is called from Lua as `exports.my_script:greet('Bob')`, and a Lua export is called from Rust as above. A failed export gives an `Error::Export` that names the export and the resource.

## Commands

- `commands::register_command(name, restricted, handler)` and `register_command_async` are `RegisterCommand`. The handler takes the source, the arguments and the raw line, as with the macro.
- `commands::execute_command(line)` is `ExecuteCommand`.

## Async tasks

The script has a small executor driven by the server ticks, like Lua threads and `Citizen.Wait`.

```rust
use fivers::prelude::*;

let task = spawn(async {
    loop {
        wait(5000).await;
        println!("every five seconds");
    }
});

set_timeout(1000, || println!("one second later"));
task.abort();
```

- `spawn(future)` starts a task at the next tick, like `CreateThread`; `spawn_now(future)` runs it at once until its first `await`.
- `wait(ms).await` is `Citizen.Wait(ms)`; `next_tick().await` is `Citizen.Wait(0)`.
- `set_timeout(ms, f)` is `SetTimeout`.
- A `JoinHandle` can be awaited for the task's result (`None` if the task was aborted or panicked), checked with `is_finished()` and stopped with `abort()`.
- `executor::now()` is the game time in milliseconds, `executor::task_count()` the number of live tasks.

Async handlers (`#[fivers::event]` on an `async fn`, `events::on_async`, `exports::export_async` and the others) run at once until they first wait, then go on as tasks. When an async export or callback finishes without waiting, the caller gets its result directly. Otherwise the caller gets the `__cfx_async_retval` object of the Lua scheduler and receives the result when the task ends, so `Citizen.Await` in Lua and `await` in JS wait for it.

## Function references

Lua and JS pass functions across resources as references. In Rust:

- `FuncRef` is a function of another script, received as an argument or from `get_export`. `call::<A, R>(&args)` decodes the first return value, `call_multi` all of them into a tuple, `invoke(&args)` ignores them, and `call_async(&args).await` waits for an async function. `FuncRef::from_ref_string` rebuilds one from its reference string.
- `Callback` is a function of this script that others can call: `Callback::new(handler)`, `Callback::new_async(handler)`, or `Callback::raw` for MessagePack bytes in and out. Pass it as an argument like any value; Lua receives a function. It stays alive while the `Callback` or a copy held by the host exists; `is_live()` tells whether it can still be called, `release_if_unused()` drops it when nobody holds it.

```rust
#[fivers::event("my:ask")]
async fn ask(reply: FuncRef) -> fivers::Result<()> {
    fivers::wait(50).await;
    reply.invoke(&("done",))
}
```

A reference to a resource that has stopped fails with a clean error.

## Natives

Three levels, from the most idiomatic to the lowest:

### `fivers::natives::server`

Every server native as a snake_case function, generated from the official native declarations:

```rust
use fivers::natives::server as natives;

let name = natives::get_player_name(1);                  // Option<String>
let ped = natives::get_player_ped(1);
let coords = natives::get_entity_coords(ped);            // Vector3
let health = natives::try_get_entity_health(ped)?;       // Result<i32>
```

Each native has two forms: the plain one panics when the call fails, the `try_` one returns a `Result`. The types follow the Lua wrappers:

- String parameters take text, a number (`0` is sent as `nil`, as in Lua) or `None`.
- Hash parameters take a number or a name, hashed like `GetHashKey`.
- Entity parameters take a handle or one of the [entity types](#entities-and-players).
- Function parameters take a `Callback` or a `FuncRef`.
- Natives with pointer parameters return a tuple: the result first, then the values written through the pointers. When the only pointer is a last `int*` or `float*`, its initial value is a parameter.
- Natives that take or return objects use serde.

### `fivers::raw`

The same natives under their Lua names, for code ported from Lua: `fivers::raw::GetPlayerPed(source)`.

### `fivers::native::NativeCall`

For a native that has no wrapper, by hash:

```rust
use fivers::native::{NativeCall, ResultKind};

let mut call = NativeCall::new();
call.str("sv_hostname").str("default");
let name = call.invoke(0x6ccd2564, ResultKind::String)?.string();
```

Arguments are added with `int`, `bool`, `float`, `vector3`, `str`, `str_opt`, `bytes`, and pointers with `out_int`, `out_float`, `out_vector`. The `ResultKind` (`Void`, `Int`, `Long`, `Float`, `Vector3`, `String`, `Object`) tells how to read the result; the results are read with `int(i)`, `long`, `float`, `bool`, `vector3`, `string()`, `bytes()` and `object::<T>()`.

In every case the host checks the call against the native's declaration, as for Lua and JS: the script never chooses how the host reads memory.

## Entities and players

`Entity`, `Ped`, `Vehicle` and `Object` are typed handles with the common natives as methods. They need OneSync.

```rust
use fivers::prelude::*;

let car = Vehicle::create("adder", "automobile", vector3(0.0, 0.0, 72.0), 90.0)?
    .ok_or(Error::Native("no vehicle".into()))?;
car.set_plate("FIVERS")?;
let ped = Player::new(1).ped()?;
```

- Every entity type: `from_net_id`, `from_state_bag`, `exists`, `kind`, `coords`, `set_coords`, `heading`, `set_heading`, `rotation`, `velocity`, `set_velocity`, `model`, `health`, `max_health`, `routing_bucket`, `set_routing_bucket`, `freeze`, `attached_to`, `net_id`, `owner`, `state`, `delete`, and `as_ped`, `as_vehicle`, `as_object` to narrow an `Entity`.
- `Ped::create(ped_type, model, coords, heading)`, plus `vehicle`, `is_in_any_vehicle`, `put_into`, `is_player`, `armour`, `set_armour`.
- `Vehicle::create(model, kind, coords, heading)`, where `kind` is `automobile`, `bike`, `boat`, `heli`, `plane`, `submarine`, `trailer` or `train`, plus `ped_in_seat`, `vehicle_type`, `plate`, `set_plate`, `door_lock_status`, `set_doors_locked`, `engine_health`, `body_health`, `colours`.
- `Object::create(model, coords, door)`.

`Player` is a player by server id: `Player::new(id)`, `Player::from_source(&events::source())`, `Player::all()`, `Player::from_state_bag(name)`. Its methods: `exists`, `name`, `ped`, `identifiers`, `identifier(kind)` (such as `"license"`), `tokens`, `endpoint`, `ping`, `last_msg`, `routing_bucket`, `set_routing_bucket`, `is_ace_allowed`, `drop(reason)` and `state()`.

## State bags

```rust
use fivers::prelude::*;

let global = StateBag::global();
global.set("weather", "RAIN")?;
let weather: Option<String> = global.get("weather")?;

Player::new(1).state().set_replicated("job", "police", true)?;
```

`StateBag::global()` is `GlobalState`, `StateBag::player(id)` is `Player(id).state`, `StateBag::entity(entity)` is `Entity(entity).state`, and `StateBag::new(name)` is any bag by name. A bag has `get::<T>`, `set`, `set_replicated`, `remove`, `has` and `keys`.

`bag.on_change(key, handler)` and `state::on_change(key, bag, handler)` are `AddStateBagChangeHandler`; `None` matches any key or bag. The handler receives the bag name, the key, the new value, the source (`0` for the server) and whether the change is replicated, and runs before the value is stored, as in Lua. A change made by this script reaches the handlers at a later tick. The returned `ChangeHandler` has `remove()`.

## KVP

The resource KVP natives are in `natives::server` (`set_resource_kvp`, `set_resource_kvp_int`, `get_resource_kvp_string`, `get_resource_kvp_int`, `delete_resource_kvp` and the others). `fivers::kvp::keys(prefix)` lists the keys with a prefix, in place of the `StartFindKvp` loop.

## Data types and MessagePack

Everything that crosses resources is MessagePack, as in Lua and JS.

- `Vector2`, `Vector3`, `Vector4` and `Quaternion` (`fivers::types`) use the same MessagePack extension types as Lua (20 to 23), so a `vector3` from Lua arrives as a `Vector3` and the other way round. When decoding they also accept a table: an array `{x, y, z}` or a map with the fields. They have the usual arithmetic.
- `Value` holds any MessagePack value, for arguments whose type is not known in advance.
- `fivers::msgpack` has `pack`, `unpack`, `pack_args` (arguments as the runtimes send them), `to_value` and `from_value`.
- `joaat(name)` is `GetHashKey`, computed in the script.

## Logging

The SDK installs a logger for the [`log`](https://docs.rs/log) crate before `main`. It prints on the resource's console channel:

```rust
fivers::log::info!("shop opened");   // [INFO  my_script] shop opened
```

The level is `Info` by default; `fivers::logger::set_level(fivers::log::LevelFilter::Debug)` changes it. To use another logger, turn off the `log` feature. `println!` and `eprintln!` also print to the console on the resource's channel, one line at a time; `eprintln!` lines are red.

## Errors

The SDK's functions return `fivers::Result<T>`. `fivers::Error` has a variant per cause: `Native` (a native failed), `Abi` (the host refused a call; off wasm, every call to the host), `Encode` and `Decode` (MessagePack), `Ref` (a function reference failed) and `Export` (an export failed). `Error` implements `std::error::Error` and `Display`, so a handler or `main` can return `fivers::Result<T>` and use `?`: the error text is what the console and the caller see.

## Unit tests

A script's unit tests run on the build machine with `cargo test`, where there is no server. `fivers::start_for_tests()` starts the script as the host would: the functions of the macros are registered and `main` runs, once per test thread. Events, exports and function references then work inside the script; natives fail with `Error::Abi`. `executor::set_test_clock(ms)` and `executor::run_test_tick()` move time forward and run the tasks that are due.

```rust
#[cfg(test)]
mod tests {
    use fivers::prelude::*;

    #[test]
    fn hello_is_registered() {
        fivers::start_for_tests();
        assert_eq!(events::handler_count("my_script:hello"), 1);
    }
}
```
