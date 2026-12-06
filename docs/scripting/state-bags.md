---
title: State bags
---

# State bags

State bags hold values that every resource sees, and that the server can replicate to clients.

```rust
use fivers::prelude::*;

let global = StateBag::global();
global.set("weather", "RAIN")?;
let weather: Option<String> = global.get("weather")?;

Player::new(1).state().set_replicated("job", "police", true)?;
```

| Lua | Rust |
|---|---|
| `GlobalState` | `StateBag::global()` |
| `Player(id).state` | `StateBag::player(id)`, or `Player::new(id).state()` |
| `Entity(entity).state` | `StateBag::entity(entity)?`, or `entity.state()?` |
| `GetStateBagValue(name, key)` | `StateBag::new(name).get(key)` |
| `GlobalState.weather = 'RAIN'` | `global.set("weather", "RAIN")` |
| `Player(id).state:set('job', 'police', true)` | `.set_replicated("job", "police", true)` |

A bag has `get::<T>`, `set`, `set_replicated`, `remove`, `has` and `keys`. Values are any `serde` type, stored as MessagePack, so a table that Lua stores is read as a Rust struct and the other way round.

## Watching changes

```rust
let handler = StateBag::global().on_change(
    Some("weather"),
    |bag: String, key: String, value: Value, source: i32, replicated: bool| {
        println!("{bag}.{key} = {value:?} (from {source}, replicated: {replicated})");
    },
)?;

// Later:
handler.remove();
```

`bag.on_change(key, handler)` and `state::on_change(key, bag, handler)` are `AddStateBagChangeHandler`; `None` matches any key or any bag. The handler receives the bag name, the key, the new value, the source (`0` for the server) and whether the change is replicated. As in Lua, it runs before the value is stored, and a change made by this script reaches the handlers at a later tick.
