//! A client script: it runs on each player's game, through the client
//! bridge that `cargo fivers build` writes next to the module.
//!
//! - `/whereami` prints where the player is: position, heading, street and
//!   the vehicle's speed, and sends the position to the server;
//! - a task prints a line whenever the player gets into or out of a
//!   vehicle.
//!
//! Any server script can receive the position, in Lua for example:
//!
//! ```lua
//! RegisterNetEvent('whereami:position', function(x, y, z, street)
//!     print(('%s is at %.1f %.1f %.1f, %s'):format(GetPlayerName(source), x, y, z, street))
//! end)
//! ```
//!
//! Client natives have no generated functions yet: the script calls them by
//! their hash with `NativeCall`, as the generated server natives do inside.

use fivers::native::{NativeCall, ResultKind};
use fivers::prelude::*;
use fivers::Vector3;

// Game natives, from the FiveM natives reference.
const PLAYER_PED_ID: u64 = 0xD80958FC74E988A6;
const GET_ENTITY_COORDS: u64 = 0x3FEF770D40960D5A;
const GET_ENTITY_HEADING: u64 = 0xE83D4F9BA2A38914;
const GET_ENTITY_SPEED: u64 = 0xD5037BA82E12416F;
const GET_VEHICLE_PED_IS_IN: u64 = 0x9A9112A0FE9A4713;
const GET_STREET_NAME_AT_COORD: u64 = 0x2EB41072B4C1E4C0;
const GET_STREET_NAME_FROM_HASH_KEY: u64 = 0xD0EF8A959B8A4CB9;

fn player_ped() -> i32 {
    NativeCall::new()
        .invoke(PLAYER_PED_ID, ResultKind::Int)
        .map_or(0, |r| r.int(0))
}

fn coords(entity: i32) -> Vector3 {
    NativeCall::new()
        .int(entity.into())
        .bool(true)
        .invoke(GET_ENTITY_COORDS, ResultKind::Vector3)
        .map(|r| r.vector3(0))
        .unwrap_or_default()
}

fn heading(entity: i32) -> f32 {
    NativeCall::new()
        .int(entity.into())
        .invoke(GET_ENTITY_HEADING, ResultKind::Float)
        .map_or(0.0, |r| r.float(0))
}

/// The vehicle the ped is in, or 0.
fn vehicle(ped: i32) -> i32 {
    NativeCall::new()
        .int(ped.into())
        .bool(false)
        .invoke(GET_VEHICLE_PED_IS_IN, ResultKind::Int)
        .map_or(0, |r| r.int(0))
}

/// Speed in metres per second.
fn speed(entity: i32) -> f32 {
    NativeCall::new()
        .int(entity.into())
        .invoke(GET_ENTITY_SPEED, ResultKind::Float)
        .map_or(0.0, |r| r.float(0))
}

/// The street at a position: two out-parameters, then a string native.
fn street(at: Vector3) -> String {
    let Ok(hashes) = NativeCall::new()
        .float(at.x)
        .float(at.y)
        .float(at.z)
        .out_int(0)
        .out_int(0)
        .invoke(GET_STREET_NAME_AT_COORD, ResultKind::Void)
    else {
        return String::new();
    };
    NativeCall::new()
        .int(hashes.int(0).into())
        .invoke(GET_STREET_NAME_FROM_HASH_KEY, ResultKind::String)
        .ok()
        .and_then(|r| r.string())
        .unwrap_or_default()
}

fn where_am_i() {
    let ped = player_ped();
    let position = coords(ped);
    let street = street(position);
    println!(
        "You are at {:.1} {:.1} {:.1}, heading {:.0}°, on {}",
        position.x,
        position.y,
        position.z,
        heading(ped),
        if street.is_empty() {
            "no street"
        } else {
            &street
        }
    );
    let car = vehicle(ped);
    if car != 0 {
        println!("In a vehicle at {:.0} km/h", speed(car) * 3.6);
    }
    if let Err(e) = events::trigger_server_event(
        "whereami:position",
        &(position.x, position.y, position.z, street),
    ) {
        fivers::log::warn!("could not send the position: {e}");
    }
}

#[fivers::main]
fn main() {
    commands::register_command("whereami", false, where_am_i).expect("registering /whereami");

    // Checks twice a second whether the player got into or out of a vehicle.
    spawn(async {
        let mut was_in = false;
        loop {
            wait(500).await;
            let is_in = vehicle(player_ped()) != 0;
            if is_in != was_in {
                println!(
                    "{}",
                    if is_in {
                        "Got into a vehicle"
                    } else {
                        "Got out of the vehicle"
                    }
                );
                was_in = is_in;
            }
        }
    });

    println!("whereami is running on the client: type /whereami in the F8 console");
}
