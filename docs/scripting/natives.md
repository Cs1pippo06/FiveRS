---
title: Calling natives
---

# Calling natives

Every server native is a Rust function, generated from the same declarations as the Lua, JS and C# wrappers. The [natives reference](../natives/index.md) lists them all, by subject.

## `fivers::natives::server`

```rust
use fivers::natives::server as natives;

let name = natives::get_player_name(1);              // Option<String>
let ped = natives::get_player_ped(1);
let coords = natives::get_entity_coords(ped);        // Vector3
let health = natives::try_get_entity_health(ped)?;   // Result<i32>
```

Each native has two forms:

- the plain one, `get_entity_health`, panics when the native fails, as Lua raises an error;
- the `try_` one, `try_get_entity_health`, returns a `Result`, to handle the failure.

The names are the native names in snake_case; the Lua name of each function is a search alias of the API documentation, so searching for `GetEntityHealth` finds it.

## `fivers::natives::client`

[Client scripts](../client/bridge.md) have the natives of the game client in `fivers::natives::client`, with the `client` feature of the crate: the 7,087 natives that a Lua client script has, with the same rules as the server natives below.

```rust
use fivers::natives::client as natives;

let ped = natives::player_ped_id();
let coords = natives::get_entity_coords(ped, true);  // Vector3
let (found, ground) = natives::get_ground_z_for_3d_coord(coords.x, coords.y, coords.z, false);
```

The client and server sets share many names with different natives behind them, such as `get_entity_coords`: import the module of the side the script runs on.

## How parameters and results map

The parameters and results are those of the Lua functions:

- **Strings** take text, a number, or `None`. As in Lua, the number `0` is sent as `nil`; a player id is often passed this way.
- **Hashes** take a number or a name, hashed like `GetHashKey`: `natives::get_hash_key("adder")` and passing `"adder"` directly give the same hash.
- **Entities** take a handle or one of the [entity types](entities-and-players.md).
- **Functions** take a `Callback` or a `FuncRef`.
- **Pointers.** A native that writes through pointers returns a tuple: the result first, then the values written. When the only pointer is a last `int*` or `float*`, its initial value is a parameter.
- **Objects.** Natives that take or return objects, such as JSON-like data, use `serde`.

## `fivers::raw`

The same functions under their Lua names, for code ported from Lua:

```rust
use fivers::raw::*;

let source = 1;
let ped = GetPlayerPed(source);
let coords = GetEntityCoords(ped);
```

## Natives by hash

For a native that has no wrapper, `NativeCall` calls it by hash:

```rust
use fivers::native::{NativeCall, ResultKind};

let mut call = NativeCall::new();
call.str("sv_hostname").str("default");
let name = call.invoke(0x6ccd2564, ResultKind::String)?.string();
```

Arguments are added with `int`, `bool`, `float`, `vector3`, `str`, `str_opt` and `bytes`, and pointers with `out_int`, `out_float` and `out_vector`. The `ResultKind` (`Void`, `Int`, `Long`, `Float`, `Vector3`, `String`, `Object`) says how to read the result, and the results are read with `int(i)`, `long`, `float`, `bool`, `vector3`, `string()`, `bytes()` and `object::<T>()`.

In every case the runtime checks the call against the native's declaration, as for Lua and JS: a script cannot make the server read memory it should not. A native that FXServer has no declaration for can only return numbers.

## Unknown natives

As in Lua and JS, calling a hash that no native has is not an error: the call does nothing and every result is zero.
