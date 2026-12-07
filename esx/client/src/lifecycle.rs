// SPDX-License-Identifier: GPL-3.0-only
//! The life of the player on the client (client/modules/player/lifecycle.lua):
//! loading, spawning, the updates of the player data from the server.

use std::cell::Cell;

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::Value;

use crate::bridge::{config_bool, get_bridge};
use crate::lua::{self, get, str_of, Num};
use crate::secure::from_server;
use crate::util::{call_wait, script_error};
use crate::{actions, adjustments, data, inventory, spawn};

thread_local! {
    static FIRST_SPAWN: Cell<bool> = const { Cell::new(true) };
}

fn on_player_spawn() {
    data::set("ped", Value::from(natives::player_ped_id()));
    data::set("dead", Value::Boolean(false));
}

/// The handler of `esx:playerLoaded`.
async fn player_loaded(xplayer: Value, skin: Value) {
    data::replace(xplayer);

    if !config_bool("Multichar") {
        let coords = data::get_field("coords");
        spawn::spawn_player(skin, coords, || {
            let _ = events::trigger_event("esx:onPlayerSpawn", &());
            let _ = events::trigger_event("esx:restoreLoadout", &());
            let _ = events::trigger_server_event("esx:onPlayerSpawn", &());
            let _ = events::trigger_event("esx:loadingScreenOff", &());
            natives::shutdown_loading_screen();
            natives::shutdown_loading_screen_nui();
        })
        .await;
    }

    while !natives::does_entity_exist(data::ped()) {
        wait(20).await;
    }

    data::set_loaded(true);

    let timer = fivers::now();
    while !natives::have_all_streaming_requests_completed(data::ped())
        && fivers::now() - timer < 2000
    {
        wait(0).await;
    }

    adjustments::load();
    natives::clear_ped_tasks_immediately(data::ped());

    if !config_bool("Multichar") {
        spawn::freeze_player(false);
        if natives::is_screen_faded_out() {
            natives::do_screen_fade_in(500);
        }
    }

    actions::init();
    if let Err(e) = get_bridge().lib.start_points_loop.call_async_all(&()).await {
        script_error("client/modules/player/lifecycle.lua", &e.to_string());
    }
    inventory::start_server_sync_loops();
    natives::network_set_local_player_sync_look_at(true);
}

pub fn register() {
    events::on_net("esx:requestModel", |model: Value| {
        spawn_now(async move {
            if let Err(e) = call_wait(&get_bridge().lib.request_model, &(model,)).await {
                script_error("client/modules/player/lifecycle.lua", &e);
            }
        });
    });

    events::on_net(
        "esx:playerLoaded",
        |xplayer: Value, _is_new: Value, skin: Value| {
            spawn_now(player_loaded(xplayer, skin));
        },
    );

    events::on_net("esx:onPlayerLogout", || {
        if !from_server() {
            return;
        }
        data::set_loaded(false);
        FIRST_SPAWN.with(|f| f.set(true));
    });

    events::on_net("esx:setMaxWeight", |weight: Value| {
        if from_server() {
            data::set("maxWeight", weight);
        }
    });

    events::on_net("esx:setInventory", |inventory: Value| {
        if from_server() {
            data::set("inventory", inventory);
        }
    });

    events::on("playerSpawned", on_player_spawn);

    events::on("esx:onPlayerSpawn", || {
        on_player_spawn();
        if !FIRST_SPAWN.with(Cell::get) {
            return;
        }
        FIRST_SPAWN.with(|f| f.set(false));
        let metadata = data::get_field("metadata");
        if let Some(health) = get(&metadata, "health").and_then(Num::of) {
            if health.f() > 0.0 || config_bool("SaveDeathStatus") {
                natives::set_entity_health(data::ped(), health.f() as i32);
            }
        }
        if let Some(armor) = get(&metadata, "armor").and_then(Num::of) {
            if armor.f() > 0.0 {
                natives::set_ped_armour(data::ped(), armor.f() as i32);
            }
        }
    });

    events::on("esx:onPlayerDeath", || {
        data::set("ped", Value::from(natives::player_ped_id()));
        data::set("dead", Value::Boolean(true));
    });

    events::on("skinchanger:modelLoaded", || {
        spawn_now(async {
            while !data::is_loaded() {
                wait(100).await;
            }
            let _ = events::trigger_event("esx:restoreLoadout", &());
        });
    });

    events::on_net("esx:setAccountMoney", |account: Value| {
        if !from_server() {
            return;
        }
        let name = get(&account, "name").cloned().unwrap_or(Value::Nil);
        let accounts = data::with_mut(|d| {
            if let Some(Value::Array(list)) = lua::get_mut(d, "accounts") {
                if let Some(slot) = list
                    .iter_mut()
                    .find(|a| get(a, "name").is_some_and(|n| crate::util::lua_eq(n, &name)))
                {
                    *slot = account.clone();
                }
            }
            get(d, "accounts").cloned().unwrap_or(Value::Nil)
        });
        data::set("accounts", accounts);
    });

    events::on_net("esx:setJob", |job: Value| {
        if from_server() {
            data::set("job", job);
        }
    });

    events::on_net("esx:jobDataRefreshed", |job: Value| {
        if from_server() {
            data::set("job", job);
        }
    });

    events::on_net("esx:setGroup", |group: Value| {
        if from_server() {
            data::set("group", group);
        }
    });

    events::on_net("esx:registerSuggestions", |commands: Value| {
        if !from_server() {
            return;
        }
        for (name, command) in lua::pairs(&commands) {
            if let Some(suggestion) = get(command, "suggestion") {
                let help = get(suggestion, "help").cloned().unwrap_or(Value::Nil);
                let arguments = get(suggestion, "arguments").cloned().unwrap_or(Value::Nil);
                let _ = events::trigger_event(
                    "chat:addSuggestion",
                    &(format!("/{}", lua::tostring(&name)), help, arguments),
                );
            }
        }
    });

    events::on_net("esx:updatePlayerData", |key: Value, val: Value| {
        if !from_server() {
            return;
        }
        if let Some(key) = str_of(&key) {
            data::set(key, val);
        }
    });
}
