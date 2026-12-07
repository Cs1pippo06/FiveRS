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
//! The natives are those of the game client, `fivers::natives::client`,
//! which the `client` feature of the crate adds.

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::Vector3;

fn player_ped() -> i32 {
    natives::player_ped_id()
}

/// The vehicle the ped is in, or 0.
fn vehicle(ped: i32) -> i32 {
    natives::get_vehicle_ped_is_in(ped, false)
}

/// The street at a position: a native with two out-parameters, then a
/// string native.
fn street(at: Vector3) -> String {
    let (street, _crossing) = natives::get_street_name_at_coord(at.x, at.y, at.z);
    natives::get_street_name_from_hash_key(street).unwrap_or_default()
}

fn where_am_i() {
    let ped = player_ped();
    let position = natives::get_entity_coords(ped, true);
    let street = street(position);
    println!(
        "You are at {:.1} {:.1} {:.1}, heading {:.0}°, on {}",
        position.x,
        position.y,
        position.z,
        natives::get_entity_heading(ped),
        if street.is_empty() {
            "no street"
        } else {
            &street
        }
    );
    let car = vehicle(ped);
    if car != 0 {
        println!(
            "In a vehicle at {:.0} km/h",
            natives::get_entity_speed(car) * 3.6
        );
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
