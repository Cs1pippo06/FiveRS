// SPDX-License-Identifier: GPL-3.0-only
//! The game adjustments of the configuration (client/modules/adjustments):
//! HUD, combat, vehicles, the world, the population, Discord presence.

use std::cell::Cell;

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::{joaat, StateBag, Value};

use crate::bridge::{config_bool, config_get};
use crate::data;
use crate::lua::{self, get, tostring, truthy, Num};
use crate::util::{f32_of, i32_of, script_error};

#[derive(Clone, Copy, Default)]
struct Density {
    ped: Option<f32>,
    vehicle: Option<f32>,
    random_vehicle: Option<f32>,
}

thread_local! {
    /// The population override of the server, `esx:populationDensity`.
    static DENSITY: Cell<Option<Density>> = const { Cell::new(None) };
    static SEAT_SHUFFLE: Cell<bool> = const { Cell::new(false) };
    static DISABLE_RADIO: Cell<bool> = const { Cell::new(false) };
}

fn update_population_density(value: &Value) {
    if !matches!(value, Value::Map(_) | Value::Array(_)) {
        DENSITY.with(|d| d.set(None));
        return;
    }
    let read = |key: &str| {
        get(value, key)
            .and_then(Num::of)
            .map(|n| n.f())
            .filter(|m| !m.is_nan() && *m >= 0.0 && *m <= 1.0)
            .map(|m| m as f32)
    };
    DENSITY.with(|d| {
        d.set(Some(Density {
            ped: read("pedDensity"),
            vehicle: read("vehicleDensity"),
            random_vehicle: read("randomVehicleDensity"),
        }))
    });
}

fn multiplier(name: &str) -> f32 {
    f32_of(get(&config_get("Multipliers"), name).unwrap_or(&Value::Nil))
}

fn remove_hud_components() {
    let components = config_get("RemoveHudComponents");
    for i in 1..=lua::len(&components) {
        if lua::get_key(&components, &Value::from(i as i64)).is_some_and(truthy) {
            natives::set_hud_component_size(i as i32, 0.0, 0.0);
            natives::set_hud_component_position(i as i32, 900.0, 900.0);
        }
    }
}

fn ammo_and_vehicle_rewards() {
    if !config_bool("DisableDisplayAmmo") && !config_bool("DisableVehicleRewards") {
        return;
    }
    spawn(async {
        while data::is_loaded() {
            if config_bool("DisableDisplayAmmo") {
                natives::display_ammo_this_frame(false);
            }
            if config_bool("DisableVehicleRewards") {
                natives::disable_player_vehicle_rewards(data::player_id());
            }
            wait(0).await;
        }
    });
}

fn seat_shuffle() {
    if config_bool("DisableVehicleSeatShuff") && !SEAT_SHUFFLE.with(Cell::get) {
        SEAT_SHUFFLE.with(|s| s.set(true));
        events::on(
            "esx:enteredVehicle",
            |vehicle: Value, _plate: Value, seat: Value| {
                if Num::of(&seat).is_some_and(|s| s.f() > -1.0) {
                    natives::set_ped_into_vehicle(data::ped(), i32_of(&vehicle), i32_of(&seat));
                    natives::set_ped_config_flag(data::ped(), 184, true);
                }
            },
        );
    }
}

fn disable_radio() {
    let components = config_get("RemoveHudComponents");
    if lua::get_key(&components, &Value::from(16)).is_some_and(truthy)
        && !DISABLE_RADIO.with(Cell::get)
    {
        DISABLE_RADIO.with(|s| s.set(true));
        events::on("esx:enteredVehicle", |vehicle: Value| {
            natives::set_veh_radio_station(i32_of(&vehicle), "OFF");
            natives::set_user_radio_control_enabled(false);
        });
    }
}

const SCENARIO_TYPES: [&str; 50] = [
    "WORLD_VEHICLE_ATTRACTOR",
    "WORLD_VEHICLE_AMBULANCE",
    "WORLD_VEHICLE_BICYCLE_BMX",
    "WORLD_VEHICLE_BICYCLE_BMX_BALLAS",
    "WORLD_VEHICLE_BICYCLE_BMX_FAMILY",
    "WORLD_VEHICLE_BICYCLE_BMX_HARMONY",
    "WORLD_VEHICLE_BICYCLE_BMX_VAGOS",
    "WORLD_VEHICLE_BICYCLE_MOUNTAIN",
    "WORLD_VEHICLE_BICYCLE_ROAD",
    "WORLD_VEHICLE_BIKE_OFF_ROAD_RACE",
    "WORLD_VEHICLE_BIKER",
    "WORLD_VEHICLE_BOAT_IDLE",
    "WORLD_VEHICLE_BOAT_IDLE_ALAMO",
    "WORLD_VEHICLE_BOAT_IDLE_MARQUIS",
    "WORLD_VEHICLE_BROKEN_DOWN",
    "WORLD_VEHICLE_BUSINESSMEN",
    "WORLD_VEHICLE_HELI_LIFEGUARD",
    "WORLD_VEHICLE_CLUCKIN_BELL_TRAILER",
    "WORLD_VEHICLE_CONSTRUCTION_SOLO",
    "WORLD_VEHICLE_CONSTRUCTION_PASSENGERS",
    "WORLD_VEHICLE_DRIVE_PASSENGERS",
    "WORLD_VEHICLE_DRIVE_PASSENGERS_LIMITED",
    "WORLD_VEHICLE_DRIVE_SOLO",
    "WORLD_VEHICLE_FIRE_TRUCK",
    "WORLD_VEHICLE_EMPTY",
    "WORLD_VEHICLE_MARIACHI",
    "WORLD_VEHICLE_MECHANIC",
    "WORLD_VEHICLE_MILITARY_PLANES_BIG",
    "WORLD_VEHICLE_MILITARY_PLANES_SMALL",
    "WORLD_VEHICLE_PARK_PARALLEL",
    "WORLD_VEHICLE_PARK_PERPENDICULAR_NOSE_IN",
    "WORLD_VEHICLE_PASSENGER_EXIT",
    "WORLD_VEHICLE_POLICE_BIKE",
    "WORLD_VEHICLE_POLICE_CAR",
    "WORLD_VEHICLE_POLICE",
    "WORLD_VEHICLE_POLICE_NEXT_TO_CAR",
    "WORLD_VEHICLE_QUARRY",
    "WORLD_VEHICLE_SALTON",
    "WORLD_VEHICLE_SALTON_DIRT_BIKE",
    "WORLD_VEHICLE_SECURITY_CAR",
    "WORLD_VEHICLE_STREETRACE",
    "WORLD_VEHICLE_TOURBUS",
    "WORLD_VEHICLE_TOURIST",
    "WORLD_VEHICLE_TANDL",
    "WORLD_VEHICLE_TRACTOR",
    "WORLD_VEHICLE_TRACTOR_BEACH",
    "WORLD_VEHICLE_TRUCK_LOGS",
    "WORLD_VEHICLE_TRUCKS_TRAILERS",
    "WORLD_VEHICLE_DISTANT_EMPTY_GROUND",
    "WORLD_HUMAN_PAPARAZZI",
];

fn multipliers() {
    spawn(async {
        while data::is_loaded() {
            let density = DENSITY.with(Cell::get);
            let ped = density.and_then(|d| d.ped);
            let vehicle = density.and_then(|d| d.vehicle);
            let random = density.and_then(|d| d.random_vehicle);
            natives::set_ped_density_multiplier_this_frame(
                ped.unwrap_or_else(|| multiplier("pedDensity")),
            );
            natives::set_scenario_ped_density_multiplier_this_frame(
                ped.unwrap_or_else(|| multiplier("scenarioPedDensityInterior")),
                ped.unwrap_or_else(|| multiplier("scenarioPedDensityExterior")),
            );
            natives::set_ambient_vehicle_range_multiplier_this_frame(multiplier(
                "ambientVehicleRange",
            ));
            natives::set_parked_vehicle_density_multiplier_this_frame(
                vehicle.unwrap_or_else(|| multiplier("parkedVehicleDensity")),
            );
            natives::set_random_vehicle_density_multiplier_this_frame(
                random.unwrap_or_else(|| multiplier("randomVehicleDensity")),
            );
            natives::set_vehicle_density_multiplier_this_frame(
                vehicle.unwrap_or_else(|| multiplier("vehicleDensity")),
            );
            wait(0).await;
        }
    });
}

/// The placeholders of the Discord presence.
fn placeholder(name: &str) -> Result<String, String> {
    Ok(match name {
        "server_name" => natives::get_convar("sv_projectName", "ESX-Framework").unwrap_or_default(),
        "server_endpoint" => {
            natives::get_current_server_endpoint().unwrap_or_else(|| "localhost:30120".to_string())
        }
        "server_players" => {
            let count: Option<Value> = StateBag::global()
                .get("playerCount")
                .map_err(|e| e.to_string())?;
            count
                .map(|c| tostring(&c))
                .unwrap_or_else(|| "0".to_string())
        }
        "server_maxplayers" => natives::get_convar_int("sv_maxClients", 48).to_string(),
        "player_name" => {
            natives::get_player_name(data::player_id()).unwrap_or_else(|| "nil".to_string())
        }
        "player_rp_name" => {
            let name = data::get_field("name");
            if truthy(&name) {
                tostring(&name)
            } else {
                "John Doe".to_string()
            }
        }
        "player_id" => data::server_id().to_string(),
        "player_street" => {
            if !data::has_ped() {
                return Ok("Unknown".to_string());
            }
            let c = natives::get_entity_coords(data::ped(), false);
            let (street, _) = natives::get_street_name_at_coord(c.x, c.y, c.z);
            natives::get_street_name_from_hash_key(street).unwrap_or_else(|| "Unknown".to_string())
        }
        _ => String::new(),
    })
}

const PLACEHOLDERS: [&str; 8] = [
    "server_name",
    "server_endpoint",
    "server_players",
    "server_maxplayers",
    "player_name",
    "player_rp_name",
    "player_id",
    "player_street",
];

fn replace_placeholders(text: &str) -> String {
    let mut text = text.to_string();
    for name in PLACEHOLDERS {
        let value = placeholder(name).unwrap_or_else(|e| {
            println!("[^1ERROR^7] Failed to execute placeholder: ^5{name}^7\n{e}");
            "Unknown".to_string()
        });
        text = text.replace(&format!("{{{name}}}"), &value);
    }
    text
}

fn discord_presence() {
    let activity = config_get("DiscordActivity");
    let app_id = get(&activity, "appId").cloned().unwrap_or(Value::Nil);
    if Num::of(&app_id).is_some_and(|n| n.f() == 0.0) {
        return;
    }
    spawn(async move {
        while data::is_loaded() {
            let field = |k: &str| get(&activity, k).cloned().unwrap_or(Value::Nil);
            natives::set_discord_app_id(tostring(&app_id));
            natives::set_rich_presence(replace_placeholders(&tostring(&field("presence"))));
            natives::set_discord_rich_presence_asset(tostring(&field("assetName")));
            natives::set_discord_rich_presence_asset_text(replace_placeholders(&tostring(&field(
                "assetText",
            ))));
            let buttons = field("buttons");
            for (i, button) in lua::ipairs(&buttons).into_iter().enumerate() {
                let label = get(button, "label").map(tostring).unwrap_or_default();
                let url =
                    replace_placeholders(&get(button, "url").map(tostring).unwrap_or_default());
                natives::set_discord_rich_presence_action(i as i32, label, url);
            }
            wait(
                Num::of(&field("refresh"))
                    .map(|n| n.f().max(0.0) as u32)
                    .unwrap_or(0),
            )
            .await;
        }
    });
}

/// `Adjustments:Load()`, once the player is loaded.
pub fn load() {
    remove_hud_components();
    if config_bool("DisableAimAssist") {
        natives::set_player_targeting_mode(3);
    }
    if config_bool("DisableNPCDrops") {
        for pickup in [
            "PICKUP_WEAPON_CARBINERIFLE",
            "PICKUP_WEAPON_PISTOL",
            "PICKUP_WEAPON_PUMPSHOTGUN",
        ] {
            natives::toggle_use_pickups_for_player(data::player_id(), joaat(pickup), false);
        }
    }
    seat_shuffle();
    if config_bool("DisableHealthRegeneration") {
        natives::set_player_health_recharge_multiplier(data::player_id(), 0.0);
    }
    ammo_and_vehicle_rewards();
    if config_bool("EnablePVP") {
        natives::set_can_attack_friendly(data::ped(), true, false);
        natives::network_set_friendly_fire_option(true);
    }
    if config_bool("DisableDispatchServices") {
        for i in 1..=15 {
            natives::enable_dispatch_service(i, false);
        }
        natives::set_audio_flag("PoliceScannerDisabled", true);
    }
    if config_bool("DisableScenarios") {
        for scenario in SCENARIO_TYPES {
            natives::set_scenario_type_enabled(scenario, false);
        }
    }
    natives::set_default_vehicle_number_plate_text_pattern(
        -1,
        tostring(&config_get("CustomAIPlates")),
    );
    discord_presence();
    if !config_bool("EnableWantedLevel") {
        natives::clear_player_wanted_level(data::player_id());
        natives::set_max_wanted_level(0);
    }
    disable_radio();
    multipliers();
}

pub fn register() {
    let handler = fivers::state::on_change(
        Some("esx:populationDensity"),
        Some("global"),
        |_bag: Value, _key: Value, value: Value| update_population_density(&value),
    );
    if let Err(e) = handler {
        script_error("client/modules/adjustments/world.lua", &e.to_string());
    }
    let current: Option<Value> = StateBag::global()
        .get("esx:populationDensity")
        .ok()
        .flatten();
    update_population_density(&current.unwrap_or(Value::Nil));
}
