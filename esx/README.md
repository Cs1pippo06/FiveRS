# FiveRS ESX

[es_extended](https://github.com/esx-framework/esx_core), the core of ESX Legacy, with its server and its client written in Rust with [FiveRS](../README.md). It replaces the `es_extended` folder of ESX Legacy 1.16.4: the same resource name, the same shared object, the same exports, events, callbacks and commands, so the other ESX resources and the scripts written for ESX should run unchanged.

> **Beta, not fully tested.** Every module of the es_extended server is now written in Rust, but most of them have not been tried in the game yet: see [what was checked](#what-was-checked). It is published now because its speed against Lua ESX was good ([benchmark](#benchmark)), and so that server owners can try it and report what breaks. Try it on a test server before you use it with players, and keep a backup of your database.

## What runs in Rust

- **On the server**, `es_extended.wasm`, the whole server of es_extended:
  - the players and the xPlayer object with all its methods, loading and saving them in the database, and the shared object with its functions;
  - the jobs and the items, the usable items, the inventory and the accounts, creating jobs at runtime (`ESX.CreateJob`);
  - the inventory events of the clients (give, drop, use, ammo) with their rate limits, and the pickups on the ground;
  - `ESX.RegisterCommand` and every command of es_extended, with the checks of their arguments, the chat suggestions and the admin logs to Discord;
  - the paycheck, with society payouts;
  - the vehicles: `ESX.OneSync.Spawn*`, the vehicle types that the clients report, the extended vehicles of `owned_vehicles` and the `StoreJobVehicle` export;
  - the callbacks of es_extended, the migrations of the database, `ESX.RegisterPlayerFunctionOverrides`, npwd, the txAdmin save events and the guard against resources that break ESX.
- **On the game client**, `client.wasm`, run by the FiveRS client bridge: `ESX.PlayerData` and its functions, joining and spawning, the death and vehicle tracking, the weapons and the loadout, the pickups, the menus, the notifications and the other functions of the shared object. Players install nothing: the bridge runs the module in the game's own JS runtime.

Lua keeps what other resources edit or what lives in other resources: the configuration (`shared/config`), the locales, the shared modules, the compatibility tables of `server/compat.lua` and esx_lib. The small `fivers_bridge.lua` files hand these to the modules.

## What was checked

- **In FiveM**, with FXServer 38435: a player joins, loads, spawns and is saved when they leave, with no errors on the server console or in F8.
- **On the server, without a game**: the server starts with no errors; a Lua resource called the new functions of the shared object (`RegisterCommand`, `CreateJob`, `CreatePickup`, `GetVehicleType`, `RegisterPlayerFunctionOverrides`, the `OneSync` functions and others) and ran commands from the console, and each answered as in Lua ESX; the migrations ran on a database of ESX 1.16.4.
- **The benchmark below**, with 100 test players that join, call the API and leave, in both versions.

**Not tried in the game yet**: the commands as a player, the inventory events and the pickups, the vehicles, the paycheck, the migrations of databases older than 1.16, the menus, the weapons and their components, and death. Please [open an issue](https://github.com/Cs1pippo06/FiveRS/issues) for anything that behaves differently from Lua ESX, with the server and F8 console output.

**Not supported yet**:

- `Config.CustomInventory = "ox"`: the bridge of ox_inventory and its xPlayer overrides are not ported. With ox_inventory, keep Lua ESX for now.
- A function set with `ESX.RegisterPlayerFunctionOverrides` replaces the method for other resources, for `RunStaticPlayerMethod` and for the modules of es_extended, but the methods of the xPlayer that call each other inside the module do not go through it.

## Install

You need a server with FiveRS 0.11.1 or later ([installation](https://cs1pippo06.github.io/FiveRS/docs/server/installation)), and ESX Legacy 1.16.4 installed as usual, with esx_lib and oxmysql.

1. Download `fivers-esx-0.1.0.zip` from the [FiveRS 0.11.1 release](https://github.com/Cs1pippo06/FiveRS/releases/tag/v0.11.1).
2. Replace the `es_extended` folder of ESX with the one in the zip. If you changed `shared/config` or the locales, copy your files over the new folder: they are the same files as in ESX.
3. Start the server as before. The database is the same; the migrations of es_extended run as in Lua ESX.

[FiveRS oxmysql](../oxmysql/README.md) works with it and makes players join faster, but the original oxmysql works too.

## Benchmark

The same Lua resource, [`bench/esxbench`](bench/esxbench), drives both versions of es_extended through the shared object and the exports, as other resources use them: 100 test players join at once, then each call is timed in batches that grow until they last one second, then all are saved and leave. Each version ran with the original oxmysql (JS) and with FiveRS oxmysql, twice, taking turns, each time on a freshly started server: FXServer 38435 and FiveRS 0.11.1 on Windows, with MariaDB on the same machine. The table has the better of the two runs of each; the raw results are in [`bench/results`](bench/results/0.1.0-windows.txt). No run had an error.

Time per call, lower is better:

| Operation | Lua ESX, oxmysql | FiveRS ESX, FiveRS oxmysql | |
|---|---:|---:|---|
| `xPlayer.getMoney()` | 14.9 µs | **4.6 µs** | 3.2× faster |
| `addMoney` + `removeMoney` | 42.7 µs | **16.3 µs** | 2.6× faster |
| `addInventoryItem` + `removeInventoryItem` | 45.9 µs | **18.1 µs** | 2.5× faster |
| `setMeta` + `getMeta` | 27.8 µs | **11.7 µs** | 2.4× faster |
| `RunStaticPlayerMethod(id, 'getMoney')` | 14.0 µs | **6.1 µs** | 2.3× faster |
| `xPlayer.getAccount('bank')` | 15.4 µs | **7.0 µs** | 2.2× faster |
| `xPlayer.getInventoryItem('bread')` | 16.3 µs | **8.8 µs** | 1.9× faster |
| `ESX.GetExtendedPlayers('job', 'police')` | 376 µs | **255 µs** | 1.5× faster |
| `ESX.GetPlayerFromId(id)` | 391 µs | **271 µs** | 1.4× faster |
| `xPlayer.setJob('police', grade)` | 48.9 µs | **37.9 µs** | 1.3× faster |
| `getSharedObject()`, 100 players | 33.1 ms | **28.3 ms** | 1.2× faster |
| 100 players join | 267 ms | **152 ms** | 1.8× faster |
| 100 players leave | 137 ms | **96 ms** | 1.4× faster |
| Save all 100 players | 320 ms | **305 ms** | level |

With the original oxmysql, FiveRS ESX alone is 1.2 to 3.7 times faster on the calls and level on joining, leaving and saving, which wait on the database:

| Operation | Lua ESX | FiveRS ESX | |
|---|---:|---:|---|
| `xPlayer.getMoney()` | 14.9 µs | **4.1 µs** | 3.7× faster |
| `addMoney` + `removeMoney` | 42.7 µs | **14.9 µs** | 2.9× faster |
| `setMeta` + `getMeta` | 27.8 µs | **10.7 µs** | 2.6× faster |
| `ESX.GetPlayerFromId(id)` | 391 µs | **254 µs** | 1.5× faster |
| `getSharedObject()`, 100 players | 33.1 ms | **25.5 ms** | 1.3× faster |
| 100 players join | 267 ms | 262 ms | level |

To measure it on your own server: build the module with `cargo build --release --target wasm32-wasip1 -p es_extended --features bench`, which adds the exports that the benchmark uses; for Lua ESX, add [`bench/bench_players.lua`](bench/bench_players.lua) to the server scripts of a copy of es_extended. Then `ensure esxbench` and type `esxbench` in the server console, or start the server with `+set esxbench_auto 100` to run it once and quit.

## Building it

```sh
python -I esx/package.py <esx_core checkout> <output folder>
```

builds both modules and writes an `es_extended` folder: es_extended of the esx_core checkout (tag `1.16.4`) without the Lua files that the modules replace, with the modules, the client bridge and the files of [`resource/`](resource).

## License

GPL 3.0, as es_extended: see [LICENSE](LICENSE). es_extended is Copyright (C) 2015-2024 Jérémie N'gadi and the ESX Framework contributors; this is a rewrite of its code, and not a project of the ESX Framework.
