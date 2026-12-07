// SPDX-License-Identifier: GPL-3.0-only
//! The weapons of `Config.Weapons` (shared/modules/weapons.lua).

use fivers::Value;

use crate::bridge::config_get;
use crate::lua::{self, get, str_of, tostring};

const INVALID: &str = "Invalid weapon name!";

/// `ESX.GetWeapon(name)`: the table of the weapon, an error for a name
/// that is not in the configuration, as the assert of the original.
pub fn weapon(name: &Value) -> Result<Value, String> {
    let Some(name) = str_of(name) else {
        return Err(format!(
            "bad argument #1 to 'upper' (string expected, got {})",
            lua::type_name(name)
        ));
    };
    let upper = name.to_uppercase();
    let weapons = config_get("Weapons");
    lua::pairs(&weapons)
        .into_iter()
        .map(|(_, w)| w)
        .find(|w| get(w, "name").and_then(str_of) == Some(upper.as_str()))
        .cloned()
        .ok_or_else(|| INVALID.to_string())
}

/// `ESX.GetWeaponLabel(name)`.
pub fn label(name: &Value) -> Result<Value, String> {
    let w = weapon(name)?;
    Ok(get(&w, "label").cloned().unwrap_or_else(|| lua::s("")))
}

/// `ESX.GetWeaponComponent(weaponName, component)`.
pub fn component(name: &Value, component: &Value) -> Result<Option<Value>, String> {
    let w = weapon(name)?;
    let wanted = tostring(component);
    Ok(get(&w, "components").and_then(|list| {
        lua::ipairs(list)
            .into_iter()
            .find(|c| {
                get(c, "name").map(tostring).as_deref() == Some(wanted.as_str())
                    && str_of(component).is_some()
            })
            .cloned()
    }))
}
