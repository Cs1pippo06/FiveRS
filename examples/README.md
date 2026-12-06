# Examples

Five small server resources written with the FiveRS SDK. Each one is a complete script that other resources use the way they would use a Lua one: through exports, events, state bags and commands. The doc comment at the top of each `src/lib.rs` shows how to call it from Lua.

| Example | What it does | What it shows |
|---------|--------------|---------------|
| [`hello`](hello/src/lib.rs) | Greets players with a greeting kept in a convar. | Commands, one of them restricted by an ace; reading and setting a convar and listening for its changes; an event triggered for other resources; an export; resource metadata and `onResourceStop`. |
| [`notes`](notes/src/lib.rs) | Notes per owner that survive restarts, with a JSON backup. | KVP (strings, ints, keys with a prefix, delete, flush); `SaveResourceFile` and `LoadResourceFile`; exports that fail with a typed error, which the caller gets as a script error. |
| [`announcer`](announcer/src/lib.rs) | Server announcements that any resource can veto. | A cancellable event with `CancelEvent` and `WasEventCanceled`; function references received from Lua and called later, and passed with an event to reply; a net event with its `source`; client events; a restricted command with the raw command line. |
| [`timers`](timers/src/lib.rs) | A heartbeat, waits for other resources and cancellable reminders. | `spawn`, `wait` and `set_timeout`; async exports that wait without blocking the server; tasks awaited together and aborted; a convar read on each beat. |
| [`garage`](garage/src/lib.rs) | Vehicles created by the server. Needs OneSync. | Server natives through the typed handles (`Vehicle`, `Ped`, `Player`); entity state bags read and written by any resource, with a change handler; `GlobalState`; cleanup of the resource's entities when it stops. |

## Building

From the repository root, build an example into a server's resources folder:

```sh
cargo fivers build -p example-hello --out <server-data>/resources
```

The resource is named after the package (`example-hello`, `example-notes`, `example-announcer`, `example-timers`, `example-garage`). Then add `ensure example-hello` to `server.cfg`. [The documentation](../docs/intro.md) describes the SDK and [`cargo fivers`](../docs/reference/cargo-fivers.md).

Some features need configuration in `server.cfg`:

- `garage` needs OneSync: `set onesync on`.
- The restricted commands need an ace, for example `add_ace group.admin command.hello_set allow` and `add_ace group.admin command.announce allow`.
- `timers_heartbeat_ms`, `hello_greeting` and `announcer_banned` are convars read by the examples.

## Tested

Every example is built and used from Lua resources on a real server before a release: through its exports, events, state bags and commands. What only a connected client can see, such as chat messages, was checked by hand.
