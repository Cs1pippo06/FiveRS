---
title: Entities and players
---

# Entities and players

The SDK has typed handles for entities and players, with the common natives as methods. The other natives take them as parameters too.

## Entities

`Entity`, `Ped`, `Vehicle` and `Object` are handles of server entities. They need OneSync (`set onesync on`).

```rust
use fivers::prelude::*;

let car = Vehicle::create("adder", "automobile", vector3(0.0, 0.0, 72.0), 90.0)?
    .ok_or(Error::Native("no vehicle".into()))?;
car.set_plate("FIVERS")?;
car.set_doors_locked(2)?;

if let Some(driver) = Player::new(1).ped()? {
    driver.put_into(car, -1)?;
}
```

Every entity type has:

- `from_net_id`, `from_state_bag`, `exists`, `kind`, `net_id`, `owner`, `delete`;
- `coords`, `set_coords`, `heading`, `set_heading`, `rotation`, `velocity`, `set_velocity`, `freeze`, `attached_to`;
- `model`, `health`, `max_health`;
- `routing_bucket`, `set_routing_bucket`;
- `state`, its [state bag](state-bags.md);
- `as_ped`, `as_vehicle` and `as_object`, to narrow an `Entity`.

And each type adds its own:

| Type | Creation | Methods |
|---|---|---|
| `Ped` | `Ped::create(ped_type, model, coords, heading)` | `vehicle`, `is_in_any_vehicle`, `put_into`, `is_player`, `armour`, `set_armour` |
| `Vehicle` | `Vehicle::create(model, kind, coords, heading)`, where `kind` is `automobile`, `bike`, `boat`, `heli`, `plane`, `submarine`, `trailer` or `train` | `ped_in_seat`, `vehicle_type`, `plate`, `set_plate`, `door_lock_status`, `set_doors_locked`, `engine_health`, `body_health`, `colours` |
| `Object` | `Object::create(model, coords, door)` | |

`create` returns `None` when the server could not create the entity. Methods that read the world return `Result`, and `Option` where the thing may not exist: `Player::ped` is `None` for a player who has no ped yet.

## Players

`Player` is a player by server id, as `source` is in Lua:

```rust
#[fivers::net_event("bank:withdraw")]
fn withdraw(amount: u32) -> Result<()> {
    let Some(player) = Player::from_source(&events::source()) else {
        return Ok(());
    };
    let name = player.name()?.unwrap_or_default();
    let license = player.identifier("license")?;
    println!("{name} ({license:?}) withdraws {amount}");
    Ok(())
}
```

- `Player::new(id)`, `Player::from_source(&events::source())`, `Player::from_state_bag(name)`, and `Player::all()` for every connected player;
- `exists`, `name`, `ped`;
- `identifiers`, `identifier(kind)` such as `"license"` or `"discord"`, `tokens`, `endpoint`;
- `ping`, `last_msg`;
- `routing_bucket`, `set_routing_bucket`;
- `is_ace_allowed(object)`;
- `drop(reason)`, to kick the player;
- `state()`, `Player(id).state` in Lua.

## Entities in natives

Native parameters that take an entity accept a handle (`i32`) or any of these types, so the typed handles and the natives mix freely:

```rust
use fivers::natives::server as natives;

if let Some(ped) = Player::new(1).ped()? {
    natives::set_entity_heading(ped, 180.0);
}
```

## Cleaning up

Entities that a resource creates stay in the world after it stops. Delete them in an `onResourceStop` handler, as the [garage example](../examples.md) does:

```rust
#[fivers::event("onResourceStop")]
fn stop(resource: String) {
    if resource == fivers::natives::server::get_current_resource_name().unwrap_or_default() {
        // delete the entities this resource created
    }
}
```
