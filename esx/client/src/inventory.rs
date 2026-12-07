// SPDX-License-Identifier: GPL-3.0-only
//! The inventory and the loadout on the client
//! (client/modules/inventory/events.lua and sync.lua): the updates from the
//! server, restoring the weapons, and the ammo sent back to the server.

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::{joaat, Value};

use crate::bridge::config_bool;
use crate::data;
use crate::lua::{self, get, obj, str_of, tostring, type_name, Num};
use crate::secure::from_server;
use crate::ui::show_inventory_item_notification as notify;
use crate::util::{i32_of, script_error};
use crate::weapons;

const FILE: &str = "client/modules/inventory/events.lua";

fn arith(a: &Value, b: &Value) -> Result<Value, String> {
    match (Num::parse(a), Num::parse(b)) {
        (Some(x), Some(y)) => Ok(x.sub(y).value()),
        (None, _) => Err(format!(
            "attempt to perform arithmetic on a {} value",
            type_name(a)
        )),
        (_, None) => Err(format!(
            "attempt to perform arithmetic on a {} value (field 'count')",
            type_name(b)
        )),
    }
}

fn add_inventory_item(
    item: Value,
    count: Value,
    show: Value,
    item_data: Value,
) -> Result<(), String> {
    let Some(name) = str_of(&item) else {
        return Ok(());
    };
    let mut found = false;
    if let Some(i) = data::inventory_index(name) {
        let entry = lua::ipairs(&data::get_field("inventory"))[i].clone();
        let label = get(&entry, "label").cloned().unwrap_or(Value::Nil);
        let previous = get(&entry, "count").cloned().unwrap_or(Value::Nil);
        notify(Value::Boolean(true), label, arith(&count, &previous)?);
        data::with_mut(|d| {
            if let Some(Value::Array(list)) = lua::get_mut(d, "inventory") {
                lua::set(&mut list[i], "count", count.clone());
            }
        });
        found = true;
    }

    if !found {
        if Num::of(&count).is_none() {
            if lua::truthy(&show) {
                notify(Value::Boolean(true), item.clone(), count.clone());
            }
            return Ok(());
        }
        let entry = if matches!(item_data, Value::Map(_) | Value::Array(_)) {
            let field = |k: &str| get(&item_data, k).cloned().unwrap_or(Value::Nil);
            obj(vec![
                ("name", item.clone()),
                ("count", count.clone()),
                (
                    "label",
                    get(&item_data, "label")
                        .cloned()
                        .unwrap_or_else(|| item.clone()),
                ),
                (
                    "weight",
                    get(&item_data, "weight").cloned().unwrap_or(Value::from(0)),
                ),
                ("usable", field("usable")),
                ("rare", field("rare")),
                ("canRemove", field("canRemove")),
            ])
        } else {
            obj(vec![
                ("name", item.clone()),
                ("count", count.clone()),
                ("label", item.clone()),
                ("weight", Value::from(0)),
                ("usable", Value::Boolean(false)),
                ("rare", Value::Boolean(false)),
                ("canRemove", Value::Boolean(true)),
            ])
        };
        let label = get(&entry, "label").cloned().unwrap_or(Value::Nil);
        data::with_mut(|d| push(d, "inventory", entry));
        notify(Value::Boolean(true), label, count.clone());
    }

    if lua::truthy(&show) {
        notify(Value::Boolean(true), item, count);
    }
    Ok(())
}

/// `t[#t + 1] = value` for the list `ESX.PlayerData[key]`.
fn push(d: &mut Value, key: &str, value: Value) {
    match lua::get_mut(d, key) {
        Some(Value::Array(list)) => list.push(value),
        Some(Value::Map(pairs)) if pairs.is_empty() => {
            lua::set(d, key, Value::Array(vec![value]));
        }
        Some(Value::Map(pairs)) => {
            let n = pairs.len() as i64 + 1;
            pairs.push((Value::from(n), value));
        }
        _ => lua::set(d, key, Value::Array(vec![value])),
    }
}

fn remove_inventory_item(item: Value, count: Value, show: Value) -> Result<(), String> {
    let Some(name) = str_of(&item) else {
        return Ok(());
    };
    if let Some(i) = data::inventory_index(name) {
        let entry = lua::ipairs(&data::get_field("inventory"))[i].clone();
        let label = get(&entry, "label").cloned().unwrap_or(Value::Nil);
        let previous = get(&entry, "count").cloned().unwrap_or(Value::Nil);
        notify(Value::Boolean(false), label, arith(&previous, &count)?);
        let positive = match Num::of(&count) {
            Some(n) => n.f() > 0.0,
            None => {
                return Err(format!(
                    "attempt to compare number with {}",
                    type_name(&count)
                ))
            }
        };
        data::with_mut(|d| {
            if let Some(Value::Array(list)) = lua::get_mut(d, "inventory") {
                if positive {
                    lua::set(&mut list[i], "count", count.clone());
                } else {
                    list.remove(i);
                }
            }
        });
    }
    if lua::truthy(&show) {
        notify(Value::Boolean(false), item, count);
    }
    Ok(())
}

fn loadout_index(name: &Value) -> Option<usize> {
    lua::ipairs(&data::get_field("loadout"))
        .into_iter()
        .position(|w| get(w, "name").is_some_and(|n| crate::util::lua_eq(n, name)))
}

/// The handler of `esx:restoreLoadout`.
fn restore_loadout() -> Result<(), String> {
    data::set("ped", Value::from(natives::player_ped_id()));
    let ped = data::ped();
    let mut ammo_types: Vec<u32> = Vec::new();
    natives::remove_all_ped_weapons(ped, true);

    for weapon in lua::ipairs(&data::get_field("loadout")) {
        let name = tostring(get(weapon, "name").unwrap_or(&Value::Nil));
        let hash = joaat(&name);
        natives::give_weapon_to_ped(ped, hash, 0, false, false);
        natives::set_ped_weapon_tint_index(
            ped,
            hash,
            i32_of(get(weapon, "tintIndex").unwrap_or(&Value::Nil)),
        );
        let ammo_type = natives::get_ped_ammo_type_from_weapon(ped, hash);
        if let Some(components) = get(weapon, "components") {
            for component in lua::ipairs(components) {
                let component_hash = weapons::component_hash(&name, component)?;
                natives::give_weapon_component_to_ped(ped, hash, component_hash);
            }
        }
        if !ammo_types.contains(&ammo_type) {
            natives::add_ammo_to_ped(
                ped,
                hash,
                i32_of(get(weapon, "ammo").unwrap_or(&Value::Nil)),
            );
            ammo_types.push(ammo_type);
        }
    }
    Ok(())
}

pub fn register() {
    if config_bool("CustomInventory") {
        return;
    }

    events::on_net(
        "esx:addInventoryItem",
        |item: Value, count: Value, show: Value, item_data: Value| {
            if !from_server() {
                return;
            }
            if let Err(e) = add_inventory_item(item, count, show, item_data) {
                script_error(FILE, &e);
            }
        },
    );

    events::on_net(
        "esx:removeInventoryItem",
        |item: Value, count: Value, show: Value| {
            if !from_server() {
                return;
            }
            if let Err(e) = remove_inventory_item(item, count, show) {
                script_error(FILE, &e);
            }
        },
    );

    events::on_net(
        "esx:addLoadoutItem",
        |name: Value, label: Value, ammo: Value| {
            if !from_server() {
                return;
            }
            let entry = obj(vec![
                ("name", name),
                ("ammo", ammo),
                ("label", label),
                ("components", lua::empty()),
                ("tintIndex", Value::from(0)),
            ]);
            data::with_mut(|d| push(d, "loadout", entry));
        },
    );

    events::on_net("esx:removeLoadoutItem", |name: Value| {
        if !from_server() {
            return;
        }
        if let Some(i) = loadout_index(&name) {
            data::with_mut(|d| {
                if let Some(Value::Array(list)) = lua::get_mut(d, "loadout") {
                    list.remove(i);
                }
            });
        }
    });

    events::on_net("esx:updateWeaponAmmo", |name: Value, ammo: Value| {
        if !from_server() {
            return;
        }
        if let Some(i) = loadout_index(&name) {
            data::with_mut(|d| {
                if let Some(Value::Array(list)) = lua::get_mut(d, "loadout") {
                    lua::set(&mut list[i], "ammo", ammo.clone());
                }
            });
        }
    });

    for (event, replacement) in [
        ("esx:addWeapon", "xPlayer.addWeapon"),
        ("esx:addWeaponComponent", "xPlayer.addWeaponComponent"),
        ("esx:setWeaponAmmo", "xPlayer.addWeaponAmmo"),
        ("esx:removeWeapon", "xPlayer.removeWeapon"),
    ] {
        events::on_net(event, move || {
            script_error(
                FILE,
                &format!(
                    "event ^5'{event}'^1 Has Been Removed. Please use ^5{replacement}^1 Instead!"
                ),
            );
        });
    }

    events::on_net("esx:setWeaponTint", |weapon: Value, tint: Value| {
        if !from_server() {
            return;
        }
        natives::set_ped_weapon_tint_index(data::ped(), joaat(&tostring(&weapon)), i32_of(&tint));
    });

    events::on_net(
        "esx:removeWeaponComponent",
        |weapon: Value, component: Value| {
            if !from_server() {
                return;
            }
            let name = tostring(&weapon);
            match weapons::component_hash(&name, &component) {
                Ok(hash) => {
                    natives::remove_weapon_component_from_ped(data::ped(), joaat(&name), hash)
                }
                Err(e) => script_error(FILE, &e),
            }
        },
    );

    events::on("esx:restoreLoadout", || {
        if let Err(e) = restore_loadout() {
            script_error(FILE, &e);
        }
    });
}

/// `StartServerSyncLoops()`: the ammo of the weapon in hand, and the
/// parachute once it opens.
pub fn start_server_sync_loops() {
    if config_bool("CustomInventory") {
        return;
    }
    let unarmed = joaat("WEAPON_UNARMED");

    spawn(async move {
        let mut ammo;
        while data::is_loaded() {
            let hash = natives::get_selected_ped_weapon(data::ped());
            if hash != unarmed {
                if let Some(config) = weapons::from_hash(hash) {
                    let name = tostring(get(&config, "name").unwrap_or(&Value::Nil));
                    ammo = natives::get_ammo_in_ped_weapon(data::ped(), hash);
                    let update = |ammo: &mut i32| {
                        let new_ammo = natives::get_ammo_in_ped_weapon(data::ped(), hash);
                        if new_ammo != *ammo {
                            *ammo = new_ammo;
                            let _ = events::trigger_server_event(
                                "esx:updateWeaponAmmo",
                                &(name.as_str(), new_ammo),
                            );
                        }
                    };
                    while natives::get_selected_ped_weapon(data::ped()) == hash {
                        update(&mut ammo);
                        wait(1000).await;
                    }
                    update(&mut ammo);
                }
            }
            wait(250).await;
        }
    });

    spawn(async {
        const OPENING: i32 = 1;
        const OPEN: i32 = 2;
        while data::is_loaded() {
            let state = natives::get_ped_parachute_state(data::ped());
            if state == OPENING || state == OPEN {
                let _ =
                    events::trigger_server_event("esx:updateWeaponAmmo", &("GADGET_PARACHUTE", 0));
                while natives::get_ped_parachute_state(data::ped()) != -1 {
                    wait(1000).await;
                }
            }
            wait(500).await;
        }
    });
}
