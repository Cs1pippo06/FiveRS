---
title: Events
---

# Events

Events work as in Lua: any resource, in any language, triggers an event by name, and every handler of that name runs.

## Listening

```rust
use fivers::prelude::*;

#[fivers::event("weather:changed")]
fn weather_changed(weather: String, transition: f32) {
    println!("weather is now {weather} ({transition}s)");
}
```

Or while the script runs, with a handler that can be removed later:

```rust
let handler = events::on("weather:changed", |weather: String| {
    println!("weather is now {weather}");
});

// Later:
handler.remove();
```

`events::on` and `events::on_async` are `AddEventHandler`. They return an `EventHandler` with `name()` and `remove()`; `events::remove_event_handler(&handler)` is `RemoveEventHandler`.

## Events from clients

A client can trigger only the events that the server registers for the network, as with `RegisterNetEvent` in Lua:

```rust
#[fivers::net_event("shop:buy")]
fn buy(item: String) {
    if let Some(player) = events::source().player() {
        println!("player {player} buys {item}");
    }
}
```

`events::on_net` and `events::on_net_async` register the event and add the handler at once; `events::register_net_event(name)` only registers it. An event that a client triggers without it is refused with `event <name> was not safe for net`, as in Lua.

## The source

`events::source()` is `source` in Lua:

| `Source` | When |
|---|---|
| `Source::Player(id)` | the event came from the client of player `id` |
| `Source::None` | the event came from the server |
| `Source::Other(text)` | any other source, as its text |

`source().player()` gives the player id, and `source().is_remote()` tells whether the event came from a client. `Player::from_source(&events::source())` gives the [player](entities-and-players.md).

## Triggering

```rust
// In every resource of the server:
events::trigger_event("shop:opened", &("downtown", 12))?;

// To the client of player 3, or of every player with -1:
events::trigger_client_event("shop:receipt", 3, &("water", 5))?;

// In the background, for large payloads, at 100 000 bytes per second:
let catalog = vec!["water", "bread", "milk"];
events::trigger_latent_client_event("shop:catalog", -1, 100_000, &(catalog,))?;
```

The arguments are a tuple for several values, or one value. When `trigger_event` returns, the handlers of this script have run.

## Cancelling

`events::cancel_event()` and `events::was_event_canceled()` are `CancelEvent` and `WasEventCanceled`: a handler cancels an event, and the resource that triggered it checks afterwards.

```rust
#[fivers::event("chatMessage")]
fn chat(source: i32, name: String, message: String) {
    if message.contains("forbidden") {
        events::cancel_event();
    }
}
```

## Async handlers

An `async fn` handler runs at once until it first waits, then goes on as a task:

```rust
#[fivers::event("shop:restock")]
async fn restock() {
    wait(1000).await;
    println!("restocked one second later");
}
```

See [Async tasks](async.md).

## Counting handlers

`events::handler_count(name)` counts this script's handlers for an event, which helps in [tests](testing.md).
