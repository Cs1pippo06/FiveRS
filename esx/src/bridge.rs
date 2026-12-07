// SPDX-License-Identifier: GPL-3.0-only
//! What es_extended takes from its Lua part (server/fivers_bridge.lua): the
//! configuration, the locales, the ESX functions of the shared modules and
//! of esx_lib, and the callback system of esx_lib.

use std::cell::RefCell;
use std::rc::Rc;

use fivers::prelude::*;
use fivers::{FuncRef, Value};

use crate::lua::{self, get, str_of, truthy};

pub struct Bridge {
    pub config: Value,
    /// The ESX table of the Lua part: functions of the shared modules and of
    /// esx_lib, which the shared object passes on as they are.
    pub esx: Value,
    translate: FuncRef,
    translate_lower: FuncRef,
    /// `xLib.schema[name](...)`, for the migrations of the database.
    pub schema: FuncRef,
    /// `xLib.vehiclePlate.normalize`.
    pub normalize_plate: FuncRef,
    pub register_callback: FuncRef,
    pub trigger_callback: FuncRef,
    pub await_callback: FuncRef,
    pub callback_valid: FuncRef,
    pub catalog_ready: FuncRef,
    pub is_enhanced: bool,
    pub version: String,
}

thread_local! {
    static BRIDGE: RefCell<Option<Rc<Bridge>>> = const { RefCell::new(None) };
}

fn need(table: &Value, name: &str) -> Result<FuncRef, String> {
    get(table, name)
        .and_then(lua::func)
        .ok_or_else(|| format!("the Lua bridge has no function {name}"))
}

/// Asks the Lua part for the bridge. Its script runs before the module, so
/// its export exists when `main` runs.
pub fn load() -> Result<(), String> {
    let resource = crate::resource();
    let table: Value =
        exports::call_export(&resource, "fiversBridge", &()).map_err(|e| e.to_string())?;
    let callback = get(&table, "callback").cloned().unwrap_or(Value::Nil);
    let bridge = Bridge {
        config: get(&table, "config").cloned().unwrap_or_else(lua::empty),
        esx: get(&table, "esx").cloned().unwrap_or_else(lua::empty),
        translate: need(&table, "translate")?,
        translate_lower: need(&table, "translateLower")?,
        schema: need(&table, "schema")?,
        normalize_plate: need(&table, "normalizePlate")?,
        register_callback: need(&callback, "registerCompat")?,
        trigger_callback: need(&callback, "trigger")?,
        await_callback: need(&callback, "await")?,
        callback_valid: need(&callback, "isValid")?,
        catalog_ready: need(&table, "catalogReady")?,
        is_enhanced: get(&table, "isEnhanced").is_some_and(truthy),
        version: get(&table, "version")
            .and_then(str_of)
            .unwrap_or("")
            .to_string(),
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
