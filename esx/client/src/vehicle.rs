// SPDX-License-Identifier: GPL-3.0-only
//! Vehicle properties from the server, and the vehicle types that the
//! server asks of the client (client/modules/vehicle/properties.lua).

use std::cell::RefCell;

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::{Callback, Value};

use crate::bridge::get_bridge;
use crate::lua::{self, obj, str_of, Num};
use crate::util::{call_all, call_logged, call_wait, script_error};
use crate::{data, game};

const FILE: &str = "client/modules/vehicle/properties.lua";
const PRELOAD_PAGE_SIZE: usize = 256;
const PRELOAD_MAX_MODELS: usize = 10000;
const PRELOAD_MAX_MODEL_LENGTH: usize = 64;

struct Snapshot {
    id: i64,
    models: Vec<Value>,
}

thread_local! {
    static SNAPSHOT: RefCell<Option<std::rc::Rc<Snapshot>>> = const { RefCell::new(None) };
}

async fn apply_properties(bag_name: String, value: Value) -> Result<(), String> {
    let Some(net) = bag_name.strip_prefix("entity:") else {
        return Ok(());
    };
    let net_id: i32 = net
        .trim()
        .parse()
        .map_err(|_| "Tried to set vehicle properties with invalid netId".to_string())?;
    let mut tries = 0;
    while !natives::network_does_entity_exist_with_network_id(net_id) {
        wait(200).await;
        tries += 1;
        if tries > 20 {
            return Err(format!("Invalid entity - ^5{net_id}^7!"));
        }
    }
    let vehicle = natives::net_to_veh(net_id);
    if natives::network_get_entity_owner(vehicle) != data::player_id() {
        return Ok(());
    }
    call_wait(&get_bridge().lib.set_vehicle_properties, &(vehicle, value)).await?;
    Ok(())
}

/// `esx:GetVehicleTypes`: a page of the types of every vehicle model of the
/// game, for the server's cache.
async fn vehicle_types(offset: Value, snapshot_id: Value) -> Value {
    let whole = |v: &Value| {
        Num::of(v)
            .filter(|n| n.f().fract() == 0.0 && n.f().is_finite())
            .map(|n| n.f())
    };
    let Some(offset) = whole(&offset).filter(|o| *o >= 0.0 && *o <= PRELOAD_MAX_MODELS as f64)
    else {
        return Value::Boolean(false);
    };
    let Some(snapshot_id) = whole(&snapshot_id).filter(|s| *s >= 1.0) else {
        return Value::Boolean(false);
    };
    let offset = offset as usize;
    let snapshot_id = snapshot_id as i64;

    if offset == 0 {
        let models = call_all(&get_bridge().lib.get_all_vehicle_models, &()).unwrap_or_default();
        let Some(models @ (Value::Array(_) | Value::Map(_))) = models.into_iter().next() else {
            return Value::Boolean(false);
        };
        let models = lua::ipairs(&models).into_iter().cloned().collect();
        SNAPSHOT.with(|s| {
            *s.borrow_mut() = Some(std::rc::Rc::new(Snapshot {
                id: snapshot_id,
                models,
            }))
        });
    }

    let Some(snapshot) = SNAPSHOT
        .with(|s| s.borrow().clone())
        .filter(|s| s.id == snapshot_id)
    else {
        return Value::Boolean(false);
    };
    let total = snapshot.models.len().min(PRELOAD_MAX_MODELS);
    if offset > total {
        return Value::Boolean(false);
    }
    let last = (offset + PRELOAD_PAGE_SIZE).min(total);
    let mut types: Vec<(Value, Value)> = Vec::new();
    for i in offset + 1..=last {
        if let Some(name) = str_of(&snapshot.models[i - 1]) {
            if !name.is_empty() && name.len() <= PRELOAD_MAX_MODEL_LENGTH {
                let kind = game::vehicle_type(&snapshot.models[i - 1]);
                if matches!(kind, Value::String(_)) {
                    types.retain(|(k, _)| str_of(k) != Some(name));
                    types.push((lua::s(name), kind));
                }
            }
        }
        if i % 64 == 0 {
            wait(0).await;
        }
    }
    if last == total {
        SNAPSHOT.with(|s| {
            let mut s = s.borrow_mut();
            if s.as_ref()
                .is_some_and(|current| std::rc::Rc::ptr_eq(current, &snapshot))
            {
                *s = None;
            }
        });
    }
    obj(vec![
        (
            "types",
            if types.is_empty() {
                lua::empty()
            } else {
                Value::Map(types)
            },
        ),
        ("total", Value::from(total as i64)),
        (
            "nextOffset",
            if last < total {
                Value::from(last as i64)
            } else {
                Value::Nil
            },
        ),
    ])
}

pub fn register() {
    let handler = fivers::state::on_change(
        Some("VehicleProperties"),
        None,
        |bag_name: String, _key: Value, value: Value| {
            if !matches!(value, Value::Map(_) | Value::Array(_)) || !bag_name.starts_with("entity:")
            {
                return;
            }
            spawn_now(async move {
                if let Err(e) = apply_properties(bag_name, value).await {
                    script_error(FILE, &e);
                }
            });
        },
    );
    if let Err(e) = handler {
        script_error(FILE, &e.to_string());
    }

    let resource = crate::resource();
    let get_type = Callback::new(|cb: Value, model: Value| {
        if let Some(cb) = lua::func(&cb) {
            let _ = cb.invoke(&(game::vehicle_type(&model),));
        }
    });
    call_logged(
        &get_bridge().register_callback,
        &("esx:GetVehicleType", get_type, resource.as_str()),
        FILE,
    );

    let get_types = Callback::new(|cb: Value, offset: Value, snapshot_id: Value| {
        spawn_now(async move {
            let result = vehicle_types(offset, snapshot_id).await;
            if let Some(cb) = lua::func(&cb) {
                let _ = cb.invoke(&(result,));
            }
        });
    });
    call_logged(
        &get_bridge().register_callback,
        &("esx:GetVehicleTypes", get_types, resource.as_str()),
        FILE,
    );
}
