// SPDX-License-Identifier: GPL-3.0-only
//! Entities made by the server (server/modules/onesync.lua):
//! `ESX.OneSync.SpawnVehicle`, `SpawnObject`, `SpawnPed` and
//! `SpawnPedInVehicle`. The functions that find entities near a point stay
//! those of esx_lib, as compat.lua sets them.

use fivers::natives::server as natives;
use fivers::prelude::*;
use fivers::refs::CallbackHold;
use fivers::{Callback, FuncRef, Value};

use crate::lua::{self, str_of, Num};
use crate::util::{distance, entity_xyz, script_error, xyz};
use crate::{player, vehicle};

/// `joaat(model)`, a number kept as it is.
fn hash(model: &Value) -> Result<i64, String> {
    vehicle::model_hash(model).ok_or_else(|| {
        format!(
            "bad argument #1 to 'joaat' (string expected, got {})",
            lua::type_name(model)
        )
    })
}

/// Waits for an entity made now to exist, `tries` times `every` ms.
async fn exists(entity: i32, every: u32, tries: u32) -> bool {
    let mut count = 0;
    while !natives::does_entity_exist(entity) {
        wait(every).await;
        count += 1;
        if count > tries {
            return false;
        }
    }
    true
}

/// `ESX.OneSync.SpawnVehicle`: the network id of the vehicle, None when
/// it could not be made.
pub async fn spawn_vehicle(
    model: &Value,
    coords: [f64; 3],
    heading: f64,
    props: Value,
    vehicle_type: Option<String>,
) -> Result<Option<i32>, String> {
    let model = hash(model)?;
    let vehicle_type = match vehicle_type {
        Some(t) => Some(t),
        None => {
            let first = player::all().first().map(|p| p.borrow().source);
            vehicle::get_vehicle_type(&Value::from(model), first).await
        }
    };
    let Some(vehicle_type) = vehicle_type else {
        return Err(format!("Could not resolve the type of vehicle ^5{model}^7! The model is unknown and no player is online to check it, you can also specify the vehicle type manually."));
    };
    let entity = natives::create_vehicle_server_setter(
        model as u32,
        vehicle_type.as_str(),
        coords[0] as f32,
        coords[1] as f32,
        coords[2] as f32,
        heading as f32,
    );
    if entity == 0 || !exists(entity, 50, 40).await {
        return Err(format!("Could not spawn vehicle - ^5{model}^7!"));
    }
    natives::set_entity_orphan_mode(entity, 2);
    let net_id = natives::network_get_network_id_from_entity(entity);
    if let Ok(bag) = StateBag::entity(entity) {
        let _ = bag.set_replicated("VehicleProperties", &props, true);
    }
    Ok(Some(net_id))
}

/// The network ids of the vehicles within `range` of a point:
/// `ESX.OneSync.GetVehiclesInArea` without a model filter.
pub fn vehicles_in_area(center: [f64; 3], range: f64) -> Vec<i32> {
    let vehicles: Vec<i32> = natives::get_all_vehicles();
    vehicles
        .into_iter()
        .filter(|&v| distance(center, entity_xyz(v)) <= range)
        .map(natives::network_get_network_id_from_entity)
        .collect()
}

/// The coordinates of a vector3 or of a table with x, y and z.
fn coords_of(value: &Value) -> Result<[f64; 3], String> {
    xyz(value).ok_or_else(|| "attempt to index a nil value (local 'coords')".to_string())
}

fn number(value: &Value) -> f32 {
    Num::of(value).map(|n| n.f() as f32).unwrap_or(0.0)
}

/// The result of a spawn as Lua gives it: the network id to the callback,
/// or returned; false to the callback on an error, or the error raised.
async fn finish(result: Result<Option<i32>, String>, cb: Option<FuncRef>) -> Result<Value, String> {
    match (result, cb) {
        (Ok(id), Some(cb)) => {
            let _ = cb.invoke(&(id.map(Value::from).unwrap_or(Value::Nil),));
            Ok(Value::Nil)
        }
        (Ok(id), None) => Ok(id.map(Value::from).unwrap_or(Value::Nil)),
        (Err(e), Some(cb)) => {
            script_error(&e);
            let _ = cb.invoke(&(false,));
            Ok(Value::Nil)
        }
        (Err(e), None) => Err(e),
    }
}

async fn spawn_object(model: Value, coords: Value, heading: Value) -> Result<Option<i32>, String> {
    let model = hash(&model)?;
    let c = coords_of(&coords)?;
    let entity = natives::create_object(
        model as u32,
        c[0] as f32,
        c[1] as f32,
        c[2] as f32,
        true,
        true,
        false,
    );
    if !exists(entity, 200, 40).await {
        return Err(format!("Could not spawn object - ^5{entity}^7!"));
    }
    let net_id = natives::network_get_network_id_from_entity(entity);
    natives::set_entity_heading(entity, number(&heading));
    Ok(Some(net_id))
}

async fn spawn_ped(model: Value, coords: Value, heading: Value) -> Result<Option<i32>, String> {
    let model = hash(&model)?;
    let c = coords_of(&coords)?;
    let entity = natives::create_ped(
        0,
        model as u32,
        c[0] as f32,
        c[1] as f32,
        c[2] as f32,
        number(&heading),
        true,
        true,
    );
    if !exists(entity, 200, 40).await {
        return Err(format!("Could not spawn ped - ^5{model}^7!"));
    }
    Ok(Some(natives::network_get_network_id_from_entity(entity)))
}

async fn spawn_ped_in_vehicle(
    model: Value,
    vehicle: Value,
    seat: Value,
) -> Result<Option<i32>, String> {
    let model = hash(&model)?;
    let entity = natives::create_ped_inside_vehicle(
        number(&vehicle) as i32,
        1,
        model as u32,
        number(&seat) as i32,
        true,
        true,
    );
    if !exists(entity, 200, 40).await {
        return Err(format!("Could not spawn ped - ^5{model}^7!"));
    }
    Ok(Some(natives::network_get_network_id_from_entity(entity)))
}

/// The Spawn functions, for the `OneSync` table of the shared object.
pub fn functions() -> Vec<(&'static str, CallbackHold)> {
    vec![
        (
            "SpawnVehicle",
            Callback::new_async(
                |model: Value,
                 coords: Value,
                 heading: Value,
                 props: Value,
                 cb: Value,
                 kind: Value| async move {
                    let (cb, kind) = match lua::func(&cb) {
                        Some(f) => (Some(f), str_of(&kind).map(str::to_string)),
                        None if kind.is_nil() => (None, str_of(&cb).map(str::to_string)),
                        None => (None, str_of(&kind).map(str::to_string)),
                    };
                    let result = match coords_of(&coords) {
                        Ok(c) => {
                            spawn_vehicle(&model, c, number(&heading) as f64, props, kind).await
                        }
                        Err(e) => Err(e),
                    };
                    finish(result, cb).await
                },
            )
            .hold(),
        ),
        (
            "SpawnObject",
            Callback::new_async(
                |model: Value, coords: Value, heading: Value, cb: Value| async move {
                    finish(spawn_object(model, coords, heading).await, lua::func(&cb)).await
                },
            )
            .hold(),
        ),
        (
            "SpawnPed",
            Callback::new_async(
                |model: Value, coords: Value, heading: Value, cb: Value| async move {
                    finish(spawn_ped(model, coords, heading).await, lua::func(&cb)).await
                },
            )
            .hold(),
        ),
        (
            "SpawnPedInVehicle",
            Callback::new_async(
                |model: Value, vehicle: Value, seat: Value, cb: Value| async move {
                    finish(
                        spawn_ped_in_vehicle(model, vehicle, seat).await,
                        lua::func(&cb),
                    )
                    .await
                },
            )
            .hold(),
        ),
    ]
}
