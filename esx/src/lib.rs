// SPDX-License-Identifier: GPL-3.0-only
//! The server of ESX Legacy es_extended, in Rust.
//!
//! The Lua scripts of the resource keep the configuration, the locales, the
//! shared modules and esx_lib; this module runs the players, the jobs, the
//! items, saving and the shared object.

mod bridge;
mod commands;
mod db;
mod inventory;
mod json;
mod logging;
mod lua;
mod migration;
mod onesync;
mod paycheck;
mod player;
mod registry;
mod services;
mod session;
mod shared;
mod util;
mod vehicle;
mod weapons;

#[cfg(feature = "bench")]
mod bench;

use std::cell::Cell;

use fivers::natives::server as natives;
use fivers::prelude::*;
use fivers::Value;

thread_local! {
    static DATABASE_CONNECTED: Cell<bool> = const { Cell::new(false) };
}

/// The name of this resource.
pub fn resource() -> String {
    natives::get_current_resource_name().unwrap_or_else(|| "es_extended".into())
}

/// `Core.DatabaseConnected`.
pub fn database_connected() -> bool {
    DATABASE_CONNECTED.with(Cell::get)
}

#[fivers::main]
fn main() {
    if let Err(e) = bridge::load() {
        println!("^1[es_extended] {e}^7");
        return;
    }
    session::reset_player_count();
    natives::set_map_name("San Andreas");
    natives::set_game_type("ESX Legacy");

    shared::init();
    shared::register_exports();
    session::register_events();
    util::register_limiter_reset();
    inventory::register();
    vehicle::register();
    services::register();
    commands::register_builtin();
    migration::register();
    #[cfg(feature = "bench")]
    bench::register();

    spawn(async {
        db::ready().await;
        migration::run().await;
    });

    spawn(async {
        db::ready().await;
        let _ = bridge::get_bridge()
            .catalog_ready
            .call_async::<_, Value>(&())
            .await;
        DATABASE_CONNECTED.with(|c| c.set(true));
        if !bridge::config_bool("CustomInventory") {
            if let Err(e) = registry::refresh_items().await {
                println!("^1SCRIPT ERROR: {e}^7");
                return;
            }
        }
        if let Err(e) = registry::refresh_jobs().await {
            println!("^1SCRIPT ERROR: {e}^7");
            return;
        }
        println!(
            "[^2INFO^7] ESX ^5Legacy {}^0 initialized!",
            bridge::get_bridge().version
        );
        session::start_db_sync();
        if bridge::config_bool("EnablePaycheck") {
            paycheck::start();
        }
    });
}
