// SPDX-License-Identifier: GPL-3.0-only
//! The weapons of `Config.Weapons`, as shared/modules/weapons.lua looks them
//! up: by name and by hash.

use std::cell::RefCell;
use std::collections::HashMap;

use fivers::{joaat, Value};

use crate::bridge::config_get;
use crate::lua::{self, get, str_of};

#[derive(Default)]
struct Weapons {
    by_name: HashMap<String, Value>,
    by_hash: HashMap<u32, Value>,
}

thread_local! {
    static WEAPONS: RefCell<Weapons> = RefCell::new(Weapons::default());
}

/// Indexes `Config.Weapons`, as the thread of weapons.lua does when it
/// starts.
pub fn load() {
    let mut w = Weapons::default();
    for (_, weapon) in lua::pairs(&config_get("Weapons")) {
        if let Some(name) = get(weapon, "name").and_then(str_of) {
            w.by_name.insert(name.to_string(), weapon.clone());
            w.by_hash.insert(joaat(name), weapon.clone());
        }
    }
    WEAPONS.with(|cell| *cell.borrow_mut() = w);
}

/// `ESX.GetWeaponFromHash(hash)`.
pub fn from_hash(hash: u32) -> Option<Value> {
    WEAPONS.with(|w| w.borrow().by_hash.get(&hash).cloned())
}

/// `ESX.GetWeaponComponent(weaponName, component)`: the component, None
/// for one the weapon does not have, an error for a weapon that is not in
/// the configuration.
pub fn component(weapon: &str, component: &Value) -> Result<Option<Value>, String> {
    let upper = weapon.to_uppercase();
    let found = WEAPONS.with(|w| w.borrow().by_name.get(&upper).cloned());
    let Some(weapon) = found else {
        return Err("Invalid weapon name!".to_string());
    };
    let wanted = str_of(component);
    Ok(get(&weapon, "components").and_then(|list| {
        lua::ipairs(list)
            .into_iter()
            .find(|c| wanted.is_some() && get(c, "name").and_then(str_of) == wanted)
            .cloned()
    }))
}

/// The hash of a component, as `component.hash` reads it: an error when
/// the weapon has no such component.
pub fn component_hash(weapon: &str, name: &Value) -> Result<u32, String> {
    let component = component(weapon, name)?.ok_or("attempt to index a nil value")?;
    match get(&component, "hash") {
        Some(Value::String(s)) => Ok(joaat(s.as_str().unwrap_or(""))),
        Some(v) => Ok(lua::Num::of(v).map(|n| n.f() as i64 as u32).unwrap_or(0)),
        None => Ok(0),
    }
}
