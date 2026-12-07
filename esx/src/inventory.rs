// SPDX-License-Identifier: GPL-3.0-only
//! The inventory events of the clients and the pickups on the ground
//! (server/modules/inventory/*), when ESX keeps its own inventory.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use fivers::natives::server as natives;
use fivers::prelude::*;
use fivers::Value;

use crate::bridge::{config_bool, config_get};
use crate::lua::{self, get, obj, s, str_of, tostring, truthy, Num};
use crate::player::{self, P};
use crate::util::{
    add_limiter, consume_rate, distance, entity_xyz, group_digits, method, method1, notify,
    player_name, players_in_area, script_error, tr, trigger_clients, vector3, xyz,
};
use crate::weapons;

// --- checks of the events ---------------------------------------------------------------

/// `Core.InventoryEvents.GetPositiveCount(count)`.
fn positive_count(count: &Value) -> Option<Num> {
    let n = Num::parse(count)?;
    let n = lua::round(n);
    if n.lt(Num::Int(1)) {
        return None;
    }
    Some(n)
}

fn warn_invalid_transfer(id: i64) {
    println!(
        "[^3WARNING^7] Player Detected Cheating: ^5{}^7",
        player_name(id)
    );
}

/// `Core.InventoryEvents.GetTransferPlayers(playerId, target)`.
fn transfer_players(id: i64, target: &Value) -> Option<(P, P)> {
    let target = crate::util::player_id_of(target)?;
    let from = player::get_player(id)?;
    let to = player::get_player(target)?;
    let (a, b) = (
        natives::get_player_ped(id.to_string()),
        natives::get_player_ped(target.to_string()),
    );
    if a == 0 || b == 0 {
        return None;
    }
    if natives::get_player_routing_bucket(id.to_string())
        != natives::get_player_routing_bucket(target.to_string())
    {
        return None;
    }
    let range = Num::of(&config_get("DistanceGive"))
        .map(Num::f)
        .unwrap_or(0.0);
    if distance(entity_xyz(a), entity_xyz(b)) > range {
        return None;
    }
    Some((from, to))
}

/// `Core.InventoryEvents.IsAccountTransferable(accountName)`.
fn account_transferable(name: &str) -> bool {
    get(&config_get("Accounts"), name)
        .is_some_and(|a| get(a, "transferable") != Some(&Value::Boolean(false)))
}

fn valid_name(name: &Value) -> Option<String> {
    str_of(name)
        .filter(|n| !n.is_empty() && n.len() <= 100)
        .map(str::to_string)
}

fn num(value: Option<&Value>) -> f64 {
    value.and_then(Num::of).map(Num::f).unwrap_or(0.0)
}

fn name_of(p: &P) -> Value {
    p.borrow().name.clone()
}

/// The weapon of a player: `local _, weapon = xPlayer.getWeapon(name)`.
fn player_weapon(p: &P, name: &str) -> Option<Value> {
    let mut values = method(p, "getWeapon", &[s(name)]).into_iter();
    values.nth(1).filter(|w| !w.is_nil())
}

// --- the events -------------------------------------------------------------------------

fn give(id: i64, target: Value, kind: Value, item: Value, count: Value) {
    let Some(item) = valid_name(&item) else {
        return;
    };
    if !consume_rate("give", id) {
        return;
    }
    let kind = str_of(&kind).unwrap_or("");
    if !matches!(
        kind,
        "item_standard" | "item_account" | "item_weapon" | "item_ammo"
    ) {
        return;
    }
    let Some((from, to)) = transfer_players(id, &target) else {
        return warn_invalid_transfer(id);
    };
    match kind {
        "item_standard" => {
            let count = positive_count(&count);
            let source_item = method1(&from, "getInventoryItem", &[s(item.as_str())]);
            if source_item.is_nil()
                || get(&source_item, "canRemove") == Some(&Value::Boolean(false))
            {
                return;
            }
            let Some(count) = count.filter(|c| {
                !Num::of(get(&source_item, "count").unwrap_or(&Value::Nil))
                    .is_some_and(|have| have.lt(*c))
            }) else {
                return notify(&from, tr("imp_invalid_quantity", &[]));
            };
            if !truthy(&method1(
                &to,
                "canCarryItem",
                &[s(item.as_str()), count.value()],
            )) {
                return notify(&from, tr("ex_inv_lim", &[name_of(&to)]));
            }
            method(
                &from,
                "removeInventoryItem",
                &[s(item.as_str()), count.value()],
            );
            method(&to, "addInventoryItem", &[s(item.as_str()), count.value()]);
            let label = get(&source_item, "label").cloned().unwrap_or(Value::Nil);
            notify(
                &from,
                tr("gave_item", &[count.value(), label.clone(), name_of(&to)]),
            );
            notify(
                &to,
                tr("received_item", &[count.value(), label, name_of(&from)]),
            );
        }
        "item_account" => {
            let count = positive_count(&count);
            let account = method1(&from, "getAccount", &[s(item.as_str())]);
            let money = get(&account, "money").and_then(Num::of);
            let Some(count) = count.filter(|c| {
                !account.is_nil() && money.is_some_and(|m| !m.lt(*c)) && account_transferable(&item)
            }) else {
                return notify(&from, tr("imp_invalid_amount", &[]));
            };
            method(
                &from,
                "removeAccountMoney",
                &[
                    s(item.as_str()),
                    count.value(),
                    s(format!("Gave to {}", tostring(&name_of(&to)))),
                ],
            );
            method(
                &to,
                "addAccountMoney",
                &[
                    s(item.as_str()),
                    count.value(),
                    s(format!("Received from {}", tostring(&name_of(&from)))),
                ],
            );
            let label = get(&account, "label").cloned().unwrap_or(Value::Nil);
            let amount = group_digits(&count.value());
            notify(
                &from,
                tr(
                    "gave_account_money",
                    &[amount.clone(), label.clone(), name_of(&to)],
                ),
            );
            notify(
                &to,
                tr("received_account_money", &[amount, label, name_of(&from)]),
            );
        }
        "item_weapon" => {
            let item = item.to_ascii_uppercase();
            if !truthy(&method1(&from, "hasWeapon", &[s(item.as_str())])) {
                return;
            }
            let label = match weapons::label(&s(item.as_str())) {
                Ok(l) => l,
                Err(e) => return script_error(&e),
            };
            if truthy(&method1(&to, "hasWeapon", &[s(item.as_str())])) {
                notify(
                    &from,
                    tr("gave_weapon_hasalready", &[name_of(&to), label.clone()]),
                );
                notify(
                    &to,
                    tr("received_weapon_hasalready", &[name_of(&from), label]),
                );
                return;
            }
            let Some(weapon) = player_weapon(&from, &item) else {
                return;
            };
            let object = match weapons::weapon(&s(item.as_str())) {
                Ok(w) => w,
                Err(e) => return script_error(&e),
            };
            let ammo = get(&weapon, "ammo").cloned().unwrap_or(Value::Nil);
            let components = get(&weapon, "components").cloned();
            let tint = get(&weapon, "tintIndex").cloned();
            method(&from, "removeWeapon", &[s(item.as_str())]);
            method(&to, "addWeapon", &[s(item.as_str()), ammo.clone()]);
            if let Some(tint) = tint.filter(truthy) {
                method(&to, "setWeaponTint", &[s(item.as_str()), tint]);
            }
            if let Some(components) = components.filter(truthy) {
                for (_, component) in lua::pairs(&components) {
                    method(
                        &to,
                        "addWeaponComponent",
                        &[s(item.as_str()), component.clone()],
                    );
                }
            }
            match get(&object, "ammo").filter(|a| truthy(a)) {
                Some(ammo_object) if num(Some(&ammo)) > 0.0 => {
                    let ammo_label = get(ammo_object, "label").cloned().unwrap_or(Value::Nil);
                    notify(
                        &from,
                        tr(
                            "gave_weapon_withammo",
                            &[
                                label.clone(),
                                ammo.clone(),
                                ammo_label.clone(),
                                name_of(&to),
                            ],
                        ),
                    );
                    notify(
                        &to,
                        tr(
                            "received_weapon_withammo",
                            &[label, ammo, ammo_label, name_of(&from)],
                        ),
                    );
                }
                _ => {
                    notify(&from, tr("gave_weapon", &[label.clone(), name_of(&to)]));
                    notify(&to, tr("received_weapon", &[label, name_of(&from)]));
                }
            }
        }
        _ => {
            let Some(count) = positive_count(&count) else {
                return notify(&from, tr("imp_invalid_quantity", &[]));
            };
            let item = item.to_ascii_uppercase();
            if !truthy(&method1(&from, "hasWeapon", &[s(item.as_str())])) {
                return;
            }
            let Some(weapon) = player_weapon(&from, &item) else {
                return;
            };
            let weapon_label = get(&weapon, "label").cloned().unwrap_or(Value::Nil);
            if !truthy(&method1(&to, "hasWeapon", &[s(item.as_str())])) {
                notify(&from, tr("gave_weapon_noweapon", &[name_of(&to)]));
                notify(
                    &to,
                    tr("received_weapon_noweapon", &[name_of(&from), weapon_label]),
                );
                return;
            }
            let object = match weapons::weapon(&s(item.as_str())) {
                Ok(w) => w,
                Err(e) => return script_error(&e),
            };
            let Some(ammo_object) = get(&object, "ammo").filter(|a| truthy(a)) else {
                return;
            };
            let ammo_label = get(ammo_object, "label").cloned().unwrap_or(Value::Nil);
            if num(get(&weapon, "ammo")) >= count.f() {
                method(
                    &from,
                    "removeWeaponAmmo",
                    &[s(item.as_str()), count.value()],
                );
                method(&to, "addWeaponAmmo", &[s(item.as_str()), count.value()]);
                notify(
                    &from,
                    tr(
                        "gave_weapon_ammo",
                        &[
                            count.value(),
                            ammo_label.clone(),
                            weapon_label.clone(),
                            name_of(&to),
                        ],
                    ),
                );
                notify(
                    &to,
                    tr(
                        "received_weapon_ammo",
                        &[count.value(), ammo_label, weapon_label, name_of(&from)],
                    ),
                );
            }
        }
    }
}

fn remove(id: i64, kind: Value, item: Value, count: Value) {
    let Some(item) = valid_name(&item) else {
        return;
    };
    if !consume_rate("remove", id) {
        return;
    }
    let kind = str_of(&kind).unwrap_or("");
    if !matches!(kind, "item_standard" | "item_account" | "item_weapon") {
        return;
    }
    let Some(p) = player::get_player(id) else {
        return;
    };
    match kind {
        "item_standard" => {
            let Some(count) = positive_count(&count) else {
                return notify(&p, tr("imp_invalid_quantity", &[]));
            };
            let x_item = method1(&p, "getInventoryItem", &[s(item.as_str())]);
            if x_item.is_nil() || get(&x_item, "canRemove") == Some(&Value::Boolean(false)) {
                return;
            }
            let have = num(get(&x_item, "count"));
            if count.f() > have || have < 1.0 {
                return notify(&p, tr("imp_invalid_quantity", &[]));
            }
            method(
                &p,
                "removeInventoryItem",
                &[s(item.as_str()), count.value()],
            );
            let label = get(&x_item, "label").cloned().unwrap_or(Value::Nil);
            let pickup_label = format!("{} [{}]", tostring(&label), tostring(&count.value()));
            let ok = create_pickup(
                "item_standard",
                s(item.as_str()),
                count.value(),
                s(pickup_label),
                Some(id),
                Value::Nil,
                Value::Nil,
                None,
                None,
            );
            if ok.is_none() {
                method(&p, "addInventoryItem", &[s(item.as_str()), count.value()]);
                return notify(&p, tr("threw_cannot_pickup", &[]));
            }
            notify(&p, tr("threw_standard", &[count.value(), label]));
        }
        "item_account" => {
            let Some(count) = positive_count(&count) else {
                return notify(&p, tr("imp_invalid_amount", &[]));
            };
            let account = method1(&p, "getAccount", &[s(item.as_str())]);
            if account.is_nil() || !account_transferable(&item) {
                return;
            }
            let money = num(get(&account, "money"));
            if count.f() > money || money < 1.0 {
                return notify(&p, tr("imp_invalid_amount", &[]));
            }
            method(
                &p,
                "removeAccountMoney",
                &[s(item.as_str()), count.value(), s("Threw away")],
            );
            let label = get(&account, "label").cloned().unwrap_or(Value::Nil);
            let amount = group_digits(&count.value());
            let pickup_label = format!(
                "{} [{}]",
                tostring(&label),
                tr("locale_currency", std::slice::from_ref(&amount))
            );
            let ok = create_pickup(
                "item_account",
                s(item.as_str()),
                count.value(),
                s(pickup_label),
                Some(id),
                Value::Nil,
                Value::Nil,
                None,
                None,
            );
            if ok.is_none() {
                method(
                    &p,
                    "addAccountMoney",
                    &[s(item.as_str()), count.value(), s("Threw away")],
                );
                return notify(&p, tr("threw_cannot_pickup", &[]));
            }
            notify(
                &p,
                tr(
                    "threw_account",
                    &[amount, s(tostring(&label).to_lowercase())],
                ),
            );
        }
        _ => {
            let item = item.to_ascii_uppercase();
            if !truthy(&method1(&p, "hasWeapon", &[s(item.as_str())])) {
                return;
            }
            let Some(weapon) = player_weapon(&p, &item) else {
                return;
            };
            let object = match weapons::weapon(&s(item.as_str())) {
                Ok(w) => w,
                Err(e) => return script_error(&e),
            };
            let label = get(&weapon, "label").cloned().unwrap_or(Value::Nil);
            let ammo = get(&weapon, "ammo").cloned().unwrap_or(Value::Nil);
            let components = get(&weapon, "components").cloned().unwrap_or(Value::Nil);
            let tint = get(&weapon, "tintIndex").cloned().unwrap_or(Value::Nil);
            method(&p, "removeWeapon", &[s(item.as_str())]);
            let pickup_label = match get(&object, "ammo").filter(|a| truthy(a)) {
                Some(ammo_object) if num(Some(&ammo)) > 0.0 => {
                    let ammo_label = get(ammo_object, "label").cloned().unwrap_or(Value::Nil);
                    notify(
                        &p,
                        tr(
                            "threw_weapon_ammo",
                            &[label.clone(), ammo.clone(), ammo_label.clone()],
                        ),
                    );
                    format!(
                        "{} [{} {}]",
                        tostring(&label),
                        tostring(&ammo),
                        tostring(&ammo_label)
                    )
                }
                _ => {
                    notify(&p, tr("threw_weapon", std::slice::from_ref(&label)));
                    tostring(&label)
                }
            };
            let ok = create_pickup(
                "item_weapon",
                s(item.as_str()),
                ammo.clone(),
                s(pickup_label),
                Some(id),
                components.clone(),
                tint.clone(),
                None,
                None,
            );
            if ok.is_none() {
                method(&p, "addWeapon", &[s(item.as_str()), ammo]);
                method(&p, "setWeaponTint", &[s(item.as_str()), tint]);
                for component in lua::ipairs(&components) {
                    method(
                        &p,
                        "addWeaponComponent",
                        &[s(item.as_str()), component.clone()],
                    );
                }
                notify(&p, tr("threw_cannot_pickup", &[]));
            }
        }
    }
}

fn use_item(id: i64, item: Value) {
    if !consume_rate("use", id) {
        return;
    }
    let Some(p) = player::get_player(id) else {
        return;
    };
    if str_of(&item).is_none() {
        return;
    }
    let x_item = method1(&p, "getInventoryItem", std::slice::from_ref(&item));
    if x_item.is_nil() {
        return;
    }
    if num(get(&x_item, "count")) < 1.0 {
        return notify(&p, tr("act_imp", &[]));
    }
    crate::registry::use_item(&Value::from(id), &item, &[]);
}

const MAX_AMMO: f64 = 100000.0;

fn update_ammo(id: i64, weapon: Value, ammo: Value) {
    if str_of(&weapon).is_none() || !consume_rate("ammo", id) {
        return;
    }
    let Some(ammo) = Num::parse(&ammo).map(Num::f) else {
        return;
    };
    if !(0.0..=MAX_AMMO).contains(&ammo) || ammo != ammo.floor() {
        return;
    }
    let Some(p) = player::get_player(id) else {
        return;
    };
    let Some(current) = player_weapon(&p, str_of(&weapon).unwrap_or("")) else {
        return;
    };
    if ammo > num(get(&current, "ammo")) {
        return;
    }
    method(&p, "updateWeaponAmmo", &[weapon, Num::Float(ammo).value()]);
}

// --- pickups ------------------------------------------------------------------------------

const STREAM_DISTANCE: f64 = 150.0;
const CELL_SIZE: f64 = 100.0;
const CELL_RANGE: i64 = 2; // math.ceil(STREAM_DISTANCE / CELL_SIZE)
const PICKUP_TTL_MS: i64 = 30 * 60 * 1000;
const MAX_PICKUP_ID: i64 = 65635;
const MAX_ACTIVE_PER_PLAYER: usize = 50;
const MAX_ACTIVE_PER_PLAYER_CELL: usize = 25;
const MAX_ACTIVE_PER_CELL: usize = 250;
const MAX_ACTIVE_GLOBAL: usize = 5000;

struct Pickup {
    kind: String,
    name: Value,
    count: Value,
    label: Value,
    coords: [f64; 3],
    bucket: i32,
    cell: (i64, i64),
    created_at: i64,
    owner: Option<String>,
    components: Value,
    tint: Value,
    claimed: bool,
}

#[derive(Default)]
struct Cell {
    entries: Vec<i64>,
    owners: HashMap<String, usize>,
}

#[derive(Default)]
struct Pickups {
    list: BTreeMap<i64, Pickup>,
    grid: HashMap<i32, HashMap<(i64, i64), Cell>>,
    owners: HashMap<String, usize>,
    last_id: i64,
}

thread_local! {
    static PICKUPS: RefCell<Pickups> = RefCell::new(Pickups::default());
}

fn cell_of(c: [f64; 3]) -> (i64, i64) {
    (
        (c[0] / CELL_SIZE).floor() as i64,
        (c[1] / CELL_SIZE).floor() as i64,
    )
}

/// `Core.GetPickupTargets(coords, bucket)`.
fn targets(coords: [f64; 3], bucket: Option<i32>) -> Vec<i32> {
    players_in_area(coords, STREAM_DISTANCE, bucket)
}

fn owner_key(id: i64) -> String {
    natives::get_player_identifier_by_type(id.to_string(), "license")
        .unwrap_or_else(|| format!("source:{id}"))
}

fn destroy(id: i64, targets: Option<Vec<i32>>) {
    let removed = PICKUPS.with(|p| {
        let mut p = p.borrow_mut();
        let pickup = p.list.remove(&id)?;
        if let Some(cells) = p.grid.get_mut(&pickup.bucket) {
            if let Some(cell) = cells.get_mut(&pickup.cell) {
                if let Some(i) = cell.entries.iter().position(|e| *e == id) {
                    cell.entries.remove(i);
                    if let Some(owner) = &pickup.owner {
                        let n = cell.owners.get(owner).copied().unwrap_or(1) - 1;
                        if n > 0 {
                            cell.owners.insert(owner.clone(), n);
                        } else {
                            cell.owners.remove(owner);
                        }
                    }
                }
                if cell.entries.is_empty() {
                    cells.remove(&pickup.cell);
                }
            }
            if cells.is_empty() {
                p.grid.remove(&pickup.bucket);
            }
        }
        if let Some(owner) = &pickup.owner {
            let n = p.owners.get(owner).copied().unwrap_or(1) - 1;
            if n > 0 {
                p.owners.insert(owner.clone(), n);
            } else {
                p.owners.remove(owner);
            }
        }
        Some(())
    });
    if removed.is_some() {
        if let Some(targets) = targets.filter(|t| !t.is_empty()) {
            trigger_clients("esx:removePickup", &targets, &(id,));
        }
    }
}

/// `ESX.CreatePickup(itemType, name, count, label, playerId, components,
/// tintIndex, coords, bucket)`: the id of the pickup, None when a limit is
/// reached or there is no place to put it.
#[allow(clippy::too_many_arguments)]
pub fn create_pickup(
    kind: &str,
    name: Value,
    count: Value,
    label: Value,
    player_id: Option<i64>,
    components: Value,
    tint: Value,
    coords: Option<[f64; 3]>,
    bucket: Option<i32>,
) -> Option<i64> {
    let p = player_id.and_then(player::get_player);
    let coords = match coords {
        Some(c) => c,
        None => {
            let p = p.as_ref()?;
            xyz(&method1(p, "getCoords", &[Value::Boolean(true)]))?
        }
    };
    let id = player_id.unwrap_or(0);
    let owner = p.as_ref().map(|_| owner_key(id));
    let bucket = bucket
        .or_else(|| {
            p.as_ref()
                .map(|_| natives::get_player_routing_bucket(id.to_string()))
        })
        .unwrap_or(0);
    let cell_key = cell_of(coords);
    let pickup_id = PICKUPS.with(|state| {
        let mut state = state.borrow_mut();
        if state.list.len() >= MAX_ACTIVE_GLOBAL {
            return None;
        }
        let cell = state.grid.get(&bucket).and_then(|g| g.get(&cell_key));
        if cell.is_some_and(|c| c.entries.len() >= MAX_ACTIVE_PER_CELL) {
            return None;
        }
        if let Some(owner) = &owner {
            if state.owners.get(owner).copied().unwrap_or(0) >= MAX_ACTIVE_PER_PLAYER {
                return None;
            }
            if cell.is_some_and(|c| {
                c.owners.get(owner).copied().unwrap_or(0) >= MAX_ACTIVE_PER_PLAYER_CELL
            }) {
                return None;
            }
        }
        let mut pickup_id = state.last_id;
        loop {
            pickup_id = if pickup_id >= MAX_PICKUP_ID {
                0
            } else {
                pickup_id + 1
            };
            if !state.list.contains_key(&pickup_id) {
                break;
            }
        }
        let weapon = kind == "item_weapon";
        state.list.insert(
            pickup_id,
            Pickup {
                kind: kind.to_string(),
                name: name.clone(),
                count: count.clone(),
                label: label.clone(),
                coords,
                bucket,
                cell: cell_key,
                created_at: fivers::now(),
                owner: owner.clone(),
                components: if weapon {
                    components.clone()
                } else {
                    Value::Nil
                },
                tint: if weapon { tint.clone() } else { Value::Nil },
                claimed: false,
            },
        );
        let cell = state
            .grid
            .entry(bucket)
            .or_default()
            .entry(cell_key)
            .or_default();
        cell.entries.push(pickup_id);
        if let Some(owner) = &owner {
            *cell.owners.entry(owner.clone()).or_default() += 1;
            *state.owners.entry(owner.clone()).or_default() += 1;
        }
        state.last_id = pickup_id;
        Some(pickup_id)
    })?;
    trigger_clients(
        "esx:createPickup",
        &targets(coords, Some(bucket)),
        &(
            pickup_id,
            label,
            vector3(coords),
            kind,
            name,
            components,
            tint,
        ),
    );
    Some(pickup_id)
}

/// `ESX.CreatePickup` as other resources call it.
pub fn create_pickup_lua(args: &[Value]) -> Value {
    if config_bool("CustomInventory") {
        script_error("attempt to call a nil value (field 'CreatePickup')");
        return Value::Nil;
    }
    let at = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let coords = match lua::type_name(&at(7)) {
        "vector3" | "vector4" | "table" => xyz(&at(7)),
        _ => None,
    };
    let bucket = Num::parse(&at(8)).map(|n| n.f() as i32);
    create_pickup(
        &tostring(&at(0)),
        at(1),
        at(2),
        at(3),
        crate::util::source_of(&at(4)),
        at(5),
        at(6),
        coords,
        bucket,
    )
    .map(Value::from)
    .unwrap_or(Value::Nil)
}

fn on_pickup(id: i64, pickup_id: Value) {
    let Some(pickup_id) = Num::parse(&pickup_id).map(|n| n.f() as i64) else {
        return;
    };
    if !consume_rate("pickup", id) {
        return;
    }
    let state = PICKUPS.with(|p| {
        p.borrow().list.get(&pickup_id).map(|x| {
            (
                x.claimed,
                x.bucket,
                x.coords,
                x.kind.clone(),
                x.name.clone(),
                x.count.clone(),
                x.components.clone(),
                x.tint.clone(),
            )
        })
    });
    let Some((claimed, bucket, coords, kind, name, count, components, tint)) = state else {
        return;
    };
    if claimed || natives::get_player_routing_bucket(id.to_string()) != bucket {
        return;
    }
    let Some(p) = player::get_player(id) else {
        return;
    };
    let here = xyz(&method1(&p, "getCoords", &[Value::Boolean(true)])).unwrap_or([0.0; 3]);
    if distance(coords, here) > 5.0 {
        println!(
            "[^3WARNING^7] Player Detected Cheating (Out of range pickup): ^5{}^7",
            p.borrow().identifier
        );
        return;
    }
    let set_claimed = |value: bool| {
        PICKUPS.with(|p| {
            if let Some(x) = p.borrow_mut().list.get_mut(&pickup_id) {
                x.claimed = value;
            }
        })
    };
    set_claimed(true);
    let success = match kind.as_str() {
        "item_standard" => {
            if !truthy(&method1(&p, "canCarryItem", &[name.clone(), count.clone()])) {
                set_claimed(false);
                return notify(&p, tr("threw_cannot_pickup", &[]));
            }
            method(&p, "addInventoryItem", &[name, count]);
            true
        }
        "item_account" => {
            method(&p, "addAccountMoney", &[name, count, s("Picked up")]);
            true
        }
        "item_weapon" => {
            if truthy(&method1(&p, "hasWeapon", std::slice::from_ref(&name))) {
                set_claimed(false);
                return notify(&p, tr("threw_weapon_already", &[]));
            }
            method(&p, "addWeapon", &[name.clone(), count]);
            method(&p, "setWeaponTint", &[name.clone(), tint]);
            for component in lua::ipairs(&components) {
                method(&p, "addWeaponComponent", &[name.clone(), component.clone()]);
            }
            true
        }
        _ => false,
    };
    if success {
        destroy(pickup_id, Some(targets(coords, Some(bucket))));
    } else {
        set_claimed(false);
    }
}

fn request_pickups(id: i64) {
    if !consume_rate("pickup", id) {
        return;
    }
    let ped = natives::get_player_ped(id.to_string());
    if ped == 0 {
        return;
    }
    let here = entity_xyz(ped);
    let bucket = natives::get_player_routing_bucket(id.to_string());
    let (cx, cy) = cell_of(here);
    let nearby: Vec<(Value, Value)> = PICKUPS.with(|p| {
        let p = p.borrow();
        let mut out = Vec::new();
        let Some(grid) = p.grid.get(&bucket) else {
            return out;
        };
        for dx in -CELL_RANGE..=CELL_RANGE {
            for dy in -CELL_RANGE..=CELL_RANGE {
                let Some(cell) = grid.get(&(cx + dx, cy + dy)) else {
                    continue;
                };
                for pickup_id in &cell.entries {
                    let Some(x) = p.list.get(pickup_id) else {
                        continue;
                    };
                    if distance(here, x.coords) > STREAM_DISTANCE {
                        continue;
                    }
                    let mut entry = vec![
                        ("label", x.label.clone()),
                        ("coords", vector3(x.coords)),
                        ("type", s(x.kind.as_str())),
                        ("name", x.name.clone()),
                    ];
                    if !x.components.is_nil() {
                        entry.push(("components", x.components.clone()));
                    }
                    if !x.tint.is_nil() {
                        entry.push(("tintIndex", x.tint.clone()));
                    }
                    out.push((Value::from(*pickup_id), obj(entry)));
                }
            }
        }
        out
    });
    let table = if nearby.is_empty() {
        lua::empty()
    } else {
        Value::Map(nearby)
    };
    let _ = events::trigger_client_event("esx:createMissingPickups", id as i32, &(table,));
}

fn source() -> Option<i64> {
    events::source().player().map(i64::from)
}

/// Registers the inventory events and the pickups, unless another
/// inventory replaces the one of ESX.
pub fn register() {
    if config_bool("CustomInventory") {
        return;
    }
    add_limiter("give", 3.0, 3.0, 1000);
    add_limiter("remove", 3.0, 3.0, 1000);
    add_limiter("use", 5.0, 5.0, 1000);
    add_limiter("pickup", 5.0, 5.0, 1000);
    add_limiter("ammo", 10.0, 10.0, 1000);

    events::on_net(
        "esx:giveInventoryItem",
        |target: Value, kind: Value, item: Value, count: Value| {
            if let Some(id) = source() {
                give(id, target, kind, item, count);
            }
        },
    );
    events::on_net(
        "esx:removeInventoryItem",
        |kind: Value, item: Value, count: Value| {
            if let Some(id) = source() {
                remove(id, kind, item, count);
            }
        },
    );
    events::on_net("esx:useItem", |item: Value| {
        if let Some(id) = source() {
            use_item(id, item);
        }
    });
    events::on_net("esx:updateWeaponAmmo", |weapon: Value, ammo: Value| {
        if let Some(id) = source() {
            update_ammo(id, weapon, ammo);
        }
    });
    events::on_net("esx:onPickup", |pickup_id: Value| {
        if let Some(id) = source() {
            on_pickup(id, pickup_id);
        }
    });
    events::on_net("esx:requestPickups", || {
        if let Some(id) = source() {
            request_pickups(id);
        }
    });
    spawn(async {
        loop {
            wait(60000).await;
            let now = fivers::now();
            let expired: Vec<(i64, [f64; 3], i32)> = PICKUPS.with(|p| {
                p.borrow()
                    .list
                    .iter()
                    .filter(|(_, x)| now - x.created_at > PICKUP_TTL_MS)
                    .map(|(id, x)| (*id, x.coords, x.bucket))
                    .collect()
            });
            for (id, coords, bucket) in expired {
                destroy(id, Some(targets(coords, Some(bucket))));
            }
        }
    });
}
