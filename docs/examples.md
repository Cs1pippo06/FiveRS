---
title: Examples
---

# Examples

The repository has six complete resources, five for the server and one for the client, in [`examples/`](https://github.com/Cs1pippo06/FiveRS/tree/main/examples). Each one is used from Lua the way a Lua resource would be: through its exports, events, state bags and commands. The comment at the top of each `src/lib.rs` shows how to call it from Lua.

| Example | What it does | What it shows |
|---------|--------------|---------------|
| [`hello`](https://github.com/Cs1pippo06/FiveRS/blob/main/examples/hello/src/lib.rs) | Greets players with a greeting kept in a convar. | Commands, one restricted by an ace; a convar and its changes; an event for other resources; an export; resource metadata and `onResourceStop`. |
| [`notes`](https://github.com/Cs1pippo06/FiveRS/blob/main/examples/notes/src/lib.rs) | Notes per owner that survive restarts, with a JSON backup. | KVP: strings, integers, keys with a prefix, delete, flush; `SaveResourceFile` and `LoadResourceFile`; exports that fail with a typed error. |
| [`announcer`](https://github.com/Cs1pippo06/FiveRS/blob/main/examples/announcer/src/lib.rs) | Server announcements that any resource can veto. | A cancellable event; function references received from Lua, called later and passed with an event; a net event and its source; client events; a restricted command with the raw line. |
| [`timers`](https://github.com/Cs1pippo06/FiveRS/blob/main/examples/timers/src/lib.rs) | A heartbeat, waits for other resources, cancellable reminders. | `spawn`, `wait` and `set_timeout`; async exports; tasks awaited together and aborted; a convar read on each beat. |
| [`garage`](https://github.com/Cs1pippo06/FiveRS/blob/main/examples/garage/src/lib.rs) | Vehicles created by the server. Needs OneSync. | Typed handles (`Vehicle`, `Ped`, `Player`); entity state bags with a change handler; `GlobalState`; cleanup of the resource's entities when it stops. |
| [`whereami`](https://github.com/Cs1pippo06/FiveRS/blob/main/examples/whereami/src/lib.rs) | A client script: where the player is, and when they get into a vehicle. | The [client bridge](client/bridge.md); the generated client natives, with out-parameters and strings; a command on the client; a task that polls; `trigger_server_event`. |

## Building them

From a checkout of the repository:

```sh
cargo fivers build -p example-hello --out <server-data>/resources
```

The resources are named after their packages: `example-hello`, `example-notes`, `example-announcer`, `example-timers`, `example-garage` and `example-whereami`. Add `ensure example-hello` to `server.cfg`.

Some need configuration in `server.cfg`:

- `garage` needs OneSync: `set onesync on`.
- `whereami` runs on the players' games; its output is in the F8 console.
- The restricted commands need an ace, such as `add_ace group.admin command.hello_set allow` and `add_ace group.admin command.announce allow`.
- `timers_heartbeat_ms`, `hello_greeting` and `announcer_banned` are convars the examples read.

## Using them from Lua

```lua
-- hello
print(exports['example-hello']:greet('Bob'))        -- Hello, Bob!

-- notes
local id = exports['example-notes']:add_note('alice', 'buy milk')
local list = exports['example-notes']:notes('alice')  -- { { id = 1, text = 'buy milk' } }
local ok, err = pcall(function()
    return exports['example-notes']:add_note('alice', '')
end)  -- false, "... a note needs some text"
```

Every example is built and used from Lua resources on a real server before a release.
