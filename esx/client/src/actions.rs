// SPDX-License-Identifier: GPL-3.0-only
//! The tracking of the ped, the weapon, the pause menu and vehicles
//! (client/modules/actions.lua): the legacy esx: events that resources
//! listen to.

use std::cell::RefCell;

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::Value;

use crate::bridge::{config_bool, get_bridge};
use crate::data;
use crate::lua;
use crate::util::{call_all, i32_of};

struct State {
    in_vehicle: bool,
    entering_vehicle: bool,
    in_pause_menu: bool,
    /// `self.vehicle`: nil, false or the vehicle.
    vehicle: Value,
    /// `self.seat`: nil, false or the seat.
    seat: Value,
    /// The player data that the loops follow (`self.playerData`).
    player_data: Option<u64>,
}

impl Default for State {
    fn default() -> Self {
        State {
            in_vehicle: false,
            entering_vehicle: false,
            in_pause_menu: false,
            vehicle: Value::Nil,
            seat: Value::Nil,
            player_data: None,
        }
    }
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// `print("[DEBUG] ...", ...)` when `Config.EnableDebug` is on.
pub fn debug(what: &str, values: &[Value]) {
    if !config_bool("EnableDebug") {
        return;
    }
    let mut line = format!("[DEBUG] {what}");
    for v in values {
        line.push('\t');
        line.push_str(&lua::tostring(v));
    }
    println!("{line}");
}

fn vehicle() -> Value {
    STATE.with(|s| s.borrow().vehicle.clone())
}

fn seat_ped_is_in() -> i32 {
    let vehicle = i32_of(&vehicle());
    let ped = data::ped();
    for i in -1..=16 {
        if natives::get_ped_in_vehicle_seat(vehicle, i) == ped {
            return i;
        }
    }
    -1
}

/// `Actions:GetVehicleData()`: display name, network id, plate; nils for a
/// vehicle that is gone.
fn vehicle_data() -> (Value, Value, Value) {
    let v = vehicle();
    let handle = i32_of(&v);
    if !natives::does_entity_exist(handle) {
        return (Value::Nil, Value::Nil, Value::Nil);
    }
    let model = natives::get_entity_model(handle);
    let display = natives::get_display_name_from_vehicle_model(model)
        .map(lua::s)
        .unwrap_or(Value::Nil);
    let net_id = if natives::network_get_entity_is_networked(handle) {
        Value::from(natives::veh_to_net(handle))
    } else {
        v
    };
    let plate = natives::get_vehicle_number_plate_text(handle)
        .map(lua::s)
        .unwrap_or(Value::Nil);
    (display, net_id, plate)
}

fn set_vehicle_status() {
    let (vehicle, seat) = STATE.with(|s| {
        let s = s.borrow();
        (s.vehicle.clone(), s.seat.clone())
    });
    data::set("vehicle", vehicle);
    data::set("seat", seat);
}

fn track_pause_menu() {
    let active = natives::is_pause_menu_active();
    let changed = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let changed = active != s.in_pause_menu;
        s.in_pause_menu = active;
        changed
    });
    if changed {
        let _ = events::trigger_event("esx:pauseMenuActive", &(active,));
        debug("Pause menu active:", &[Value::Boolean(active)]);
    }
}

fn enter_vehicle() {
    let seat = Value::from(natives::get_seat_ped_is_trying_to_enter(data::ped()));
    STATE.with(|s| s.borrow_mut().seat = seat.clone());
    let (_, net_id, plate) = vehicle_data();
    STATE.with(|s| s.borrow_mut().entering_vehicle = true);
    let v = vehicle();
    let _ = events::trigger_event(
        "esx:enteringVehicle",
        &(v.clone(), plate.clone(), seat.clone(), net_id.clone()),
    );
    let _ = events::trigger_server_event(
        "esx:enteringVehicle",
        &(plate.clone(), seat.clone(), net_id.clone()),
    );
    set_vehicle_status();
    debug("Entering vehicle:", &[v, plate, seat, net_id]);
}

fn reset_vehicle_data() {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.entering_vehicle = false;
        s.vehicle = Value::Boolean(false);
        s.seat = Value::Boolean(false);
        s.in_vehicle = false;
    });
    set_vehicle_status();
}

fn enter_aborted() {
    reset_vehicle_data();
    let _ = events::trigger_event("esx:enteringVehicleAborted", &());
    let _ = events::trigger_server_event("esx:enteringVehicleAborted", &());
    debug("Entering vehicle aborted", &[]);
}

fn warp_enter() {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.entering_vehicle = false;
        s.in_vehicle = true;
    });
    let seat = Value::from(seat_ped_is_in());
    STATE.with(|s| s.borrow_mut().seat = seat.clone());
    let (display, net_id, plate) = vehicle_data();
    set_vehicle_status();
    let v = vehicle();
    let _ = events::trigger_event(
        "esx:enteredVehicle",
        &(
            v.clone(),
            plate.clone(),
            seat.clone(),
            display.clone(),
            net_id.clone(),
        ),
    );
    let _ = events::trigger_server_event(
        "esx:enteredVehicle",
        &(plate.clone(), seat.clone(), display.clone(), net_id.clone()),
    );
    debug("Entered vehicle:", &[v, plate, seat, display, net_id]);
}

fn exit_vehicle() {
    let current = natives::get_vehicle_ped_is_in(data::ped(), false);
    let v = vehicle();
    if !crate::util::lua_eq(&Value::from(current), &v) || data::is_dead() {
        let (display, net_id, plate) = vehicle_data();
        let seat = STATE.with(|s| s.borrow().seat.clone());
        let _ = events::trigger_event(
            "esx:exitedVehicle",
            &(
                v.clone(),
                plate.clone(),
                seat.clone(),
                display.clone(),
                net_id.clone(),
            ),
        );
        let _ = events::trigger_server_event(
            "esx:exitedVehicle",
            &(plate.clone(), seat.clone(), display.clone(), net_id.clone()),
        );
        debug("Exited vehicle:", &[v, plate, seat, display, net_id]);
        reset_vehicle_data();
    }
}

fn track_seat() {
    if !STATE.with(|s| s.borrow().in_vehicle) {
        return;
    }
    let new_seat = Value::from(seat_ped_is_in());
    let changed = STATE.with(|s| {
        let mut s = s.borrow_mut();
        if crate::util::lua_eq(&new_seat, &s.seat) {
            false
        } else {
            s.seat = new_seat.clone();
            true
        }
    });
    if changed {
        data::set("seat", new_seat.clone());
        let _ = events::trigger_event("esx:vehicleSeatChanged", &(new_seat.clone(),));
        debug("Vehicle seat changed:", &[new_seat]);
    }
}

fn track_vehicle() {
    let (in_vehicle, entering) = STATE.with(|s| {
        let s = s.borrow();
        (s.in_vehicle, s.entering_vehicle)
    });
    let ped = data::ped();
    if !in_vehicle && !data::is_dead() {
        let temp = natives::get_vehicle_ped_is_trying_to_enter(ped);
        if natives::does_entity_exist(temp) && !entering {
            STATE.with(|s| s.borrow_mut().vehicle = Value::from(temp));
            enter_vehicle();
        } else if !natives::does_entity_exist(temp)
            && !natives::is_ped_in_any_vehicle(ped, true)
            && entering
        {
            enter_aborted();
        } else if natives::is_ped_in_any_vehicle(ped, false) {
            let v = natives::get_vehicle_ped_is_in(ped, false);
            STATE.with(|s| s.borrow_mut().vehicle = Value::from(v));
            warp_enter();
        }
    } else if in_vehicle {
        exit_vehicle();
        track_seat();
    }
}

fn slow_loop() {
    let generation = data::generation();
    spawn(async move {
        while data::is_loaded() && data::generation() == generation {
            track_pause_menu();
            track_vehicle();
            wait(500).await;
        }
    });
}

/// `Actions:TrackPedCoordsOnce()`: once the player is loaded,
/// `ESX.PlayerData.coords` stops being a stored value (the original reads
/// the ped's position instead, which other resources never receive).
fn track_ped_coords_once() {
    let generation = data::generation();
    spawn(async move {
        while !data::is_loaded() {
            if data::generation() != generation {
                return;
            }
            wait(250).await;
        }
        if data::generation() != generation {
            return;
        }
        data::with_mut(|d| lua::set(d, "coords", Value::Nil));
    });
}

/// `Actions:Init()`.
pub fn init() {
    let cached = call_all(&get_bridge().lib.cache, &()).unwrap_or_default();
    data::set("ped", cached.first().cloned().unwrap_or(Value::Nil));
    data::set("weapon", cached.get(1).cloned().unwrap_or(Value::Nil));

    let generation = data::generation();
    if !data::is_loaded() || STATE.with(|s| s.borrow().player_data) == Some(generation) {
        return;
    }
    STATE.with(|s| s.borrow_mut().player_data = Some(generation));
    slow_loop();
    track_ped_coords_once();
}

pub fn register() {
    events::on("xLib:cache:ped", |ped: Value| {
        data::set("ped", ped.clone());
        let _ = events::trigger_event("esx:playerPedChanged", &(ped.clone(),));
        debug("Player ped changed:", &[ped]);
    });
    events::on("xLib:cache:weapon", |weapon: Value| {
        data::set("weapon", weapon.clone());
        let _ = events::trigger_event("esx:weaponChanged", &(weapon.clone(),));
        debug("Weapon changed:", &[weapon]);
    });
    init();
}
