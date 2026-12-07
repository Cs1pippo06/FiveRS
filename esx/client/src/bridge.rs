// SPDX-License-Identifier: GPL-3.0-only
//! What the client module takes from the Lua part (client/fivers_bridge.lua):
//! the configuration, the locales, the ESX functions of the shared modules
//! and of esx_lib, the callbacks of esx_lib, and the parts of esx_lib that
//! the client modules call.

use std::cell::RefCell;
use std::rc::Rc;

use fivers::prelude::*;
use fivers::{FuncRef, Value};

use crate::lua::{self, get, truthy};

pub struct Lib {
    pub request_model: FuncRef,
    pub request_anim_dict: FuncRef,
    pub request_weapon_asset: FuncRef,
    pub nui_send: FuncRef,
    pub delete_object: FuncRef,
    pub spawn_local_object: FuncRef,
    pub get_closest_player: FuncRef,
    pub set_vehicle_properties: FuncRef,
    pub start_points_loop: FuncRef,
    pub cache: FuncRef,
    pub get_all_vehicle_models: FuncRef,
}

pub struct Bridge {
    pub config: Value,
    /// The ESX table of the Lua part: the functions of the shared modules
    /// and of esx_lib, which the shared object passes on as they are.
    pub esx: Value,
    translate: FuncRef,
    translate_lower: FuncRef,
    pub trigger_callback: FuncRef,
    pub await_callback: FuncRef,
    pub register_callback: FuncRef,
    pub callback_valid: FuncRef,
    pub lib: Lib,
}

thread_local! {
    static BRIDGE: RefCell<Option<Rc<Bridge>>> = const { RefCell::new(None) };
}

fn need(table: &Value, name: &str) -> Result<FuncRef, String> {
    get(table, name)
        .and_then(lua::func)
        .ok_or_else(|| format!("the Lua bridge has no function {name}"))
}

/// Asks the Lua part for the bridge. Its scripts run before this module,
/// which the manifest lists last, so its export exists when `main` runs.
pub fn load() -> Result<(), String> {
    let resource = crate::resource();
    let table: Value =
        exports::call_export(&resource, "fiversBridge", &()).map_err(|e| e.to_string())?;
    let callback = get(&table, "callback").cloned().unwrap_or(Value::Nil);
    let lib = get(&table, "lib").cloned().unwrap_or(Value::Nil);
    let bridge = Bridge {
        config: get(&table, "config").cloned().unwrap_or_else(lua::empty),
        esx: get(&table, "esx").cloned().unwrap_or_else(lua::empty),
        translate: need(&table, "translate")?,
        translate_lower: need(&table, "translateLower")?,
        trigger_callback: need(&callback, "trigger")?,
        await_callback: need(&callback, "await")?,
        register_callback: need(&callback, "registerCompat")?,
        callback_valid: need(&callback, "isValid")?,
        lib: Lib {
            request_model: need(&lib, "requestModel")?,
            request_anim_dict: need(&lib, "requestAnimDict")?,
            request_weapon_asset: need(&lib, "requestWeaponAsset")?,
            nui_send: need(&lib, "nuiSend")?,
            delete_object: need(&lib, "deleteObject")?,
            spawn_local_object: need(&lib, "spawnLocalObject")?,
            get_closest_player: need(&lib, "getClosestPlayer")?,
            set_vehicle_properties: need(&lib, "setVehicleProperties")?,
            start_points_loop: need(&lib, "startPointsLoop")?,
            cache: need(&lib, "cache")?,
            get_all_vehicle_models: need(&lib, "getAllVehicleModels")?,
        },
    };
    BRIDGE.with(|b| *b.borrow_mut() = Some(Rc::new(bridge)));
    Ok(())
}

pub fn get_bridge() -> Rc<Bridge> {
    BRIDGE.with(|b| b.borrow().clone().expect("the Lua bridge is not loaded"))
}

/// `Config[name]`.
pub fn config_get(name: &str) -> Value {
    BRIDGE.with(|b| {
        b.borrow()
            .as_ref()
            .and_then(|b| get(&b.config, name).cloned())
            .unwrap_or(Value::Nil)
    })
}

/// `Config[name]` as a condition.
pub fn config_bool(name: &str) -> bool {
    truthy(&config_get(name))
}

fn call_translate(f: &FuncRef, key: &str, args: &[Value]) -> String {
    let mut all = Vec::with_capacity(args.len() + 1);
    all.push(lua::s(key));
    all.extend_from_slice(args);
    f.call::<_, Value>(&all)
        .ok()
        .map(|v| lua::tostring(&v))
        .unwrap_or_else(|| key.to_string())
}

/// `TranslateCap(key, ...)`.
pub fn translate(key: &str, args: &[Value]) -> String {
    call_translate(&get_bridge().translate, key, args)
}

/// `Translate(key, ...)`.
pub fn translate_lower(key: &str, args: &[Value]) -> String {
    call_translate(&get_bridge().translate_lower, key, args)
}
