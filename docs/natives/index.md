---
title: Natives
sidebar_position: 1
---

# Natives

Every native of the `server` API set, 385 in all, is a function of `fivers::natives::server`, generated from the official native declarations: the same natives, in the same selection, as the Lua, JS and C# runtimes.

Each native has two functions. The plain one, such as `get_player_name`, panics when the native fails, as Lua raises an error; the `try_` one, such as `try_get_player_name`, returns a `Result` instead. Under its Lua name, the same function is in `fivers::raw`: `fivers::raw::GetPlayerName`.

The parameters and results are those of the Lua functions:

| Parameter or result | In Rust |
|---|---|
| `char*` | `impl StrArg`: text, `None`, or a number (`0` is sent as `nil`, as in Lua) |
| `Hash` | `impl HashArg`: a number, or a name hashed like `GetHashKey` |
| `Entity`, `Ped`, `Vehicle`, `Object` | `impl EntityArg`: a handle, or one of the entity types |
| `func` | `impl FuncArg`: a `Callback` or a `FuncRef` |
| `BOOL` | `bool` |
| `Vector3` | `Vector3` |
| `object` | any `serde` type |
| pointers | returned with the result, in a tuple |

The description of each native is in the official documentation, linked from its entry.

| Category | Natives |
|---|---|
| [Blips](blips.md) | 7 |
| [Convars](convars.md) | 9 |
| [Entities](entities.md) | 44 |
| [Events](events.md) | 5 |
| [KVP](kvp.md) | 15 |
| [Objects](objects.md) | 3 |
| [Peds](peds.md) | 52 |
| [Players](players.md) | 60 |
| [Resources](resources.md) | 18 |
| [Server](server.md) | 66 |
| [State bags](state-bags.md) | 9 |
| [Vehicles](vehicles.md) | 97 |
