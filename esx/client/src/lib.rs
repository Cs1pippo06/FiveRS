// SPDX-License-Identifier: GPL-3.0-only
//! The client of ESX Legacy es_extended in Rust, for FiveRS.
//!
//! The Lua part of the resource keeps the configuration, the locales, the
//! shared modules and esx_lib (client/fivers_bridge.lua gives them to this
//! module). This module runs the client modules of es_extended: the player
//! data, spawning, the inventory and loadout, pickups, the vehicle and
//! weapon tracking, death, the game adjustments, the admin commands, the
//! menus and notifications, and the shared object that other client
//! resources get.
//!
//! The handlers are registered in the order of the files of the original
//! manifest, so that handlers of one event run in the same order.

#[path = "../../src/lua.rs"]
#[allow(dead_code)]
mod lua;

#[path = "../../src/json.rs"]
#[allow(dead_code)]
mod json;

mod actions;
mod adjustments;
mod admin;
mod bridge;
mod data;
mod death;
mod game;
mod inventory;
mod lifecycle;
mod menu;
mod npwd;
mod pickups;
mod secure;
mod shared;
mod spawn;
mod ui;
mod util;
mod vehicle;
mod weapons;

use fivers::natives::client as natives;

/// The name of this resource.
pub fn resource() -> String {
    natives::get_current_resource_name().unwrap_or_else(|| "es_extended".to_string())
}

#[fivers::main]
fn main() {
    if let Err(e) = bridge::load() {
        println!("^1SCRIPT ERROR: es_extended: {e}^7");
        return;
    }
    weapons::load();
    data::init();

    // In the order of the client scripts of the original manifest.
    secure::register();
    ui::register();
    spawn::start_join();
    menu::register();
    adjustments::register();
    actions::register();
    vehicle::register();
    inventory::register();
    pickups::register();
    lifecycle::register();
    admin::register();
    death::register();
    npwd::register();

    shared::init();
    shared::register_exports();
}
