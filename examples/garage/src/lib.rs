//! Vehicles created by the server, kept track of with typed handles and state
//! bags. Needs OneSync (`set onesync on`).
//!
//! From Lua:
//!
//! ```lua
//! local netId = exports['example-garage']:spawn_vehicle({
//!     model = 'adder', coords = vector3(215.0, -810.0, 30.7), heading = 90.0, plate = 'FIVERS',
//! })
//! exports['example-garage']:set_locked(netId, true) -- or: Entity(vehicle).state.locked = true
//! local info = exports['example-garage']:vehicle_info(netId)
//! print(info.plate, info.locked, info.coords)
//! exports['example-garage']:despawn(netId)
//! ```
//!
//! The state of each vehicle (`garage`, `plate`, `locked`) is in its state
//! bag, replicated to clients. `GlobalState.garage_vehicles` is how many
//! vehicles the garage has out. Players use `/car [model]`.

use std::cell::RefCell;
use std::collections::BTreeMap;

use fivers::natives::server as natives;
use fivers::prelude::*;
use serde::{Deserialize, Serialize};

const COUNT: &str = "garage_vehicles";
const MAX_PLATE: usize = 8;
/// `SetVehicleDoorsLocked`: 1 unlocked, 2 locked.
const UNLOCKED: i32 = 1;
const LOCKED: i32 = 2;

/// The options of `spawn_vehicle`, a Lua table or JS object.
#[derive(Debug, Deserialize)]
struct SpawnOptions {
    model: String,
    coords: Vector3,
    #[serde(default)]
    heading: f32,
    plate: Option<String>,
    /// `automobile` when missing; see `Vehicle::create` for the others.
    kind: Option<String>,
}

#[derive(Debug, Serialize)]
struct VehicleInfo {
    net_id: i32,
    /// Signed, as `GetHashKey` and `GetEntityModel` give it in Lua.
    model: i32,
    plate: Option<String>,
    locked: bool,
    coords: Vector3,
    heading: f32,
    /// The player whose game simulates the vehicle, if any.
    owner: Option<i32>,
}

thread_local! {
    /// The vehicles of the garage, by network id.
    static VEHICLES: RefCell<BTreeMap<i32, Vehicle>> = const { RefCell::new(BTreeMap::new()) };
}

/// Plates are at most 8 characters, upper case.
fn plate_text(text: &str) -> String {
    text.trim()
        .chars()
        .take(MAX_PLATE)
        .collect::<String>()
        .to_uppercase()
}

fn update_count() -> Result<()> {
    let count = VEHICLES.with(|vehicles| vehicles.borrow().len());
    StateBag::global().set(COUNT, &count)
}

/// One of the garage's vehicles, `None` for any other network id.
fn ours(net_id: i32) -> Option<Vehicle> {
    VEHICLES.with(|vehicles| vehicles.borrow().get(&net_id).copied())
}

/// `spawn_vehicle(options)`: creates a vehicle and returns its network id.
#[fivers::export]
fn spawn_vehicle(options: SpawnOptions) -> Result<i32> {
    let kind = options.kind.as_deref().unwrap_or("automobile");
    let vehicle = Vehicle::create(
        options.model.as_str(),
        kind,
        options.coords,
        options.heading,
    )?
    .ok_or_else(|| fivers::Error::Native(format!("cannot create a {}", options.model)))?;

    let state = vehicle.state()?;
    state.set("garage", &true)?;
    state.set("locked", &false)?;
    if let Some(plate) = options.plate.as_deref().map(plate_text) {
        vehicle.set_plate(plate.as_str())?;
        state.set("plate", &plate)?;
    }

    let net_id = vehicle.net_id()?;
    VEHICLES.with(|vehicles| vehicles.borrow_mut().insert(net_id, vehicle));
    update_count()?;
    fivers::log::info!("spawned {} as {net_id}", options.model);
    Ok(net_id)
}

/// `vehicle_info(net_id)`: what the server knows of one of the garage's
/// vehicles, `nil` for any other.
#[fivers::export]
fn vehicle_info(net_id: i32) -> Result<Option<VehicleInfo>> {
    let Some(vehicle) = ours(net_id) else {
        return Ok(None);
    };
    let state = vehicle.state()?;
    Ok(Some(VehicleInfo {
        net_id,
        model: vehicle.model()? as i32,
        plate: state.get("plate")?,
        locked: state.get("locked")?.unwrap_or(false),
        coords: vehicle.coords()?,
        heading: vehicle.heading()?,
        owner: vehicle.owner()?.map(Player::id),
    }))
}

/// `set_locked(net_id, locked)`: false if the vehicle is not the garage's.
/// The doors follow the `locked` state through the change handler.
#[fivers::export]
fn set_locked(net_id: i32, locked: bool) -> Result<bool> {
    let Some(vehicle) = ours(net_id) else {
        return Ok(false);
    };
    vehicle.state()?.set("locked", &locked)?;
    Ok(true)
}

/// `despawn(net_id)`: deletes one of the garage's vehicles.
#[fivers::export]
fn despawn(net_id: i32) -> Result<bool> {
    let Some(vehicle) = VEHICLES.with(|vehicles| vehicles.borrow_mut().remove(&net_id)) else {
        return Ok(false);
    };
    if vehicle.exists()? {
        vehicle.delete()?;
    }
    update_count()?;
    Ok(true)
}

/// `vehicles()`: the network ids of the garage's vehicles.
#[fivers::export]
fn vehicles() -> Vec<i32> {
    VEHICLES.with(|vehicles| vehicles.borrow().keys().copied().collect())
}

/// `/car [model]`: a vehicle next to the player, who gets in.
#[fivers::command("car")]
fn car(source: i32, args: Vec<String>) -> Result<()> {
    if source == 0 {
        println!("car: only players can use it");
        return Ok(());
    }
    let Some(ped) = Player::new(source).ped()? else {
        return Ok(());
    };
    let model = args.first().cloned().unwrap_or_else(|| "adder".to_owned());
    let heading = ped.heading()?;
    let net_id = spawn_vehicle(SpawnOptions {
        model,
        coords: ped.coords()?,
        heading,
        plate: Some(format!("CAR {source}")),
        kind: None,
    })?;
    if let Some(vehicle) = ours(net_id) {
        ped.put_into(vehicle, -1)?;
    }
    Ok(())
}

#[fivers::event("onResourceStop")]
fn stopping(resource: String) -> Result<()> {
    if Some(resource) != natives::get_current_resource_name() {
        return Ok(());
    }
    // Vehicles made by a resource outlive it: delete them.
    let vehicles = VEHICLES.with(|vehicles| std::mem::take(&mut *vehicles.borrow_mut()));
    for vehicle in vehicles.into_values() {
        if vehicle.exists()? {
            vehicle.delete()?;
        }
    }
    StateBag::global().set(COUNT, &0)
}

#[fivers::main]
fn main() -> Result<()> {
    update_count()?;

    // The doors follow the `locked` key of every vehicle bag, whoever
    // changes it: this resource, another one through Entity(...).state, or
    // the owner's client. The handler runs before the value is stored.
    let handler = state::on_change(
        Some("locked"),
        None,
        |bag: String, _key: String, locked: Option<bool>| -> Result<()> {
            let Some(vehicle) = Vehicle::from_state_bag(&bag)? else {
                return Ok(());
            };
            let status = if locked.unwrap_or(false) {
                LOCKED
            } else {
                UNLOCKED
            };
            vehicle.set_doors_locked(status)
        },
    )?;
    // Kept for the life of the resource, which removes it when it stops.
    std::mem::forget(handler);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::plate_text;

    #[test]
    fn plates() {
        assert_eq!(plate_text(" fivers "), "FIVERS");
        assert_eq!(plate_text("a very long plate"), "A VERY L");
    }
}
