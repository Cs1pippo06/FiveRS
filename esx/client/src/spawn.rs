// SPDX-License-Identifier: GPL-3.0-only
//! Spawning the player (client/modules/player/spawn.lua) and joining the
//! server (client/modules/player/join.lua).

use std::cell::RefCell;
use std::rc::Rc;

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::{Callback, Value};

use crate::bridge::config_bool;
use crate::data;
use crate::util::{heading_of, xyz};

/// `ESX.DisableSpawnManager()`.
pub fn disable_spawn_manager() {
    if natives::get_resource_state("spawnmanager").as_deref() == Some("started") {
        let _ = exports::call_export::<_, Value>("spawnmanager", "setAutoSpawn", &(false,));
    }
}

/// `Core.FreezePlayer(freeze)`.
pub fn freeze_player(freeze: bool) {
    let ped = natives::player_ped_id();
    natives::set_player_control(data::player_id(), !freeze, 0);
    if freeze {
        natives::set_entity_collision(ped, false, false);
        natives::freeze_entity_position(ped, true);
    } else {
        natives::set_entity_collision(ped, true, true);
        natives::freeze_entity_position(ped, false);
    }
}

/// `ESX.SpawnPlayer(skin, coords, cb)`: loads the skin through skinchanger,
/// puts the player at the coordinates, and calls `cb`.
pub async fn spawn_player(skin: Value, coords: Value, cb: impl FnOnce()) {
    let (signal, slot) = pending();
    let done = Callback::new(move || {
        resolve(&signal);
    });
    let _ = events::trigger_event("skinchanger:loadSkin", &(skin, done));
    slot.await;

    let (x, y, z) = xyz(&coords);
    let heading = heading_of(&coords);
    natives::request_collision_at_coord(x, y, z);

    let ped = natives::player_ped_id();
    let timer = fivers::now();

    freeze_player(true);
    natives::set_entity_coords_no_offset(ped, x, y, z, false, false, true);
    natives::set_entity_heading(ped, heading);

    natives::request_collision_at_coord(x, y, z);
    while !natives::has_collision_loaded_around_entity(ped) && fivers::now() - timer < 5000 {
        wait(0).await;
    }

    natives::network_resurrect_local_player(x, y, z, heading, 0, true);
    let _ = events::trigger_event("playerSpawned", &(coords,));
    cb();
}

/// The thread of join.lua: once the network session has the player, tells
/// the server, which loads the character.
pub fn start_join() {
    spawn(async {
        while !config_bool("Multichar") {
            wait(100).await;
            if natives::network_is_player_active(data::player_id()) {
                disable_spawn_manager();
                natives::do_screen_fade_out(0);
                wait(500).await;
                let _ = events::trigger_server_event("esx:onPlayerJoined", &());
                break;
            }
        }
    });
}

// --- a one-time signal, for a callback that another runtime calls ----------

type Signal = Rc<RefCell<(bool, Option<std::task::Waker>)>>;

pub struct Slot(Signal);

impl std::future::Future for Slot {
    type Output = ();

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<()> {
        let mut state = self.0.borrow_mut();
        if state.0 {
            std::task::Poll::Ready(())
        } else {
            state.1 = Some(cx.waker().clone());
            std::task::Poll::Pending
        }
    }
}

pub fn pending() -> (Signal, Slot) {
    let signal: Signal = Rc::new(RefCell::new((false, None)));
    (signal.clone(), Slot(signal))
}

pub fn resolve(signal: &Signal) {
    let waker = {
        let mut state = signal.borrow_mut();
        state.0 = true;
        state.1.take()
    };
    if let Some(w) = waker {
        w.wake();
    }
}
