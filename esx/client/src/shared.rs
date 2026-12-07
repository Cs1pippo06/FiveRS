// SPDX-License-Identifier: GPL-3.0-only
//! The shared object of the client, `exports.es_extended:getSharedObject()`:
//! the functions of the client modules, which this module runs, with the
//! functions of the shared modules and of esx_lib that the Lua part gives.

use std::cell::RefCell;

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::refs::CallbackHold;
use fivers::{Callback, Value};

use crate::bridge::get_bridge;
use crate::lua::{self, get, s, str_of, tostring, truthy};
use crate::util::{arg, call_all, one, sync_callback, xyz, Multi, Sync};
use crate::{data, game, menu, secure, spawn, ui};

fn trim(mut args: Vec<Value>) -> Vec<Value> {
    while args.last().is_some_and(Value::is_nil) {
        args.pop();
    }
    args
}

/// The functions of the shared object that run here, at the top level.
const FUNCTIONS: &[(&str, Sync)] = &[
    ("IsPlayerLoaded", |_| one(Value::Boolean(data::is_loaded()))),
    ("GetPlayerData", |_| one(data::snapshot())),
    ("SearchInventory", |a| {
        one(data::search_inventory(arg(a, 0), truthy(arg(a, 1))))
    }),
    ("SetPlayerData", |a| {
        data::set(&tostring(arg(a, 0)), arg(a, 1).clone());
        Ok(vec![])
    }),
    ("GetAccount", |a| one(data::get_account(arg(a, 0)))),
    ("ShowInventory", |_| data::show_inventory().map(|_| vec![])),
    ("SecureNetEvent", |a| {
        if let Some(name) = str_of(arg(a, 0)) {
            secure::register_for(name, arg(a, 1).clone());
        }
        Ok(vec![])
    }),
    ("TriggerServerCallback", |a| {
        let mut all = vec![arg(a, 0).clone(), arg(a, 1).clone()];
        all.extend_from_slice(a.get(2..).unwrap_or(&[]));
        call_all(&get_bridge().trigger_callback, &all)
    }),
    ("RegisterClientCallback", |a| {
        let owner = natives::get_invoking_resource().unwrap_or_else(crate::resource);
        call_all(
            &get_bridge().register_callback,
            &(arg(a, 0), arg(a, 1), owner),
        )
    }),
    ("DoesClientCallbackExist", |a| {
        call_all(&get_bridge().callback_valid, &(arg(a, 0),))
    }),
    ("DisableSpawnManager", |_| {
        spawn::disable_spawn_manager();
        Ok(vec![])
    }),
    ("ShowAdvancedNotification", |a| {
        ui::show_advanced_notification(a);
        Ok(vec![])
    }),
    ("ShowHelpNotification", |a| {
        ui::show_help_notification(a);
        Ok(vec![])
    }),
    ("ShowFloatingHelpNotification", |a| {
        ui::show_floating_help_notification(a);
        Ok(vec![])
    }),
    ("DrawMissionText", |a| {
        ui::draw_mission_text(a);
        Ok(vec![])
    }),
    ("HashString", |a| {
        one(s(game::hash_string(&tostring(arg(a, 0)))))
    }),
    ("GetVehicleTypeClient", |a| {
        one(game::vehicle_type(arg(a, 0)))
    }),
    ("GetVehicleType", |a| one(game::vehicle_type(arg(a, 0)))),
];

/// The functions of `ESX.UI.Menu`.
const MENU_FUNCTIONS: &[(&str, Sync)] = &[
    ("RegisterType", menu::register_type),
    ("Open", menu::open),
    ("Close", menu::close),
    ("CloseAll", menu::close_all),
    ("GetOpened", menu::get_opened),
    ("GetOpenedMenus", |_| one(menu::opened_value())),
    ("IsOpen", menu::get_opened),
];

type V = Value;

thread_local! {
    static HOLDS: RefCell<Vec<CallbackHold>> = const { RefCell::new(Vec::new()) };
    /// The parts of the shared object that do not change: functions.
    static FIXED: RefCell<Vec<(Value, Value)>> = const { RefCell::new(Vec::new()) };
    static MENU_FIXED: RefCell<Vec<(Value, Value)>> = const { RefCell::new(Vec::new()) };
    static UI_FIXED: RefCell<Vec<(Value, Value)>> = const { RefCell::new(Vec::new()) };
    static GAME: RefCell<Value> = const { RefCell::new(Value::Nil) };
}

fn addon(name: &'static str) -> CallbackHold {
    Callback::new_async(
        move |a1: V, a2: V, a3: V, a4: V, a5: V, a6: V, a7: V, a8: V| async move {
            let Some((resource, export, context)) = ui::addon_function(name) else {
                return Ok(Multi(vec![]));
            };
            let mut args = trim(vec![a1, a2, a3, a4, a5, a6, a7, a8]);
            if context {
                args = ui::context_args(name, args);
            }
            ui::addon_call(resource, export, args).await.map(Multi)
        },
    )
    .hold()
}

/// Builds the functions of the shared object, once the bridge is loaded.
pub fn init() {
    let mut holds = Vec::new();
    let mut fixed: Vec<(Value, Value)> = Vec::new();
    let mut add = |list: &mut Vec<(Value, Value)>, name: &str, hold: CallbackHold| {
        list.push((s(name), lua::func_value(hold.ref_string())));
        holds.push(hold);
    };

    for (name, f) in FUNCTIONS {
        add(&mut fixed, name, sync_callback(*f));
    }
    add(
        &mut fixed,
        "AwaitServerCallback",
        Callback::new_async(
            |name: V, a1: V, a2: V, a3: V, a4: V, a5: V, a6: V, a7: V| async move {
                let args = trim(vec![name, a1, a2, a3, a4, a5, a6, a7]);
                get_bridge()
                    .await_callback
                    .call_async_all(&args)
                    .await
                    .map(Multi)
                    .map_err(|e| e.to_string())
            },
        )
        .hold(),
    );
    add(
        &mut fixed,
        "SpawnPlayer",
        Callback::new_async(|skin: V, coords: V, cb: V| async move {
            spawn::spawn_player(skin, coords, move || {
                if let Some(cb) = lua::func(&cb) {
                    let _ = cb.invoke(&());
                }
            })
            .await;
        })
        .hold(),
    );
    add(
        &mut fixed,
        "ShowNotification",
        Callback::new_async(|a: V, b: V, c: V, d: V, e: V| async move {
            ui::show_notification(vec![a, b, c, d, e]).await.map(Multi)
        })
        .hold(),
    );
    for name in [
        "Progressbar",
        "CancelProgressbar",
        "TextUI",
        "HideUI",
        "OpenContext",
        "PreviewContext",
        "CloseContext",
        "RefreshContext",
    ] {
        add(&mut fixed, name, addon(name));
    }

    let mut menu_fixed = Vec::new();
    for (name, f) in MENU_FUNCTIONS {
        add(&mut menu_fixed, name, sync_callback(*f));
    }
    let mut ui_fixed = Vec::new();
    add(
        &mut ui_fixed,
        "ShowInventoryItemNotification",
        Callback::new(|add: V, item: V, count: V| {
            ui::show_inventory_item_notification(add, item, count)
        })
        .hold(),
    );

    // ESX.Game: the functions of esx_lib (client/compat.lua), and Utils.
    let mut utils = Vec::new();
    add(
        &mut utils,
        "DrawText3D",
        Callback::new(|coords: V, text: V, size: V, font: V| {
            let size = lua::Num::of(&size).map(|n| n.f() as f32).unwrap_or(1.0);
            let font = lua::Num::of(&font).map(|n| n.f() as i32).unwrap_or(0);
            game::draw_text_3d(xyz(&coords), &tostring(&text), size, font);
        })
        .hold(),
    );
    let mut game_table = get(&get_bridge().esx, "Game")
        .cloned()
        .unwrap_or_else(lua::empty);
    lua::set(&mut game_table, "Utils", Value::Map(utils));

    let names: Vec<Value> = fixed.iter().map(|(k, _)| k.clone()).collect();
    let dynamic = [
        "PlayerData",
        "PlayerLoaded",
        "playerId",
        "serverId",
        "UI",
        "Game",
    ];
    let mut all: Vec<(Value, Value)> = lua::pairs(&get_bridge().esx)
        .into_iter()
        .filter(|(k, _)| !names.contains(k) && !str_of(k).is_some_and(|k| dynamic.contains(&k)))
        .map(|(k, v)| (k, v.clone()))
        .collect();
    all.extend(fixed);

    FIXED.with(|f| *f.borrow_mut() = all);
    MENU_FIXED.with(|f| *f.borrow_mut() = menu_fixed);
    UI_FIXED.with(|f| *f.borrow_mut() = ui_fixed);
    GAME.with(|g| *g.borrow_mut() = game_table);
    HOLDS.with(|h| *h.borrow_mut() = holds);
}

/// The ESX table: its functions, and the player data of now.
pub fn shared_object() -> Value {
    let mut pairs = FIXED.with(|f| f.borrow().clone());
    pairs.push((s("PlayerData"), data::snapshot()));
    pairs.push((s("PlayerLoaded"), Value::Boolean(data::is_loaded())));
    pairs.push((s("playerId"), Value::from(data::player_id())));
    pairs.push((s("serverId"), Value::from(data::server_id())));

    let mut menu_table = MENU_FIXED.with(|f| f.borrow().clone());
    menu_table.push((s("RegisteredTypes"), menu::types_value()));
    menu_table.push((s("Opened"), menu::opened_value()));
    let mut ui_table = UI_FIXED.with(|f| f.borrow().clone());
    ui_table.push((s("Menu"), Value::Map(menu_table)));
    pairs.push((s("UI"), Value::Map(ui_table)));
    pairs.push((s("Game"), GAME.with(|g| g.borrow().clone())));
    Value::Map(pairs)
}

/// The export and the `esx:getSharedObject` event.
pub fn register_exports() {
    exports::export("getSharedObject", shared_object);
    events::on("esx:getSharedObject", |cb: Value| {
        if let Some(cb) = lua::func(&cb) {
            let _ = cb.invoke(&(shared_object(),));
        }
    });
}
