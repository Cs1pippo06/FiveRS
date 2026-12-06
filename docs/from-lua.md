---
title: From Lua to Rust
---

# From Lua to Rust

This page puts each Lua construct next to its Rust form, then explains what works differently. The same script in both languages:

```lua
-- server.lua
local visits = 0

RegisterNetEvent('shop:enter', function()
    local src = source
    visits = visits + 1
    TriggerClientEvent('chat:addMessage', src, { args = { 'shop', 'Welcome, visitor ' .. visits } })
end)

exports('visits', function()
    return visits
end)

RegisterCommand('shop_reset', function(src, args)
    visits = 0
end, true)
```

```rust
// src/lib.rs
use std::cell::Cell;

use fivers::prelude::*;
use serde::Serialize;

thread_local! {
    static VISITS: Cell<u32> = const { Cell::new(0) };
}

#[derive(Serialize)]
struct ChatMessage {
    args: [String; 2],
}

#[fivers::net_event("shop:enter")]
fn enter() -> Result<()> {
    let Some(player) = events::source().player() else {
        return Ok(());
    };
    let visits = VISITS.with(|v| {
        v.set(v.get() + 1);
        v.get()
    });
    let message = ChatMessage {
        args: ["shop".into(), format!("Welcome, visitor {visits}")],
    };
    events::trigger_client_event("chat:addMessage", player, &message)
}

#[fivers::export]
fn visits() -> u32 {
    VISITS.with(Cell::get)
}

#[fivers::command("shop_reset", restricted = true)]
fn reset() {
    VISITS.with(|v| v.set(0));
}
```

## Equivalences

### Script structure

| Lua | Rust |
|---|---|
| code at the top of the file | `#[fivers::main] fn main()` |
| a global or file-level `local` | a `thread_local!` (see [State](#state)) |
| `fxmanifest.lua` with `server_script 'server.lua'` | written by `cargo fivers build`, with `server_script 'script.wasm'` |
| `print(...)` | `println!(...)` |

### Events

| Lua | Rust |
|---|---|
| `AddEventHandler('name', fn)` | `#[fivers::event("name")]`, `events::on("name", f)` |
| `RegisterNetEvent('name', fn)` | `#[fivers::net_event("name")]`, `events::on_net("name", f)` |
| `RemoveEventHandler(h)` | `handler.remove()` |
| `TriggerEvent('name', a, b)` | `events::trigger_event("name", &(a, b))?` |
| `TriggerClientEvent('name', id, a)` | `events::trigger_client_event("name", id, &a)?` |
| `TriggerLatentClientEvent('name', id, bps, a)` | `events::trigger_latent_client_event("name", id, bps, &a)?` |
| `source` | `events::source()` |
| `CancelEvent()` | `events::cancel_event()` |
| `WasEventCanceled()` | `events::was_event_canceled()` |

### Exports and functions

| Lua | Rust |
|---|---|
| `exports('name', fn)` | `#[fivers::export]`, `exports::export("name", f)` |
| `exports.res:name(a)` | `exports::call_export("res", "name", &(a,))?` |
| `local a, b = exports.res:name()` | `let (a, b) = exports::call_export_multi("res", "name", &())?` |
| `Citizen.Await(exports.res:name())` | `exports::call_export_async("res", "name", &()).await?` |
| a function received as an argument | `FuncRef`: `f.call(&args)?` |
| a function passed to another resource | `Callback::new(f)` |

### Commands

| Lua | Rust |
|---|---|
| `RegisterCommand('name', fn, restricted)` | `#[fivers::command("name", restricted = true)]` |
| `function(source, args, raw)` | `fn(source: i32, args: Vec<String>, raw: String)` |
| `ExecuteCommand('line')` | `commands::execute_command("line")?` |

### Threads and time

| Lua | Rust |
|---|---|
| `CreateThread(fn)` | `spawn(async { ... })` |
| `Wait(ms)` | `wait(ms).await` |
| `Wait(0)` | `next_tick().await` |
| `SetTimeout(ms, fn)` | `set_timeout(ms, f)` |
| `GetGameTimer()` | `executor::now()` |
| `promise.new()`, `Citizen.Await(p)` | an `async` block and `.await` |

### Natives and data

| Lua | Rust |
|---|---|
| `GetPlayerName(id)` | `natives::get_player_name(id)`, or `fivers::raw::GetPlayerName(id)` |
| a native that may fail | `natives::try_...` returns `Result` |
| `GetHashKey('adder')`, `` `adder` `` | `joaat("adder")` |
| `vector3(x, y, z)` | `vector3(x, y, z)` |
| `GlobalState.key = v` | `StateBag::global().set("key", v)?` |
| `Player(id).state.key` | `Player::new(id).state().get::<T>("key")?` |
| `AddStateBagChangeHandler(key, bag, fn)` | `state::on_change(key, bag, f)?` |
| `json.encode(t)`, `json.decode(s)` | `serde_json::to_string(&t)`, `serde_json::from_str(&s)` |
| `SetResourceKvp(k, v)` | `natives::set_resource_kvp(k, v)` |

## What works differently

### Types instead of `nil` checks

A Lua handler receives whatever the caller sent and checks it by hand. A Rust handler declares what it expects, and the SDK decodes it:

```rust
#[fivers::net_event("shop:buy")]
fn buy(item: String, count: u32, note: Option<String>) {
    // `item` is a string and `count` a non-negative integer here.
}
```

A missing argument is `nil`, so only an `Option` parameter accepts it. An argument of the wrong type fails the call with an error that names it, `argument 2: ...`, instead of a `nil` that breaks something later.

### Errors are values

Where Lua raises an error, the SDK returns a `Result`. `?` passes the error up, and a handler that returns `Result` reports it as a script error, exactly where Lua would. Natives have a plain form that panics like Lua, and a `try_` form that returns the error.

### State

Lua keeps state in globals and upvalues. In Rust, state that handlers share lives in a `thread_local!`, with `Cell` for plain values and `RefCell` for the others:

```rust
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static CARTS: RefCell<HashMap<i32, Vec<String>>> = RefCell::new(HashMap::new());
}

fn add_to_cart(player: i32, item: String) {
    CARTS.with(|carts| carts.borrow_mut().entry(player).or_default().push(item));
}
```

A script runs on one thread, as a Lua script does, so `thread_local!` is the whole script's state and needs no locks.

### Tables become types

A Lua table is an array, a map and an object at once. In Rust it becomes the type it is used as: a `Vec`, a `HashMap`, or a struct with named fields. Data from other resources decodes into it with `serde`; see [Data types](scripting/data-types.md).

### Asynchronous code

`Wait` in Lua blocks a thread; `wait(ms).await` in Rust suspends a task. A handler that waits must be `async`, and so must the functions it awaits. A loop that never awaits holds the server, as in Lua, but the runtime stops it after [`wasm_callTimeoutMs`](server/configuration.md#convars) instead of freezing.

### Compiling

A Lua script runs as it is; a Rust script is compiled with `cargo fivers build` and the resource restarted. The compiler checks types, names and missing cases before the script reaches the server.

## A strategy for porting

1. Keep the resource's events and exports as they are: other resources call them by name and do not notice the language change.
2. Port the logic first, as plain Rust functions with tests.
3. Then add the handlers, with the macros, around that logic.
4. Lua client scripts stay in the resource: see [Resources and fxmanifest](scripting/resources.md#lua-and-js-next-to-the-module).
