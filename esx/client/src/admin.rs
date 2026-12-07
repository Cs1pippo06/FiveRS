// SPDX-License-Identifier: GPL-3.0-only
//! The client side of the admin commands (client/modules/admin): kill,
//! repair, freeze, noclip, teleport to the waypoint, commands from the
//! server.

use std::cell::Cell;

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::{Callback, Value};

use crate::bridge::{get_bridge, translate, translate_lower};
use crate::lua::{self, str_of};
use crate::secure::from_server;
use crate::util::script_error;
use crate::{data, ui};

thread_local! {
    static NOCLIP: Cell<bool> = const { Cell::new(false) };
    static NOCLIP_POS: Cell<(f32, f32, f32)> = const { Cell::new((0.0, 0.0, 70.0)) };
    static HEADING: Cell<f32> = const { Cell::new(0.0) };
}

fn notify(message: String, kind: &'static str) {
    spawn_now(async move {
        if let Err(e) = ui::show_notification(vec![lua::s(message), lua::s(kind)]).await {
            script_error("client/modules/admin", &e);
        }
    });
}

/// Asks the server whether the player is an admin, then runs `then`.
fn if_admin(then: impl Fn() + 'static) {
    let cb = Callback::new(move |admin: Value| {
        if lua::truthy(&admin) {
            then();
        }
    });
    if let Err(e) = crate::util::call_all(&get_bridge().trigger_callback, &("esx:isUserAdmin", cb))
    {
        script_error("client/modules/admin", &e);
    }
}

async fn noclip_loop() {
    while NOCLIP.with(Cell::get) {
        let ped = data::ped();
        let (x, y, z) = NOCLIP_POS.with(Cell::get);
        natives::set_entity_coords_no_offset(ped, x, y, z, false, false, true);

        if natives::is_control_pressed(1, 34) {
            let mut heading = HEADING.with(Cell::get) + 1.5;
            if heading > 360.0 {
                heading = 0.0;
            }
            HEADING.with(|h| h.set(heading));
            natives::set_entity_heading(ped, heading);
        }
        if natives::is_control_pressed(1, 9) {
            let mut heading = HEADING.with(Cell::get) - 1.5;
            if heading < 0.0 {
                heading = 360.0;
            }
            HEADING.with(|h| h.set(heading));
            natives::set_entity_heading(ped, heading);
        }
        for (control, offset) in [
            (8, (0.0, 1.0, 0.0)),
            (32, (0.0, -1.0, 0.0)),
            (27, (0.0, 0.0, 1.0)),
            (173, (0.0, 0.0, -1.0)),
        ] {
            if natives::is_control_pressed(1, control) {
                let p = natives::get_offset_from_entity_in_world_coords(
                    data::ped(),
                    offset.0,
                    offset.1,
                    offset.2,
                );
                NOCLIP_POS.with(|n| n.set((p.x, p.y, p.z)));
            }
        }
        wait(0).await;
    }
}

fn toggle_noclip() {
    let ped = data::ped();
    if !NOCLIP.with(Cell::get) {
        let c = natives::get_entity_coords(ped, false);
        NOCLIP_POS.with(|n| n.set((c.x, c.y, c.z)));
        HEADING.with(|h| h.set(natives::get_entity_heading(ped)));
    }
    let on = !NOCLIP.with(Cell::get);
    NOCLIP.with(|n| n.set(on));
    if on {
        spawn(noclip_loop());
        notify(
            translate("noclip_message", &[lua::s(translate_lower("enabled", &[]))]),
            "success",
        );
    } else {
        notify(
            translate(
                "noclip_message",
                &[lua::s(translate_lower("disabled", &[]))],
            ),
            "error",
        );
    }
}

async fn teleport_to_marker() {
    let blip = natives::get_first_blip_info_id(8);
    if !natives::does_blip_exist(blip) {
        notify(translate("tpm_nowaypoint", &[]), "error");
        return;
    }
    natives::do_screen_fade_out(650);
    while !natives::is_screen_faded_out() {
        wait(0).await;
    }

    let ped = data::ped();
    let coords = natives::get_blip_info_id_coord(blip);
    let vehicle = natives::get_vehicle_ped_is_in(ped, false);
    let old = natives::get_entity_coords(ped, false);
    let (x, y) = (coords.x, coords.y);
    let mut ground_z: f32 = 850.0;
    const Z_START: f32 = 950.0;
    let mut found = false;
    let frozen = if vehicle > 0 { vehicle } else { ped };
    natives::freeze_entity_position(frozen, true);

    let mut i = Z_START;
    while i >= 0.0 {
        let mut z = i;
        if i % 2.0 != 0.0 {
            z = Z_START - i;
        }
        natives::new_load_scene_start(x, y, z, x, y, z, 50.0, 0);
        let start = fivers::now();
        while natives::is_network_loading_scene() {
            if fivers::now() - start > 1000 {
                break;
            }
            wait(0).await;
        }
        natives::new_load_scene_stop();
        natives::set_ped_coords_keep_vehicle(ped, x, y, z);

        while !natives::has_collision_loaded_around_entity(ped) {
            natives::request_collision_at_coord(x, y, z);
            if fivers::now() - start > 1000 {
                break;
            }
            wait(0).await;
        }

        let (hit, height) = natives::get_ground_z_for_3d_coord(x, y, z, false);
        found = hit;
        ground_z = height;
        if found {
            wait(0).await;
            natives::set_ped_coords_keep_vehicle(ped, x, y, ground_z);
            break;
        }
        wait(0).await;
        i -= 25.0;
    }

    natives::do_screen_fade_in(650);
    natives::freeze_entity_position(frozen, false);

    if !found {
        natives::set_ped_coords_keep_vehicle(ped, old.x, old.y, old.z - 1.0);
        notify(translate("tpm_success", &[]), "success");
    }
    natives::set_ped_coords_keep_vehicle(ped, x, y, ground_z);
    notify(translate("tpm_success", &[]), "success");
}

pub fn register() {
    events::on_net("esx:killPlayer", || {
        natives::set_entity_health(data::ped(), 0);
    });

    events::on_net("esx:repairPedVehicle", || {
        let ped = data::ped();
        if !data::has_ped() || ped == 0 || !natives::does_entity_exist(ped) {
            return;
        }
        let vehicle = natives::get_vehicle_ped_is_in(ped, false);
        if vehicle == 0 || !natives::does_entity_exist(vehicle) {
            return;
        }
        natives::set_vehicle_engine_health(vehicle, 1000.0);
        natives::set_vehicle_engine_on(vehicle, true, true, false);
        natives::set_vehicle_fixed(vehicle);
        natives::set_vehicle_dirt_level(vehicle, 0.0);
    });

    events::on_net("esx:freezePlayer", |input: Value| {
        let ped = data::ped();
        match str_of(&input) {
            Some("freeze") => {
                natives::set_entity_collision(ped, false, false);
                natives::freeze_entity_position(ped, true);
                natives::set_player_invincible(data::player_id(), true);
            }
            Some("unfreeze") => {
                natives::set_entity_collision(ped, true, true);
                natives::freeze_entity_position(ped, false);
                natives::set_player_invincible(data::player_id(), false);
            }
            _ => {}
        }
    });

    events::on_net("esx:executeCommand", |command: Value| {
        if !from_server() {
            return;
        }
        let Some(command) = str_of(&command) else {
            return;
        };
        if !command.chars().any(|c| !c.is_whitespace()) {
            return;
        }
        let _ = commands::execute_command(command);
    });

    events::on_net("esx:noclip", || if_admin(toggle_noclip));

    events::on_net("esx:tpm", || {
        if_admin(|| {
            spawn_now(teleport_to_marker());
        })
    });
}
