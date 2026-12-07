// SPDX-License-Identifier: GPL-3.0-only
//! `ESX.PlayerData` and its functions (client/modules/player/data.lua), and
//! the state of client/main.lua: `ESX.PlayerLoaded`, `playerId`, `serverId`.

use std::cell::{Cell, RefCell};

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::Value;

use crate::bridge::config_bool;
use crate::lua::{self, get, str_of};
use crate::util::{is_table, lua_eq};

thread_local! {
    static DATA: RefCell<Value> = RefCell::new(lua::empty());
    /// Which table `ESX.PlayerData` is: Lua compares the table itself
    /// (`ESX.PlayerData == playerData`), a new one has a new number.
    static GENERATION: Cell<u64> = const { Cell::new(0) };
    static LOADED: Cell<bool> = const { Cell::new(false) };
    static PLAYER_ID: Cell<i32> = const { Cell::new(0) };
    static SERVER_ID: Cell<i32> = const { Cell::new(0) };
}

pub fn init() {
    let id = natives::player_id();
    PLAYER_ID.with(|p| p.set(id));
    SERVER_ID.with(|s| s.set(natives::get_player_server_id(id)));
}

pub fn player_id() -> i32 {
    PLAYER_ID.with(Cell::get)
}

pub fn server_id() -> i32 {
    SERVER_ID.with(Cell::get)
}

pub fn is_loaded() -> bool {
    LOADED.with(Cell::get)
}

pub fn set_loaded(loaded: bool) {
    LOADED.with(|l| l.set(loaded));
}

/// `ESX.PlayerData = data`: a new table.
pub fn replace(data: Value) {
    let data = if is_table(&data) { data } else { lua::empty() };
    DATA.with(|d| *d.borrow_mut() = data);
    GENERATION.with(|g| g.set(g.get() + 1));
}

pub fn generation() -> u64 {
    GENERATION.with(Cell::get)
}

/// `ESX.PlayerData` as other resources receive it.
pub fn snapshot() -> Value {
    DATA.with(|d| d.borrow().clone())
}

/// `ESX.PlayerData[key]`.
pub fn get_field(key: &str) -> Value {
    DATA.with(|d| get(&d.borrow(), key).cloned().unwrap_or(Value::Nil))
}

/// Changes `ESX.PlayerData` in place, without the event of SetPlayerData.
pub fn with_mut<T>(f: impl FnOnce(&mut Value) -> T) -> T {
    DATA.with(|d| f(&mut d.borrow_mut()))
}

/// `ESX.PlayerData.ped`, as a number for natives (nil is 0).
pub fn ped() -> i32 {
    crate::util::i32_of(&get_field("ped"))
}

/// Whether `ESX.PlayerData.ped` is set.
pub fn has_ped() -> bool {
    !get_field("ped").is_nil() && get_field("ped") != Value::Boolean(false)
}

/// `ESX.PlayerData.dead`.
pub fn is_dead() -> bool {
    lua::truthy(&get_field("dead"))
}

/// `ESX.SetPlayerData(key, val)`.
pub fn set(key: &str, val: Value) {
    let current = DATA.with(|d| {
        let mut d = d.borrow_mut();
        let current = get(&d, key).cloned().unwrap_or(Value::Nil);
        lua::set(&mut d, key, val.clone());
        current
    });
    if key != "loadout" && (is_table(&val) || !lua_eq(&val, &current)) {
        let _ = events::trigger_event("esx:setPlayerData", &(key, val, current));
    }
}

/// `ESX.SearchInventory(items, count)`.
pub fn search_inventory(items: &Value, count: bool) -> Value {
    let (single, mut wanted): (Option<Value>, Vec<Value>) = match items {
        Value::String(_) => (Some(items.clone()), vec![items.clone()]),
        _ => (None, lua::ipairs(items).into_iter().cloned().collect()),
    };
    let inventory = get_field("inventory");
    let mut data: Vec<(Value, Value)> = Vec::new();
    for entry in lua::ipairs(&inventory) {
        let name = get(entry, "name").cloned().unwrap_or(Value::Nil);
        if let Some(i) = wanted.iter().position(|w| lua_eq(w, &name)) {
            let key = wanted.remove(i);
            let value = if count {
                get(entry, "count").cloned().unwrap_or(Value::Nil)
            } else {
                entry.clone()
            };
            data.retain(|(k, _)| !lua_eq(k, &key));
            data.push((key, value));
        }
        if wanted.is_empty() {
            break;
        }
    }
    if count {
        for key in wanted {
            data.retain(|(k, _)| !lua_eq(k, &key));
            data.push((key, Value::from(0)));
        }
    }
    match single {
        Some(item) => data
            .into_iter()
            .find(|(k, _)| lua_eq(k, &item))
            .map(|(_, v)| v)
            .unwrap_or(Value::Nil),
        None if data.is_empty() => lua::empty(),
        None => Value::Map(data),
    }
}

/// `ESX.GetAccount(account)`.
pub fn get_account(account: &Value) -> Value {
    let accounts = get_field("accounts");
    lua::ipairs(&accounts)
        .into_iter()
        .find(|a| get(a, "name").is_some_and(|n| lua_eq(n, account)))
        .cloned()
        .unwrap_or(Value::Nil)
}

/// `ESX.ShowInventory()`.
pub fn show_inventory() -> Result<(), String> {
    if !config_bool("EnableDefaultInventory") {
        return Ok(());
    }
    exports::call_export::<_, Value>("esx_inventory", "ShowInventory", &())
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// The entry of the inventory with this name, and its index.
pub fn inventory_index(name: &str) -> Option<usize> {
    let inventory = get_field("inventory");
    lua::ipairs(&inventory)
        .into_iter()
        .position(|e| get(e, "name").and_then(str_of) == Some(name))
}
