// SPDX-License-Identifier: GPL-3.0-only
//! The pickups on the ground (client/modules/inventory/pickups.lua): the
//! objects near the player, their labels, and picking them up.

use std::cell::{Cell, RefCell};

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::{joaat, Callback, Value};

use crate::bridge::{config_bool, get_bridge, translate};
use crate::lua::{self, get, str_of, tostring};
use crate::secure::from_server;
use crate::util::{call_all, call_logged, call_wait, f32_of, i32_of, script_error, xyz};
use crate::{data, game, weapons};

const FILE: &str = "client/modules/inventory/pickups.lua";
const STREAM_DISTANCE: f32 = 150.0;
const REQUEST_DISTANCE: f32 = 75.0;

struct Pickup {
    id: Value,
    label: Value,
    in_range: bool,
    coords: (f32, f32, f32),
    object: Option<i32>,
    /// Which entry this is, as Lua compares the table.
    token: u64,
}

thread_local! {
    static PICKUPS: RefCell<Vec<Pickup>> = const { RefCell::new(Vec::new()) };
    static LAST_REQUEST: Cell<Option<(f32, f32, f32)>> = const { Cell::new(None) };
    static TOKENS: Cell<u64> = const { Cell::new(0) };
}

fn distance(a: (f32, f32, f32), b: (f32, f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) + (a.2 - b.2).powi(2)).sqrt()
}

fn find(id: &Value) -> Option<usize> {
    PICKUPS.with(|p| p.borrow().iter().position(|e| lua::same_key(&e.id, id)))
}

fn remove_pickup(id: &Value) {
    let Some(i) = find(id) else {
        return;
    };
    let pickup = PICKUPS.with(|p| p.borrow_mut().remove(i));
    if let Some(object) = pickup.object {
        call_logged(&get_bridge().lib.delete_object, &(object,), FILE);
    }
}

/// `setObjectProperties` of an entry: the object, unless the entry was
/// removed or replaced while it was made.
fn set_object_properties(id: &Value, token: u64, object: i32) {
    let current = find(id).filter(|&i| PICKUPS.with(|p| p.borrow()[i].token == token));
    let Some(i) = current else {
        call_logged(&get_bridge().lib.delete_object, &(object,), FILE);
        return;
    };
    natives::set_entity_as_mission_entity(object, true, false);
    natives::place_object_on_ground_properly(object);
    natives::freeze_entity_position(object, true);
    natives::set_entity_collision(object, false, true);
    PICKUPS.with(|p| p.borrow_mut()[i].object = Some(object));
}

async fn spawn_pickup(
    id: Value,
    label: Value,
    coords: Value,
    item_type: Value,
    name: Value,
    components: Value,
    tint: Value,
) -> Result<(), String> {
    if find(&id).is_some() {
        return Ok(());
    }
    let token = TOKENS.with(|t| {
        t.set(t.get() + 1);
        t.get()
    });
    let at = xyz(&coords);
    PICKUPS.with(|p| {
        p.borrow_mut().push(Pickup {
            id: id.clone(),
            label,
            in_range: false,
            coords: at,
            object: None,
            token,
        })
    });

    if str_of(&item_type) == Some("item_weapon") {
        let weapon = tostring(&name);
        let hash = joaat(&weapon);
        call_wait(&get_bridge().lib.request_weapon_asset, &(hash,)).await?;
        let object = natives::create_weapon_object(hash, 50, at.0, at.1, at.2, true, 1.0, 0);
        natives::set_weapon_object_tint_index(object, i32_of(&tint));
        for component in lua::ipairs(&components) {
            if let Some(c) = weapons::component(&weapon, component)? {
                let hash = get(&c, "hash").map(i32_of).unwrap_or(0);
                natives::give_weapon_component_to_weapon_object(object, hash as u32);
            }
        }
        set_object_properties(&id, token, object);
    } else {
        let done = Callback::new(move |object: Value| {
            set_object_properties(&id, token, i32_of(&object));
        });
        call_wait(
            &get_bridge().lib.spawn_local_object,
            &("prop_money_bag_01", coords, done),
        )
        .await?;
    }
    Ok(())
}

fn pick_up_frame(
    index_id: &Value,
    player: (f32, f32, f32),
) -> Option<std::pin::Pin<Box<dyn std::future::Future<Output = ()>>>> {
    let ped = data::ped();
    let closest = call_all(
        &get_bridge().lib.get_closest_player,
        &(lua::vector3(
            player.0 as f64,
            player.1 as f64,
            player.2 as f64,
        ),),
    )
    .unwrap_or_default();
    let closest_distance = closest.get(1).map(f32_of).unwrap_or(-1.0);
    let in_range = find(index_id)
        .map(|i| PICKUPS.with(|p| p.borrow()[i].in_range))
        .unwrap_or(true);
    if natives::is_ped_on_foot(ped)
        && (closest_distance == -1.0 || closest_distance > 3.0)
        && !in_range
    {
        if let Some(i) = find(index_id) {
            PICKUPS.with(|p| p.borrow_mut()[i].in_range = true);
        }
        let id = index_id.clone();
        return Some(Box::pin(async move {
            let dict = "weapons@first_person@aim_rng@generic@projectile@sticky_bomb@";
            if let Err(e) = call_wait(&get_bridge().lib.request_anim_dict, &(dict,)).await {
                script_error(FILE, &e);
                return;
            }
            natives::task_play_anim(
                data::ped(),
                dict,
                "plant_floor",
                8.0,
                1.0,
                1000,
                16,
                0.0,
                false,
                false,
                false,
            );
            natives::remove_anim_dict(dict);
            wait(1000).await;
            let _ = events::trigger_server_event("esx:onPickup", &(id,));
            natives::play_sound_frontend(-1, "PICK_UP", "HUD_FRONTEND_DEFAULT_SOUNDSET", false);
        }));
    }
    None
}

async fn pickup_loop() {
    loop {
        let mut sleep = 1500;
        if data::has_ped() {
            let ped = data::ped();
            let c = natives::get_entity_coords(ped, false);
            let player = (c.x, c.y, c.z);

            let far = LAST_REQUEST
                .with(Cell::get)
                .is_none_or(|last| distance(player, last) > REQUEST_DISTANCE);
            if far {
                LAST_REQUEST.with(|l| l.set(Some(player)));
                let _ = events::trigger_server_event("esx:requestPickups", &());
            }

            let ids: Vec<Value> =
                PICKUPS.with(|p| p.borrow().iter().map(|e| e.id.clone()).collect());
            for id in ids {
                let Some(i) = find(&id) else {
                    continue;
                };
                let (coords, label, in_range) = PICKUPS.with(|p| {
                    let e = &p.borrow()[i];
                    (e.coords, e.label.clone(), e.in_range)
                });
                let d = distance(player, coords);
                if d > STREAM_DISTANCE {
                    remove_pickup(&id);
                } else if d < 5.0 {
                    sleep = 0;
                    let mut text = tostring(&label);
                    if d < 1.0 {
                        if natives::is_control_just_released(0, 38) {
                            if let Some(pick) = pick_up_frame(&id, player) {
                                pick.await;
                            }
                        }
                        text = format!("{text}~n~{}", translate("threw_pickup_prompt", &[]));
                    }
                    game::draw_text_3d((coords.0, coords.1, coords.2 + 0.25), &text, 1.2, 1);
                } else if in_range {
                    PICKUPS.with(|p| p.borrow_mut()[i].in_range = false);
                }
            }
        }
        wait(sleep).await;
    }
}

pub fn register() {
    if config_bool("CustomInventory") {
        return;
    }

    events::on_net(
        "esx:createPickup",
        |id: Value,
         label: Value,
         coords: Value,
         item_type: Value,
         name: Value,
         components: Value,
         tint: Value| {
            if !from_server() {
                return;
            }
            spawn_now(async move {
                if let Err(e) =
                    spawn_pickup(id, label, coords, item_type, name, components, tint).await
                {
                    script_error(FILE, &e);
                }
            });
        },
    );

    events::on_net("esx:createMissingPickups", |missing: Value| {
        if !from_server() {
            return;
        }
        spawn_now(async move {
            for (id, pickup) in lua::pairs(&missing) {
                let (x, y, z) = xyz(get(pickup, "coords").unwrap_or(&Value::Nil));
                let field = |k: &str| get(pickup, k).cloned().unwrap_or(Value::Nil);
                let coords = lua::vector3(x as f64, y as f64, z as f64 - 1.0);
                if let Err(e) = spawn_pickup(
                    id,
                    field("label"),
                    coords,
                    field("type"),
                    field("name"),
                    field("components"),
                    field("tintIndex"),
                )
                .await
                {
                    script_error(FILE, &e);
                    return;
                }
            }
        });
    });

    events::on_net("esx:removePickup", |id: Value| {
        if from_server() {
            remove_pickup(&id);
        }
    });

    events::on_net("esx:playerLoaded", || {
        LAST_REQUEST.with(|l| l.set(None));
    });

    spawn(pickup_loop());
}
