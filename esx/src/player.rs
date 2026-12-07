// SPDX-License-Identifier: GPL-3.0-only
//! The ESX player, xPlayer (server/classes/player.lua and
//! server/classes/player/*.lua), and the players of the server.
//!
//! Other resources receive an xPlayer as a table: its fields, and its methods
//! as functions. Each player has its methods made once, as callbacks that
//! this module holds, and every copy that leaves the module carries the same
//! references: a Lua es_extended makes a new reference for each method each
//! time it hands an xPlayer out.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::{Rc, Weak};

use fivers::natives::server as natives;
use fivers::prelude::*;
use fivers::refs::CallbackHold;
use fivers::{msgpack, Callback, Value};

use crate::bridge::{config_bool, config_get};
use crate::lua::{self, esx_round, get, obj, s, str_of, tostring, truthy, type_name, Num};
use crate::{registry, weapons};

pub type R = Result<Vec<Value>, String>;
pub type P = Rc<RefCell<XPlayer>>;

pub struct Account {
    pub name: String,
    pub money: Num,
    pub label: Value,
    pub round: bool,
}

#[derive(Clone)]
pub struct Item {
    pub name: String,
    pub count: Num,
    pub label: Value,
    pub weight: Num,
    pub usable: bool,
    pub rare: Value,
    pub can_remove: Value,
}

pub struct Weapon {
    pub name: String,
    /// As given: Lua keeps a nil or a value that is not a number.
    pub ammo: Value,
    pub label: Value,
    pub components: Vec<Value>,
    pub tint: Value,
}

pub struct XPlayer {
    pub source: i64,
    pub identifier: String,
    pub ssn: Value,
    pub group: Value,
    pub accounts: Vec<Account>,
    /// The inventory by item name, and the names in the order of the list,
    /// by label.
    pub items: HashMap<String, Item>,
    pub order: Vec<String>,
    pub weight: Num,
    pub max_weight: Value,
    pub job: Value,
    pub loadout: Vec<Weapon>,
    pub name: Value,
    pub coords: Value,
    pub last_valid: Option<Coords>,
    pub variables: Value,
    pub metadata: Value,
    pub last_playtime: Value,
    pub paycheck_enabled: Value,
    pub admin: bool,
    pub license: Value,
    pub spawned: bool,
    pub pending_operations: i64,
    pub closing: bool,
    methods: Vec<CallbackHold>,
    /// The functions that `ESX.RegisterPlayerFunctionOverrides` put in
    /// place of methods, made for this player when it was created.
    overrides: Vec<(String, Value)>,
}

// --- the players of the server --------------------------------------------------------

thread_local! {
    static PLAYERS: RefCell<BTreeMap<i64, P>> = const { RefCell::new(BTreeMap::new()) };
    static BY_IDENTIFIER: RefCell<HashMap<String, P>> = RefCell::new(HashMap::new());
}

pub fn get_player(source: i64) -> Option<P> {
    PLAYERS.with(|p| p.borrow().get(&source).cloned())
}

pub fn by_identifier(identifier: &str) -> Option<P> {
    BY_IDENTIFIER.with(|p| p.borrow().get(identifier).cloned())
}

pub fn all() -> Vec<P> {
    PLAYERS.with(|p| p.borrow().values().cloned().collect())
}

pub fn insert(player: &P) {
    let (source, identifier) = {
        let p = player.borrow();
        (p.source, p.identifier.clone())
    };
    PLAYERS.with(|p| p.borrow_mut().insert(source, player.clone()));
    BY_IDENTIFIER.with(|p| p.borrow_mut().insert(identifier, player.clone()));
}

/// Removes the player from the tables, if it is the one they hold.
pub fn remove(player: &P) {
    let (source, identifier) = {
        let p = player.borrow();
        (p.source, p.identifier.clone())
    };
    let a = PLAYERS.with(|p| {
        let mut p = p.borrow_mut();
        if p.get(&source).is_some_and(|x| Rc::ptr_eq(x, player)) {
            p.remove(&source)
        } else {
            None
        }
    });
    let b = BY_IDENTIFIER.with(|p| {
        let mut p = p.borrow_mut();
        if p.get(&identifier).is_some_and(|x| Rc::ptr_eq(x, player)) {
            p.remove(&identifier)
        } else {
            None
        }
    });
    drop((a, b));
}

/// `ESX.Players[self.source] == self`.
pub fn is_current(player: &P) -> bool {
    let source = player.borrow().source;
    get_player(source).is_some_and(|x| Rc::ptr_eq(&x, player))
}

pub fn job_name(player: &P) -> String {
    get(&player.borrow().job, "name")
        .and_then(str_of)
        .unwrap_or("")
        .to_string()
}

// --- events -------------------------------------------------------------------------

fn client_event(name: &str, source: i64, args: &[Value]) {
    let _ = events::trigger_client_event(name, source as i32, &args);
}

fn local_event(name: &str, args: &[Value]) {
    let _ = events::trigger_event(name, &args);
}

fn state_set(source: i64, key: &str, value: &Value, replicated: bool) {
    let _ = Player::new(source as i32)
        .state()
        .set_replicated(key, value, replicated);
}

// --- creation -----------------------------------------------------------------------

pub struct NewPlayer {
    pub source: i64,
    pub identifier: String,
    pub ssn: Value,
    pub group: Value,
    pub accounts: Vec<Account>,
    pub inventory: Vec<Item>,
    pub weight: Num,
    pub job: Value,
    pub loadout: Vec<Weapon>,
    pub name: Value,
    pub coords: Value,
    pub metadata: Value,
}

/// `CreateExtendedPlayer`.
pub fn create(new: NewPlayer) -> P {
    let mut metadata = new.metadata;
    let mut job = new.job;
    let identifier = new.identifier;
    let license = if config_bool("Multichar") {
        match identifier.find(':') {
            Some(i) => s(format!(
                "{}{}",
                tostring(&config_get("Identifier")),
                &identifier[i..]
            )),
            None => Value::Nil,
        }
    } else {
        s(format!(
            "{}:{}",
            tostring(&config_get("Identifier")),
            identifier
        ))
    };
    if !matches!(get(&metadata, "jobDuty"), Some(Value::Boolean(_))) {
        let duty = if get(&job, "name").and_then(str_of) != Some("unemployed") {
            config_get("DefaultJobDuty")
        } else {
            Value::Boolean(false)
        };
        lua::set(
            &mut metadata,
            "jobDuty",
            if duty.is_nil() {
                Value::Boolean(false)
            } else {
                duty
            },
        );
    }
    let duty = get(&metadata, "jobDuty")
        .cloned()
        .unwrap_or(Value::Boolean(false));
    lua::set(&mut job, "onDuty", duty);

    let last_playtime = get(&metadata, "lastPlaytime")
        .cloned()
        .unwrap_or(Value::from(0));
    let mut items = HashMap::new();
    for item in new.inventory {
        if !Num::Int(0).lt(item.count) {
            continue;
        }
        items.insert(item.name.clone(), item);
    }

    let player = Rc::new(RefCell::new(XPlayer {
        source: new.source,
        identifier,
        ssn: new.ssn,
        group: new.group,
        accounts: new.accounts,
        items,
        order: Vec::new(),
        weight: new.weight,
        max_weight: config_get("MaxWeight"),
        job,
        loadout: new.loadout,
        name: new.name,
        coords: new.coords,
        last_valid: None,
        variables: lua::empty(),
        metadata,
        last_playtime,
        paycheck_enabled: Value::Boolean(true),
        admin: is_player_admin_source(new.source, None),
        license,
        spawned: false,
        pending_operations: 0,
        closing: false,
        methods: Vec::new(),
        overrides: Vec::new(),
    }));
    {
        let mut p = player.borrow_mut();
        rebuild_order(&mut p);
        if let Some(c) = coordinates(&p.coords) {
            p.last_valid = Some(c);
        }
    }
    let methods = make_methods(&player);
    player.borrow_mut().methods = methods;
    apply_overrides(&player);

    let (source, license, group, identifier, job, name) = {
        let p = player.borrow();
        (
            p.source,
            p.license.clone(),
            p.group.clone(),
            p.identifier.clone(),
            p.job.clone(),
            p.name.clone(),
        )
    };
    natives::execute_command(format!(
        "add_principal identifier.{} group.{}",
        tostring(&license),
        tostring(&group)
    ));
    state_set(source, "identifier", &s(identifier), false);
    state_set(source, "license", &license, false);
    state_set(source, "job", &job, true);
    state_set(source, "group", &group, true);
    state_set(source, "name", &name, true);
    player
}

/// `Core.IsPlayerAdmin(playerSrc)`.
pub fn is_player_admin_source(source: i64, player: Option<&P>) -> bool {
    if natives::is_player_ace_allowed(source.to_string(), "command")
        || natives::get_convar("sv_lan", "").as_deref() == Some("true")
    {
        return true;
    }
    let player = match player {
        Some(p) => Some(p.clone()),
        None => get_player(source),
    };
    match player {
        Some(p) => {
            let group = p.borrow().group.clone();
            lua::get_key(&config_get("AdminGroups"), &group).is_some_and(truthy)
        }
        None => false,
    }
}

// --- inventory helpers ----------------------------------------------------------------

/// `buildItemEntry(itemName, count)`: None for an item that is not registered.
pub fn item_entry(name: &str, count: Num) -> Option<Item> {
    let def = registry::item(name)?;
    Some(Item {
        name: name.to_string(),
        count,
        label: get(&def, "label").cloned().unwrap_or(Value::Nil),
        weight: get(&def, "weight").and_then(Num::of).unwrap_or(Num::Int(0)),
        usable: registry::is_usable(name),
        rare: get(&def, "rare").cloned().unwrap_or(Value::Nil),
        can_remove: get(&def, "canRemove").cloned().unwrap_or(Value::Nil),
    })
}

/// `Core.PlayerClass.BuildInventory(counts)`: the items and their weight.
pub fn build_inventory(counts: &Value) -> (Vec<Item>, Num) {
    let mut items = Vec::new();
    let mut weight = Num::Int(0);
    for (key, count) in lua::pairs(counts) {
        let (Some(name), Some(count)) = (str_of(&key), Num::of(count)) else {
            continue;
        };
        if !Num::Int(0).lt(count) {
            continue;
        }
        if let Some(item) = item_entry(name, count) {
            weight = weight.add(item.weight.mul(count));
            items.push(item);
        }
    }
    (items, weight)
}

fn label_text(label: &Value) -> String {
    tostring(label)
}

fn rebuild_order(p: &mut XPlayer) {
    let mut names: Vec<&Item> = p.items.values().collect();
    names.sort_by_key(|a| label_text(&a.label));
    p.order = names.into_iter().map(|i| i.name.clone()).collect();
}

pub fn item_value(item: &Item) -> Value {
    obj(vec![
        ("name", s(item.name.as_str())),
        ("count", item.count.value()),
        ("label", item.label.clone()),
        ("weight", item.weight.value()),
        ("usable", Value::Boolean(item.usable)),
        ("rare", item.rare.clone()),
        ("canRemove", item.can_remove.clone()),
    ])
}

pub fn to_inventory(p: &XPlayer) -> Value {
    inventory_list(p)
}

pub fn to_inventory_minimal(p: &XPlayer) -> Value {
    inventory_minimal(p)
}

fn inventory_list(p: &XPlayer) -> Value {
    Value::Array(
        p.order
            .iter()
            .filter_map(|n| p.items.get(n))
            .map(item_value)
            .collect(),
    )
}

fn inventory_minimal(p: &XPlayer) -> Value {
    if p.items.is_empty() {
        return lua::empty();
    }
    Value::Map(
        p.items
            .values()
            .map(|i| (s(i.name.as_str()), i.count.value()))
            .collect(),
    )
}

/// `Core.PlayerClass.ReplaceInventory(xPlayer, counts)`.
pub fn replace_inventory(player: &P, counts: &Value) {
    let (items, weight) = build_inventory(counts);
    let mut p = player.borrow_mut();
    p.items = items.into_iter().map(|i| (i.name.clone(), i)).collect();
    p.weight = weight;
    rebuild_order(&mut p);
}

/// After ESX.RefreshItems or ESX.AddItems: items that no longer exist go,
/// and every item gets the data of the registry.
pub fn refresh_inventories() {
    for player in all() {
        let names: Vec<String> = player.borrow().items.keys().cloned().collect();
        for name in names {
            if !registry::item_exists(&name) {
                let _ = set_inventory_item(&player, &name, &Value::from(0));
            }
        }
        let minimal = inventory_minimal(&player.borrow());
        replace_inventory(&player, &minimal);
        let (source, list) = {
            let p = player.borrow();
            (p.source, inventory_list(&p))
        };
        client_event("esx:setInventory", source, &[list]);
    }
}

/// After ESX.RegisterUsableItem: the item becomes usable in every inventory.
pub fn mark_usable(name: &str) {
    for player in all() {
        let send = {
            let mut p = player.borrow_mut();
            match p.items.get_mut(name) {
                Some(item) => {
                    item.usable = true;
                    Some((p.source, inventory_list(&p)))
                }
                None => None,
            }
        };
        if let Some((source, list)) = send {
            client_event("esx:setInventory", source, &[list]);
        }
    }
}

// --- coordinates ----------------------------------------------------------------------

/// x, y, z and heading, as Lua numbers: an integer saved in the database
/// stays an integer, as in the Lua es_extended.
pub type Coords = [Num; 4];

fn heading_of(coords: &Value) -> Option<Num> {
    match coords {
        Value::Ext(22, _) => {
            lua::vector(coords).and_then(|v| v.get(3).map(|w| Num::Float(*w as f64)))
        }
        Value::Map(_) => {
            if let Some(w) = get(coords, "w") {
                return Num::of(w);
            }
            if let Some(h) = get(coords, "heading") {
                return Num::of(h);
            }
            Some(Num::Float(0.0))
        }
        _ => Some(Num::Float(0.0)),
    }
}

fn limit() -> f64 {
    match Num::of(&config_get("PlayerCoordinateLimit")).map(Num::f) {
        Some(l) if l.is_finite() && l > 0.0 => l,
        _ => 10000.0,
    }
}

/// `areCoordinateComponentsValid(x, y, z, heading)`.
fn valid_components(c: &Coords) -> bool {
    let limit = limit();
    c.iter().all(|n| n.f().is_finite()) && c[..3].iter().all(|n| n.f().abs() <= limit)
}

/// The x, y, z and heading of valid coordinates, as IsValidCoordinates.
pub fn coordinates(coords: &Value) -> Option<Coords> {
    let (x, y, z) = match coords {
        Value::Ext(21 | 22, _) => {
            let v = lua::vector(coords)?;
            (
                Num::Float(v[0] as f64),
                Num::Float(v[1] as f64),
                Num::Float(v[2] as f64),
            )
        }
        Value::Map(_) => (
            get(coords, "x").and_then(Num::of)?,
            get(coords, "y").and_then(Num::of)?,
            get(coords, "z").and_then(Num::of)?,
        ),
        _ => return None,
    };
    let c = [x, y, z, heading_of(coords)?];
    valid_components(&c).then_some(c)
}

/// `Core.PlayerClass.GetDefaultCoordinates()`.
pub fn default_coordinates() -> Option<Coords> {
    let spawns: Vec<Coords> = lua::ipairs(&config_get("DefaultSpawns"))
        .into_iter()
        .filter_map(coordinates)
        .collect();
    if spawns.is_empty() {
        return None;
    }
    Some(spawns[lua::random(1, spawns.len() as u32) as usize - 1])
}

pub fn coords_table(c: Coords) -> Value {
    obj(vec![
        ("x", c[0].value()),
        ("y", c[1].value()),
        ("z", c[2].value()),
        ("heading", c[3].value()),
    ])
}

/// `updateCachedCoordinates(player, x, y, z, heading)`.
fn update_cached(p: &mut XPlayer, c: Coords) {
    if !valid_components(&c) {
        return;
    }
    if !matches!(p.coords, Value::Map(_)) {
        p.coords = Value::Map(Vec::new());
    }
    lua::set(&mut p.coords, "x", c[0].value());
    lua::set(&mut p.coords, "y", c[1].value());
    lua::set(&mut p.coords, "z", c[2].value());
    lua::set(&mut p.coords, "heading", c[3].value());
    lua::set(&mut p.coords, "w", Value::Nil);
}

fn ped_of(player: &P) -> i32 {
    if !is_current(player) {
        return 0;
    }
    natives::get_player_ped(player.borrow().source.to_string())
}

/// `xPlayer.getCoords(vector, heading)`.
pub fn get_coords(player: &P, vector: bool, heading: bool) -> Result<Value, String> {
    let ped = ped_of(player);
    if ped != 0 && natives::does_entity_exist(ped) {
        let at = natives::get_entity_coords(ped);
        let (x, y, z) = (
            Num::Float(at.x as f64),
            Num::Float(at.y as f64),
            Num::Float(at.z as f64),
        );
        if valid_components(&[x, y, z, Num::Float(0.0)]) {
            let h = Num::Float(natives::get_entity_heading(ped) as f64);
            update_cached(&mut player.borrow_mut(), [x, y, z, h]);
        }
    }
    let mut p = player.borrow_mut();
    if coordinates(&p.coords).is_none() {
        let fallback = p.last_valid.or_else(default_coordinates).ok_or_else(|| {
            format!(
                "No valid player position or Config.DefaultSpawns for player {}",
                p.source
            )
        })?;
        update_cached(&mut p, fallback);
    }
    let c = coordinates(&p.coords).ok_or("invalid player coordinates")?;
    p.last_valid = Some(c);
    Ok(if vector {
        if heading {
            lua::vector4(c[0].f(), c[1].f(), c[2].f(), c[3].f())
        } else {
            lua::vector3(c[0].f(), c[1].f(), c[2].f())
        }
    } else {
        let mut t = obj(vec![
            ("x", c[0].value()),
            ("y", c[1].value()),
            ("z", c[2].value()),
        ]);
        if heading {
            lua::set(&mut t, "heading", c[3].value());
        }
        t
    })
}

// --- accounts -------------------------------------------------------------------------

const MAX_SAFE: f64 = 9007199254740991.0;

fn valid_money(n: Option<Num>) -> Option<Num> {
    n.filter(|n| !n.f().is_nan() && n.f().abs() <= MAX_SAFE)
}

fn account_value(a: &Account, index: usize) -> Value {
    obj(vec![
        ("name", s(a.name.as_str())),
        ("money", a.money.value()),
        ("label", a.label.clone()),
        ("round", Value::Boolean(a.round)),
        ("index", Value::from(index as i64 + 1)),
    ])
}

fn find_account(p: &XPlayer, name: &Value) -> Option<usize> {
    let wanted = str_of(name)?.to_ascii_lowercase();
    p.accounts
        .iter()
        .position(|a| a.name.to_ascii_lowercase() == wanted)
}

fn invalid_number(account: &Value, player: i64, money: &Value) -> String {
    format!(
        "Tried To Set Account ^5{}^1 For Player ^5{}^1 To An Invalid Number -> ^5{}^1",
        tostring(account),
        player,
        tostring(money)
    )
}

fn account_change(
    player: &P,
    index: usize,
    money: Num,
    local: &str,
    account_name: &Value,
    reason: &Value,
) {
    let (source, account) = {
        let p = player.borrow();
        (p.source, account_value(&p.accounts[index], index))
    };
    client_event("esx:setAccountMoney", source, &[account]);
    local_event(
        local,
        &[
            Value::from(source),
            account_name.clone(),
            money.value(),
            reason.clone(),
        ],
    );
}

/// `xPlayer.setAccountMoney(accountName, money, reason)`.
pub fn set_account_money(player: &P, account_name: &Value, money: &Value, reason: &Value) -> R {
    let reason = if truthy(reason) {
        reason.clone()
    } else {
        s("unknown")
    };
    let source = player.borrow().source;
    let Some(n) = valid_money(Num::of(money)) else {
        return Err(invalid_number(account_name, source, money));
    };
    if !Num::Int(0).le(n) {
        return Err(invalid_number(account_name, source, money));
    }
    let index = find_account(&player.borrow(), account_name).ok_or_else(|| {
        format!(
            "Tried To Set Invalid Account ^5{}^1 For Player ^5{}^1!",
            tostring(account_name),
            source
        )
    })?;
    let money = {
        let mut p = player.borrow_mut();
        let account = &mut p.accounts[index];
        let money = if account.round { lua::round(n) } else { n };
        account.money = money;
        money
    };
    account_change(
        player,
        index,
        money,
        "esx:setAccountMoney",
        account_name,
        &reason,
    );
    Ok(vec![Value::Boolean(true)])
}

/// `xPlayer.addAccountMoney(accountName, money, reason)`.
pub fn add_account_money(player: &P, account_name: &Value, money: &Value, reason: &Value) -> R {
    let reason = if truthy(reason) {
        reason.clone()
    } else {
        s("Unknown")
    };
    let source = player.borrow().source;
    let Some(n) = valid_money(Num::of(money)) else {
        return Err(invalid_number(account_name, source, money));
    };
    if !Num::Int(0).lt(n) {
        return Err(invalid_number(account_name, source, money));
    }
    let index = find_account(&player.borrow(), account_name).ok_or_else(|| {
        format!(
            "Tried To Set Add To Invalid Account ^5{}^1 For Player ^5{}^1!",
            tostring(account_name),
            source
        )
    })?;
    let money = {
        let mut p = player.borrow_mut();
        let account = &mut p.accounts[index];
        let money = if account.round { lua::round(n) } else { n };
        let balance = account.money.add(money);
        if valid_money(Some(balance)).is_none() || balance.lt(account.money) {
            return Ok(vec![Value::Boolean(false)]);
        }
        account.money = balance;
        money
    };
    account_change(
        player,
        index,
        money,
        "esx:addAccountMoney",
        account_name,
        &reason,
    );
    Ok(vec![Value::Boolean(true)])
}

/// `xPlayer.removeAccountMoney(accountName, money, reason)`.
pub fn remove_account_money(player: &P, account_name: &Value, money: &Value, reason: &Value) -> R {
    let reason = if truthy(reason) {
        reason.clone()
    } else {
        s("Unknown")
    };
    let source = player.borrow().source;
    let parsed = Num::parse(money);
    let shown = parsed.map(Num::value).unwrap_or(Value::Nil);
    let Some(n) = valid_money(parsed) else {
        return Err(invalid_number(account_name, source, &shown));
    };
    if !Num::Int(0).lt(n) {
        return Err(invalid_number(account_name, source, &shown));
    }
    let index = find_account(&player.borrow(), account_name).ok_or_else(|| {
        format!(
            "Tried To Remove From Invalid Account ^5{}^1 For Player ^5{}^1!",
            tostring(account_name),
            source
        )
    })?;
    let money = {
        let mut p = player.borrow_mut();
        let account = &mut p.accounts[index];
        let money = if account.round { lua::round(n) } else { n };
        if money.le(Num::Int(0)) {
            return Ok(vec![Value::Boolean(false)]);
        }
        let balance = account.money.sub(money);
        if balance.lt(Num::Int(0)) || valid_money(Some(balance)).is_none() {
            return Ok(vec![Value::Boolean(false)]);
        }
        account.money = balance;
        money
    };
    account_change(
        player,
        index,
        money,
        "esx:removeAccountMoney",
        account_name,
        &reason,
    );
    Ok(vec![Value::Boolean(true)])
}

pub fn get_money(player: &P) -> Value {
    let p = player.borrow();
    match find_account(&p, &s("money")) {
        Some(i) => p.accounts[i].money.value(),
        None => Value::from(0),
    }
}

pub fn accounts_value(p: &XPlayer, minimal: bool) -> Value {
    if minimal {
        if p.accounts.is_empty() {
            return lua::empty();
        }
        return Value::Map(
            p.accounts
                .iter()
                .map(|a| (s(a.name.as_str()), a.money.value()))
                .collect(),
        );
    }
    Value::Array(
        p.accounts
            .iter()
            .enumerate()
            .map(|(i, a)| account_value(a, i))
            .collect(),
    )
}

// --- inventory --------------------------------------------------------------------------

fn add_inventory_item(player: &P, name: &Value, count: &Value) -> R {
    let count = esx_round(count)?;
    if count.le(Num::Int(0)) {
        return Ok(vec![Value::Boolean(false)]);
    }
    let Some(name_text) = str_of(name).map(str::to_string) else {
        println!(
            "[^3WARNING^7] Item ^5\"{}\"^7 was used but does not exist!",
            tostring(name)
        );
        return Ok(vec![Value::Boolean(false)]);
    };
    let (source, item, list) = {
        let mut p = player.borrow_mut();
        let item = match p.items.get_mut(&name_text) {
            Some(item) => {
                item.count = item.count.add(count);
                item.clone()
            }
            None => match item_entry(&name_text, count) {
                Some(item) => {
                    p.items.insert(name_text.clone(), item.clone());
                    rebuild_order(&mut p);
                    item
                }
                None => {
                    println!("[^3WARNING^7] Item ^5\"{name_text}\"^7 was used but does not exist!");
                    return Ok(vec![Value::Boolean(false)]);
                }
            },
        };
        p.weight = p.weight.add(item.weight.mul(count));
        (p.source, item, inventory_list(&p))
    };
    local_event(
        "esx:onAddInventoryItem",
        &[Value::from(source), name.clone(), item.count.value()],
    );
    client_event(
        "esx:addInventoryItem",
        source,
        &[
            name.clone(),
            item.count.value(),
            Value::Boolean(false),
            item_value(&item),
        ],
    );
    client_event("esx:setInventory", source, &[list]);
    Ok(vec![Value::Boolean(true)])
}

fn remove_inventory_item(player: &P, name: &Value, count: &Value) -> R {
    let Some(name_text) = str_of(name).map(str::to_string) else {
        return Ok(vec![Value::Boolean(false)]);
    };
    if !player.borrow().items.contains_key(&name_text) {
        return Ok(vec![Value::Boolean(false)]);
    }
    let count = esx_round(count)?;
    let (source, new_count, list) = {
        let mut p = player.borrow_mut();
        let source = p.source;
        if !Num::Int(0).lt(count) {
            return Err(format!(
                "Player ID:^5{} Tried remove a Invalid count -> {} of {}",
                source,
                tostring(&count.value()),
                name_text
            ));
        }
        let item = p.items.get_mut(&name_text).unwrap();
        let new_count = item.count.sub(count);
        if new_count.lt(Num::Int(0)) {
            return Ok(vec![Value::Boolean(false)]);
        }
        item.count = new_count;
        let weight = item.weight;
        p.weight = p.weight.sub(weight.mul(count));
        if new_count.eq(Num::Int(0)) {
            p.items.remove(&name_text);
            rebuild_order(&mut p);
        }
        (source, new_count, inventory_list(&p))
    };
    local_event(
        "esx:onRemoveInventoryItem",
        &[Value::from(source), name.clone(), new_count.value()],
    );
    client_event(
        "esx:removeInventoryItem",
        source,
        &[name.clone(), new_count.value()],
    );
    client_event("esx:setInventory", source, &[list]);
    Ok(vec![Value::Boolean(true)])
}

/// The error of `0 <= value` in Lua, for a value that is not a number.
fn compare_error(value: &Value) -> String {
    format!("attempt to compare number with {}", type_name(value))
}

/// `xPlayer.setInventoryItem(itemName, count)`.
pub fn set_inventory_item(player: &P, name: &str, count: &Value) -> R {
    let current = player.borrow().items.get(name).map(|i| i.count);
    if current.is_none() && !registry::item_exists(name) {
        return Ok(vec![Value::Boolean(false)]);
    }
    let Some(n) = Num::of(count) else {
        return Err(compare_error(count));
    };
    if n.lt(Num::Int(0)) {
        return Ok(vec![Value::Boolean(false)]);
    }
    let count = lua::round(n);
    if let Some(c) = current {
        if count.eq(c) {
            return Ok(vec![]);
        }
    }
    let have = current.unwrap_or(Num::Int(0));
    if have.lt(count) {
        add_inventory_item(player, &s(name), &count.sub(have).value())
    } else {
        remove_inventory_item(player, &s(name), &have.sub(count).value())
    }
}

// --- job ------------------------------------------------------------------------------

fn decode_skin(value: Option<&Value>) -> Value {
    match value {
        Some(v @ Value::Map(_)) | Some(v @ Value::Array(_)) => v.clone(),
        Some(Value::String(s)) => match s
            .as_str()
            .filter(|t| !t.is_empty())
            .and_then(crate::json::decode)
        {
            Some(v @ (Value::Map(_) | Value::Array(_))) => v,
            _ => lua::empty(),
        },
        _ => lua::empty(),
    }
}

/// The job table of a player, from a job and one of its grades.
pub fn job_table(job: &Value, grade_row: &Value, on_duty: Value, grade: Value) -> Value {
    obj(vec![
        ("id", get(job, "id").cloned().unwrap_or(Value::Nil)),
        ("name", get(job, "name").cloned().unwrap_or(Value::Nil)),
        ("label", get(job, "label").cloned().unwrap_or(Value::Nil)),
        ("type", get(job, "type").cloned().unwrap_or(Value::Nil)),
        ("onDuty", on_duty),
        ("grade", grade),
        (
            "grade_name",
            get(grade_row, "name").cloned().unwrap_or(Value::Nil),
        ),
        (
            "grade_label",
            get(grade_row, "label").cloned().unwrap_or(Value::Nil),
        ),
        (
            "grade_salary",
            get(grade_row, "salary").cloned().unwrap_or(Value::Nil),
        ),
        ("skin_male", decode_skin(get(grade_row, "skin_male"))),
        ("skin_female", decode_skin(get(grade_row, "skin_female"))),
    ])
}

/// `xPlayer.setJob(newJob, grade, onDuty)`.
pub fn set_job(player: &P, new_job: &Value, grade: &Value, on_duty: &Value) -> R {
    let grade_key = tostring(grade);
    let source = player.borrow().source;
    if !registry::does_job_exist(new_job, &s(grade_key.as_str())) {
        println!(
            "[ESX] [^3WARNING^7] Ignoring invalid ^5.setJob()^7 usage for ID: ^5{}^7, Job: ^5{}^7",
            source,
            tostring(new_job)
        );
        return Ok(vec![]);
    }
    let mut on_duty = on_duty.clone();
    if str_of(new_job) == Some("unemployed") {
        on_duty = Value::Boolean(false);
    }
    if !matches!(on_duty, Value::Boolean(_)) {
        on_duty = config_get("DefaultJobDuty");
    }
    let job = registry::job(str_of(new_job).unwrap_or("")).unwrap_or(Value::Nil);
    let grade_row = registry::grade(&job, &grade_key).unwrap_or(Value::Nil);
    let grade_number = lua::parse_number(&grade_key)
        .map(Num::value)
        .unwrap_or(Value::from(0));
    let table = job_table(&job, &grade_row, on_duty.clone(), grade_number);
    let last = {
        let mut p = player.borrow_mut();
        lua::set(&mut p.metadata, "jobDuty", on_duty);
        std::mem::replace(&mut p.job, table.clone())
    };
    local_event(
        "esx:setJob",
        &[Value::from(source), table.clone(), last.clone()],
    );
    client_event("esx:setJob", source, &[table.clone(), last]);
    state_set(source, "job", &table, true);
    Ok(vec![])
}

/// `xPlayer.refreshJob()`.
pub fn refresh_job(player: &P) -> R {
    let (source, last) = {
        let p = player.borrow();
        (p.source, p.job.clone())
    };
    let name = get(&last, "name")
        .and_then(str_of)
        .unwrap_or("")
        .to_string();
    let job = registry::job(&name);
    let grade_row = job
        .as_ref()
        .and_then(|j| registry::grade(j, &tostring(get(&last, "grade").unwrap_or(&Value::Nil))));
    let (Some(job), Some(grade_row)) = (job, grade_row) else {
        set_job(
            player,
            &s("unemployed"),
            &Value::from(0),
            &Value::Boolean(false),
        )?;
        return Ok(vec![Value::Boolean(false)]);
    };
    let table = job_table(
        &job,
        &grade_row,
        get(&last, "onDuty").cloned().unwrap_or(Value::Nil),
        get(&last, "grade").cloned().unwrap_or(Value::Nil),
    );
    player.borrow_mut().job = table.clone();
    local_event(
        "esx:jobDataRefreshed",
        &[Value::from(source), table.clone(), last.clone()],
    );
    client_event("esx:jobDataRefreshed", source, &[table.clone(), last]);
    state_set(source, "job", &table, true);
    Ok(vec![Value::Boolean(true)])
}

// --- weapons --------------------------------------------------------------------------------

pub fn weapon_value(w: &Weapon) -> Value {
    obj(vec![
        ("name", s(w.name.as_str())),
        ("ammo", w.ammo.clone()),
        ("label", w.label.clone()),
        ("components", Value::Array(w.components.clone())),
        ("tintIndex", w.tint.clone()),
    ])
}

pub fn loadout_value(p: &XPlayer, minimal: bool) -> Value {
    if !minimal {
        return Value::Array(p.loadout.iter().map(weapon_value).collect());
    }
    if p.loadout.is_empty() {
        return lua::empty();
    }
    let mut out = Vec::new();
    for w in &p.loadout {
        let mut entry = obj(vec![("ammo", w.ammo.clone())]);
        if Num::of(&w.tint).is_some_and(|t| Num::Int(0).lt(t)) {
            lua::set(&mut entry, "tintIndex", w.tint.clone());
        }
        let components: Vec<Value> = w
            .components
            .iter()
            .filter(|c| str_of(c) != Some("clip_default"))
            .cloned()
            .collect();
        if !components.is_empty() {
            lua::set(&mut entry, "components", Value::Array(components));
        }
        out.push((s(w.name.as_str()), entry));
    }
    Value::Map(out)
}

fn weapon_index(p: &XPlayer, name: &Value) -> Option<usize> {
    let name = str_of(name)?;
    p.loadout.iter().position(|w| w.name == name)
}

fn player_ped(source: i64) -> i32 {
    natives::get_player_ped(source.to_string())
}

fn show_item_notification(source: i64, added: bool, label: &Value) {
    client_event(
        "esx:showInventoryItemNotification",
        source,
        &[Value::Boolean(added), label.clone(), Value::from(1)],
    );
}

fn add_weapon(player: &P, name: &Value, ammo: &Value) -> R {
    if weapon_index(&player.borrow(), name).is_some() {
        return Ok(vec![Value::Boolean(false)]);
    }
    let label = weapons::label(name)?;
    let source = player.borrow().source;
    let name_text = tostring(name);
    player.borrow_mut().loadout.push(Weapon {
        name: name_text.clone(),
        ammo: ammo.clone(),
        label: label.clone(),
        components: Vec::new(),
        tint: Value::from(0),
    });
    natives::give_weapon_to_ped(
        player_ped(source),
        fivers::joaat(&name_text),
        Num::of(ammo).map(|n| n.f() as i32).unwrap_or(0),
        false,
        false,
    );
    show_item_notification(source, true, &label);
    client_event(
        "esx:addLoadoutItem",
        source,
        &[name.clone(), label, ammo.clone()],
    );
    Ok(vec![Value::Boolean(true)])
}

fn has_component(p: &XPlayer, weapon: &Value, component: &Value) -> bool {
    match weapon_index(p, weapon) {
        Some(i) => p.loadout[i].components.iter().any(|c| c == component),
        None => false,
    }
}

fn add_weapon_component(player: &P, weapon: &Value, component: &Value) -> R {
    let Some(index) = weapon_index(&player.borrow(), weapon) else {
        return Ok(vec![Value::Boolean(false)]);
    };
    let Some(found) = weapons::component(weapon, component)? else {
        return Ok(vec![Value::Boolean(false)]);
    };
    if has_component(&player.borrow(), weapon, component) {
        return Ok(vec![Value::Boolean(false)]);
    }
    let source = player.borrow().source;
    player.borrow_mut().loadout[index]
        .components
        .push(component.clone());
    let hash = get(&found, "hash")
        .and_then(Num::of)
        .map(|n| n.f() as i64 as u32)
        .unwrap_or(0);
    natives::give_weapon_component_to_ped(
        player_ped(source),
        fivers::joaat(&tostring(weapon)),
        hash,
    );
    show_item_notification(
        source,
        true,
        &get(&found, "label").cloned().unwrap_or(Value::Nil),
    );
    Ok(vec![Value::Boolean(true)])
}

fn change_ammo(player: &P, weapon: &Value, delta: &Value, sign: i64) -> R {
    let Some(index) = weapon_index(&player.borrow(), weapon) else {
        return Ok(vec![Value::Boolean(false)]);
    };
    let Some(d) = Num::of(delta) else {
        return Err(format!(
            "attempt to perform arithmetic on a {} value",
            type_name(delta)
        ));
    };
    let (source, ammo) = {
        let mut p = player.borrow_mut();
        let source = p.source;
        let w = &mut p.loadout[index];
        let Some(current) = Num::of(&w.ammo) else {
            return Err(format!(
                "attempt to perform arithmetic on a {} value (field 'ammo')",
                type_name(&w.ammo)
            ));
        };
        let ammo = if sign > 0 {
            current.add(d)
        } else {
            current.sub(d)
        };
        w.ammo = ammo.value();
        (source, ammo)
    };
    natives::set_ped_ammo(
        player_ped(source),
        fivers::joaat(&tostring(weapon)),
        ammo.f() as i32,
    );
    client_event(
        "esx:updateWeaponAmmo",
        source,
        &[weapon.clone(), ammo.value()],
    );
    Ok(vec![Value::Boolean(true)])
}

fn update_weapon_ammo(player: &P, weapon: &Value, ammo: &Value) -> R {
    let Some(index) = weapon_index(&player.borrow(), weapon) else {
        return Ok(vec![Value::Boolean(false)]);
    };
    let source = {
        let mut p = player.borrow_mut();
        p.loadout[index].ammo = ammo.clone();
        p.source
    };
    client_event(
        "esx:updateWeaponAmmo",
        source,
        &[weapon.clone(), ammo.clone()],
    );
    let Some(ammo_num) = Num::of(ammo) else {
        return Err(format!(
            "attempt to compare {} with number",
            type_name(ammo)
        ));
    };
    if ammo_num.le(Num::Int(0)) {
        let config = weapons::weapon(weapon)?;
        if get(&config, "throwable").is_some_and(truthy) {
            remove_weapon(player, weapon)?;
        }
    }
    Ok(vec![Value::Boolean(true)])
}

fn set_weapon_tint(player: &P, weapon: &Value, tint: &Value) -> R {
    let Some(index) = weapon_index(&player.borrow(), weapon) else {
        return Ok(vec![Value::Boolean(false)]);
    };
    let config = weapons::weapon(weapon)?;
    let label = get(&config, "tints")
        .and_then(|t| lua::get_key(t, tint))
        .cloned();
    let Some(label) = label else {
        return Ok(vec![Value::Boolean(false)]);
    };
    let source = {
        let mut p = player.borrow_mut();
        p.loadout[index].tint = tint.clone();
        p.source
    };
    client_event("esx:setWeaponTint", source, &[weapon.clone(), tint.clone()]);
    show_item_notification(source, true, &label);
    Ok(vec![Value::Boolean(true)])
}

fn remove_weapon_component(player: &P, weapon: &Value, component: &Value) -> R {
    let Some(index) = weapon_index(&player.borrow(), weapon) else {
        return Ok(vec![Value::Boolean(false)]);
    };
    let Some(found) = weapons::component(weapon, component)? else {
        return Ok(vec![Value::Boolean(false)]);
    };
    if !has_component(&player.borrow(), weapon, component) {
        return Ok(vec![Value::Boolean(false)]);
    }
    let source = {
        let mut p = player.borrow_mut();
        let components = &mut p.loadout[index].components;
        if let Some(i) = components.iter().position(|c| c == component) {
            components.remove(i);
        }
        p.source
    };
    client_event(
        "esx:removeWeaponComponent",
        source,
        &[weapon.clone(), component.clone()],
    );
    show_item_notification(
        source,
        false,
        &get(&found, "label").cloned().unwrap_or(Value::Nil),
    );
    Ok(vec![Value::Boolean(true)])
}

fn remove_weapon(player: &P, weapon: &Value) -> R {
    let source = player.borrow().source;
    let ped = player_ped(source);
    let Some(index) = weapon_index(&player.borrow(), weapon) else {
        return Ok(vec![Value::Boolean(false)]);
    };
    let (label, name) = {
        let p = player.borrow();
        let w = &p.loadout[index];
        (w.label.clone(), w.name.clone())
    };
    // As the ipairs of the original, over the list that each removal
    // shortens: every second component stays, and gets no event.
    let mut k = 0;
    loop {
        let next = {
            let p = player.borrow();
            p.loadout
                .iter()
                .find(|w| w.name == name)
                .and_then(|w| w.components.get(k).cloned())
        };
        let Some(component) = next else {
            break;
        };
        remove_weapon_component(player, weapon, &component)?;
        k += 1;
    }
    let hash = fivers::joaat(&name);
    natives::remove_weapon_from_ped(ped, hash);
    natives::set_ped_ammo(ped, hash, 0);
    {
        let mut p = player.borrow_mut();
        if let Some(i) = p.loadout.iter().position(|w| w.name == name) {
            p.loadout.remove(i);
        }
    }
    show_item_notification(source, false, &label);
    client_event("esx:removeLoadoutItem", source, &[weapon.clone(), label]);
    Ok(vec![Value::Boolean(true)])
}

// --- metadata ----------------------------------------------------------------------------

fn get_meta(player: &P, index: &Value, sub: &Value) -> R {
    let p = player.borrow();
    if index.is_nil() || *index == Value::Boolean(false) {
        return Ok(vec![p.metadata.clone()]);
    }
    let Some(key) = str_of(index) else {
        return Err("xPlayer.getMeta ^5index^1 should be ^5string^1!".into());
    };
    let Some(data) = get(&p.metadata, key) else {
        if config_bool("EnableDebug") {
            return Err(format!("xPlayer.getMeta ^5{key}^1 not exist!"));
        }
        return Ok(vec![Value::Nil]);
    };
    if truthy(sub) && matches!(data, Value::Map(_) | Value::Array(_)) {
        return match sub {
            Value::String(name) => Ok(vec![get(data, name.as_str().unwrap_or(""))
                .cloned()
                .unwrap_or(Value::Nil)]),
            Value::Map(_) | Value::Array(_) => {
                let mut out = Value::Map(Vec::new());
                for key in lua::ipairs(sub) {
                    match str_of(key) {
                        Some(k) => {
                            let v = get(data, k).cloned().unwrap_or(Value::Nil);
                            lua::set(&mut out, k, v);
                        }
                        None => {
                            return Err(format!(
                                "xPlayer.getMeta subIndex should be ^5string^1 or ^5table^1! that contains ^5string^1, received ^5{}^1!, skipping...",
                                type_name(key)
                            ))
                        }
                    }
                }
                if matches!(&out, Value::Map(m) if m.is_empty()) {
                    out = lua::empty();
                }
                Ok(vec![out])
            }
            other => Err(format!(
                "xPlayer.getMeta subIndex should be ^5string^1 or ^5table^1!, received ^5{}^1!",
                type_name(other)
            )),
        };
    }
    Ok(vec![data.clone()])
}

fn set_meta(player: &P, index: &Value, value: &Value, sub: &Value) -> R {
    if !truthy(index) {
        return Err("xPlayer.setMeta ^5index^1 is Missing!".into());
    }
    let Some(key) = str_of(index) else {
        return Err("xPlayer.setMeta ^5index^1 should be ^5string^1!".into());
    };
    if value.is_nil() {
        return Err("xPlayer.setMeta value is missing!".into());
    }
    let (source, metadata) = {
        let mut p = player.borrow_mut();
        if !truthy(sub) {
            if !matches!(type_name(value), "number" | "string" | "table") {
                return Err(format!(
                    "xPlayer.setMeta ^5{}^1 should be ^5number^1 or ^5string^1 or ^5table^1!",
                    tostring(value)
                ));
            }
            lua::set(&mut p.metadata, key, value.clone());
        } else {
            let Some(sub_key) = str_of(value) else {
                return Err("xPlayer.setMeta ^5value^1 should be ^5string^1 as a subIndex!".into());
            };
            if !matches!(get(&p.metadata, key), Some(Value::Map(_) | Value::Array(_))) {
                lua::set(&mut p.metadata, key, Value::Map(Vec::new()));
            }
            let table = lua::get_mut(&mut p.metadata, key).unwrap();
            lua::set(table, sub_key, sub.clone());
        }
        (p.source, p.metadata.clone())
    };
    client_event("esx:updatePlayerData", source, &[s("metadata"), metadata]);
    Ok(vec![])
}

fn clear_meta(player: &P, index: &Value, subs: &Value) -> R {
    if !truthy(index) {
        return Err("xPlayer.clearMeta ^5index^1 is Missing!".into());
    }
    let Some(key) = str_of(index) else {
        return Err("xPlayer.clearMeta ^5index^1 should be ^5string^1!".into());
    };
    let (source, metadata) = {
        let mut p = player.borrow_mut();
        let source = p.source;
        let Some(data) = get(&p.metadata, key).cloned() else {
            if config_bool("EnableDebug") {
                return Err(format!("xPlayer.clearMeta ^5{key}^1 does not exist!"));
            }
            return Ok(vec![]);
        };
        let is_table = matches!(data, Value::Map(_) | Value::Array(_));
        match subs {
            Value::Nil | Value::Boolean(false) => lua::set(&mut p.metadata, key, Value::Nil),
            Value::String(sub) => {
                if !is_table {
                    return Err(format!(
                        "xPlayer.clearMeta ^5{key}^1 is not a table! Cannot clear subValue ^5{}^1.",
                        sub.as_str().unwrap_or("")
                    ));
                }
                let table = lua::get_mut(&mut p.metadata, key).unwrap();
                lua::set(table, sub.as_str().unwrap_or(""), Value::Nil);
            }
            Value::Map(_) | Value::Array(_) => {
                for sub in lua::ipairs(subs) {
                    match str_of(sub) {
                        Some(name) => {
                            if is_table {
                                let table = lua::get_mut(&mut p.metadata, key).unwrap();
                                lua::set(table, name, Value::Nil);
                            } else {
                                return Err(format!(
                                    "xPlayer.clearMeta ^5{key}^1 is not a table! Cannot clear subValue ^5{name}^1."
                                ));
                            }
                        }
                        None => {
                            return Err(format!(
                                "xPlayer.clearMeta subValues should contain ^5string^1, received ^5{}^1, skipping...",
                                type_name(sub)
                            ))
                        }
                    }
                }
            }
            other => {
                return Err(format!(
                    "xPlayer.clearMeta ^5subValues^1 should be ^5string^1 or ^5table^1, received ^5{}^1!",
                    type_name(other)
                ))
            }
        }
        (source, p.metadata.clone())
    };
    client_event("esx:updatePlayerData", source, &[s("metadata"), metadata]);
    Ok(vec![])
}

// --- base ----------------------------------------------------------------------------------

fn set_coords(player: &P, coords: &Value) -> R {
    let Some(c) = coordinates(coords) else {
        return Ok(vec![Value::Boolean(false)]);
    };
    let ped = ped_of(player);
    if ped == 0 || !natives::does_entity_exist(ped) {
        return Ok(vec![Value::Boolean(false)]);
    }
    natives::set_entity_coords(
        ped,
        c[0].f() as f32,
        c[1].f() as f32,
        c[2].f() as f32,
        false,
        false,
        false,
        false,
    );
    natives::set_entity_heading(ped, c[3].f() as f32);
    let mut p = player.borrow_mut();
    update_cached(&mut p, c);
    p.last_valid = coordinates(&p.coords);
    Ok(vec![])
}

pub fn get_play_time(player: &P) -> Value {
    let current = is_current(player);
    let p = player.borrow();
    let last = Num::parse(&p.last_playtime).unwrap_or(Num::Int(0));
    if current {
        let online = natives::get_player_time_online(p.source.to_string());
        return last.add(Num::Int(online as i64)).value();
    }
    get(&p.metadata, "lastPlaytime")
        .and_then(Num::parse)
        .unwrap_or(last)
        .value()
}

fn set_group(player: &P, group: &Value) -> R {
    let (source, license, last) = {
        let p = player.borrow();
        (p.source, p.license.clone(), p.group.clone())
    };
    natives::execute_command(format!(
        "remove_principal identifier.{} group.{}",
        tostring(&license),
        tostring(&last)
    ));
    player.borrow_mut().group = group.clone();
    local_event(
        "esx:setGroup",
        &[Value::from(source), group.clone(), last.clone()],
    );
    client_event("esx:setGroup", source, &[group.clone(), last]);
    state_set(source, "group", group, true);
    natives::execute_command(format!(
        "add_principal identifier.{} group.{}",
        tostring(&license),
        tostring(group)
    ));
    Ok(vec![])
}

// --- methods -------------------------------------------------------------------------------

fn arg(args: &[Value], i: usize) -> &Value {
    args.get(i).unwrap_or(&Value::Nil)
}

fn one(v: Value) -> R {
    Ok(vec![v])
}

type Method = fn(&P, &[Value]) -> R;

/// The methods of xPlayer, by name.
pub const METHODS: &[(&str, Method)] = &[
    ("isCurrent", |p, _| one(Value::Boolean(is_current(p)))),
    ("triggerEvent", |p, a| {
        let Some(name) = str_of(arg(a, 0)) else {
            return Err("eventName should be string!".into());
        };
        let source = p.borrow().source;
        client_event(name, source, a.get(1..).unwrap_or(&[]));
        Ok(vec![])
    }),
    ("togglePaycheck", |p, a| {
        p.borrow_mut().paycheck_enabled = arg(a, 0).clone();
        Ok(vec![])
    }),
    ("isPaycheckEnabled", |p, _| {
        one(p.borrow().paycheck_enabled.clone())
    }),
    ("isAdmin", |p, _| {
        let source = p.borrow().source;
        one(Value::Boolean(is_player_admin_source(source, None)))
    }),
    ("setCoords", |p, a| set_coords(p, arg(a, 0))),
    ("getCoords", |p, a| {
        one(get_coords(p, truthy(arg(a, 0)), truthy(arg(a, 1)))?)
    }),
    ("kick", |p, a| {
        let source = p.borrow().source;
        natives::drop_player(source.to_string(), tostring(arg(a, 0)));
        Ok(vec![])
    }),
    ("getPlayTime", |p, _| one(get_play_time(p))),
    ("getIdentifier", |p, _| {
        one(s(p.borrow().identifier.as_str()))
    }),
    ("getSSN", |p, _| one(p.borrow().ssn.clone())),
    ("setGroup", |p, a| set_group(p, arg(a, 0))),
    ("getGroup", |p, _| one(p.borrow().group.clone())),
    ("set", |p, a| {
        let (source, variables) = {
            let mut x = p.borrow_mut();
            let key = arg(a, 0);
            match key {
                Value::String(k) => lua::set(
                    &mut x.variables,
                    k.as_str().unwrap_or(""),
                    arg(a, 1).clone(),
                ),
                Value::Nil => return Err("table index is nil".into()),
                other => {
                    if matches!(x.variables, Value::Array(ref v) if v.is_empty()) {
                        x.variables = Value::Map(Vec::new());
                    }
                    if let Value::Map(pairs) = &mut x.variables {
                        pairs.retain(|(k, _)| !lua::same_key(k, other));
                        if !arg(a, 1).is_nil() {
                            pairs.push((other.clone(), arg(a, 1).clone()));
                        }
                    }
                }
            }
            (x.source, x.variables.clone())
        };
        if *arg(a, 2) != Value::Boolean(false) {
            client_event("esx:updatePlayerData", source, &[s("variables"), variables]);
        }
        Ok(vec![])
    }),
    ("get", |p, a| {
        one(lua::get_key(&p.borrow().variables, arg(a, 0))
            .cloned()
            .unwrap_or(Value::Nil))
    }),
    ("getName", |p, _| one(p.borrow().name.clone())),
    ("setName", |p, a| {
        let source = p.borrow().source;
        p.borrow_mut().name = arg(a, 0).clone();
        state_set(source, "name", arg(a, 0), true);
        Ok(vec![])
    }),
    ("getSource", |p, _| one(Value::from(p.borrow().source))),
    ("getPlayerId", |p, _| one(Value::from(p.borrow().source))),
    ("executeCommand", |p, a| {
        if str_of(arg(a, 0)).is_none() {
            return Err("xPlayer.executeCommand must be of type string!".into());
        }
        let source = p.borrow().source;
        client_event("esx:executeCommand", source, &[arg(a, 0).clone()]);
        Ok(vec![])
    }),
    // accounts
    ("beginAccountOperation", |p, _| {
        let mut x = p.borrow_mut();
        if x.closing {
            return one(Value::Boolean(false));
        }
        x.pending_operations += 1;
        one(Value::Boolean(true))
    }),
    ("beginAccountShutdown", |p, _| {
        p.borrow_mut().closing = true;
        Ok(vec![])
    }),
    ("endAccountOperation", |p, _| {
        let mut x = p.borrow_mut();
        x.pending_operations = (x.pending_operations - 1).max(0);
        Ok(vec![])
    }),
    ("getPendingAccountOperations", |p, _| {
        one(Value::from(p.borrow().pending_operations))
    }),
    ("setMoney", |p, a| {
        if Num::of(arg(a, 0)).is_none() {
            return Err("money should be number!".into());
        }
        let money = esx_round(arg(a, 0))?;
        set_account_money(p, &s("money"), &money.value(), &Value::Nil)
    }),
    ("getMoney", |p, _| one(get_money(p))),
    ("addMoney", |p, a| {
        let money = esx_round(arg(a, 0))?;
        add_account_money(p, &s("money"), &money.value(), arg(a, 1))
    }),
    ("removeMoney", |p, a| {
        let money = esx_round(arg(a, 0))?;
        remove_account_money(p, &s("money"), &money.value(), arg(a, 1))
    }),
    ("getAccounts", |p, a| {
        one(accounts_value(&p.borrow(), truthy(arg(a, 0))))
    }),
    ("getAccount", |p, a| {
        let x = p.borrow();
        one(find_account(&x, arg(a, 0))
            .map(|i| account_value(&x.accounts[i], i))
            .unwrap_or(Value::Nil))
    }),
    ("setAccountMoney", |p, a| {
        set_account_money(p, arg(a, 0), arg(a, 1), arg(a, 2))
    }),
    ("addAccountMoney", |p, a| {
        add_account_money(p, arg(a, 0), arg(a, 1), arg(a, 2))
    }),
    ("removeAccountMoney", |p, a| {
        remove_account_money(p, arg(a, 0), arg(a, 1), arg(a, 2))
    }),
    // inventory
    ("getInventory", |p, a| {
        let x = p.borrow();
        one(if truthy(arg(a, 0)) {
            inventory_minimal(&x)
        } else {
            inventory_list(&x)
        })
    }),
    ("getInventoryItem", |p, a| {
        let Some(name) = str_of(arg(a, 0)) else {
            return one(Value::Nil);
        };
        if let Some(item) = p.borrow().items.get(name) {
            return one(item_value(item));
        }
        one(item_entry(name, Num::Int(0))
            .map(|i| item_value(&i))
            .unwrap_or(Value::Nil))
    }),
    ("addInventoryItem", |p, a| {
        add_inventory_item(p, arg(a, 0), arg(a, 1))
    }),
    ("removeInventoryItem", |p, a| {
        remove_inventory_item(p, arg(a, 0), arg(a, 1))
    }),
    ("setInventoryItem", |p, a| match str_of(arg(a, 0)) {
        Some(name) => set_inventory_item(p, name, arg(a, 1)),
        None => one(Value::Boolean(false)),
    }),
    ("getWeight", |p, _| one(p.borrow().weight.value())),
    ("getMaxWeight", |p, _| one(p.borrow().max_weight.clone())),
    ("canCarryItem", |p, a| {
        let weight = str_of(arg(a, 0)).and_then(registry::item_weight);
        let Some(weight) = weight else {
            println!(
                "[^3WARNING^7] Item ^5\"{}\"^7 was used but does not exist!",
                tostring(arg(a, 0))
            );
            return one(Value::Boolean(false));
        };
        let Some(count) = Num::of(arg(a, 1)) else {
            return Err(format!(
                "attempt to perform arithmetic on a {} value (local 'count')",
                type_name(arg(a, 1))
            ));
        };
        let x = p.borrow();
        let Some(max) = Num::of(&x.max_weight) else {
            return Err(format!(
                "attempt to compare number with {}",
                type_name(&x.max_weight)
            ));
        };
        one(Value::Boolean(x.weight.add(weight.mul(count)).le(max)))
    }),
    ("canSwapItem", |p, a| {
        let entry = |name: &Value| -> Option<Item> {
            let name = str_of(name)?;
            p.borrow()
                .items
                .get(name)
                .cloned()
                .or_else(|| item_entry(name, Num::Int(0)))
        };
        let (Some(first), Some(test)) = (entry(arg(a, 0)), entry(arg(a, 2))) else {
            return one(Value::Boolean(false));
        };
        let Some(first_count) = Num::of(arg(a, 1)) else {
            return Err(format!(
                "attempt to compare {} with number",
                type_name(arg(a, 1))
            ));
        };
        if !first_count.le(first.count) {
            return one(Value::Boolean(false));
        }
        let Some(test_count) = Num::of(arg(a, 3)) else {
            return Err(format!(
                "attempt to perform arithmetic on a {} value (local 'testItemCount')",
                type_name(arg(a, 3))
            ));
        };
        let x = p.borrow();
        let without = lua::round(x.weight.sub(first.weight.mul(first_count)));
        let with = lua::round(without.add(test.weight.mul(test_count)));
        let Some(max) = Num::of(&x.max_weight) else {
            return Err(format!(
                "attempt to compare number with {}",
                type_name(&x.max_weight)
            ));
        };
        one(Value::Boolean(with.le(max)))
    }),
    ("setMaxWeight", |p, a| {
        let Some(w) = Num::of(arg(a, 0))
            .filter(|w| !w.f().is_nan() && w.f() >= 0.0 && w.f() != f64::INFINITY)
        else {
            return one(Value::Boolean(false));
        };
        let source = {
            let mut x = p.borrow_mut();
            x.max_weight = w.value();
            x.source
        };
        client_event("esx:setMaxWeight", source, &[w.value()]);
        Ok(vec![])
    }),
    ("hasItem", |p, a| {
        let x = p.borrow();
        match str_of(arg(a, 0)).and_then(|n| x.items.get(n)) {
            Some(item) if Num::Int(1).le(item.count) => {
                Ok(vec![item_value(item), item.count.value()])
            }
            _ => one(Value::Boolean(false)),
        }
    }),
    // job
    ("getJob", |p, _| one(p.borrow().job.clone())),
    ("setJob", |p, a| set_job(p, arg(a, 0), arg(a, 1), arg(a, 2))),
    ("refreshJob", |p, _| refresh_job(p)),
    // weapons
    ("getLoadout", |p, a| {
        one(loadout_value(&p.borrow(), truthy(arg(a, 0))))
    }),
    ("addWeapon", |p, a| add_weapon(p, arg(a, 0), arg(a, 1))),
    ("addWeaponComponent", |p, a| {
        add_weapon_component(p, arg(a, 0), arg(a, 1))
    }),
    ("addWeaponAmmo", |p, a| {
        change_ammo(p, arg(a, 0), arg(a, 1), 1)
    }),
    ("updateWeaponAmmo", |p, a| {
        update_weapon_ammo(p, arg(a, 0), arg(a, 1))
    }),
    ("setWeaponTint", |p, a| {
        set_weapon_tint(p, arg(a, 0), arg(a, 1))
    }),
    ("getWeaponTint", |p, a| {
        let x = p.borrow();
        one(weapon_index(&x, arg(a, 0))
            .map(|i| x.loadout[i].tint.clone())
            .unwrap_or(Value::from(0)))
    }),
    ("removeWeapon", |p, a| remove_weapon(p, arg(a, 0))),
    ("removeWeaponComponent", |p, a| {
        remove_weapon_component(p, arg(a, 0), arg(a, 1))
    }),
    ("removeWeaponAmmo", |p, a| {
        change_ammo(p, arg(a, 0), arg(a, 1), -1)
    }),
    ("hasWeaponComponent", |p, a| {
        one(Value::Boolean(has_component(
            &p.borrow(),
            arg(a, 0),
            arg(a, 1),
        )))
    }),
    ("hasWeapon", |p, a| {
        one(Value::Boolean(
            weapon_index(&p.borrow(), arg(a, 0)).is_some(),
        ))
    }),
    ("getWeapon", |p, a| {
        let x = p.borrow();
        match weapon_index(&x, arg(a, 0)) {
            Some(i) => Ok(vec![Value::from(i as i64 + 1), weapon_value(&x.loadout[i])]),
            None => Ok(vec![Value::Nil, Value::Nil]),
        }
    }),
    // notifications
    ("showNotification", |p, a| {
        let source = p.borrow().source;
        client_event(
            "esx:showNotification",
            source,
            &[arg(a, 0), arg(a, 1), arg(a, 2), arg(a, 3), arg(a, 4)].map(Clone::clone),
        );
        Ok(vec![])
    }),
    ("showAdvancedNotification", |p, a| {
        let source = p.borrow().source;
        let args: Vec<Value> = (0..8).map(|i| arg(a, i).clone()).collect();
        client_event("esx:showAdvancedNotification", source, &args);
        Ok(vec![])
    }),
    ("showHelpNotification", |p, a| {
        let source = p.borrow().source;
        client_event(
            "esx:showHelpNotification",
            source,
            &[arg(a, 0), arg(a, 1), arg(a, 2), arg(a, 3)].map(Clone::clone),
        );
        Ok(vec![])
    }),
    // metadata
    ("getMeta", |p, a| get_meta(p, arg(a, 0), arg(a, 1))),
    ("setMeta", |p, a| {
        set_meta(p, arg(a, 0), arg(a, 1), arg(a, 2))
    }),
    ("clearMeta", |p, a| clear_meta(p, arg(a, 0), arg(a, 1))),
];

pub fn method_index(name: &str) -> Option<usize> {
    METHODS.iter().position(|(n, _)| *n == name)
}

/// Encodes the results of a method as the array a callback returns.
pub fn results(values: Vec<Value>) -> Result<Vec<u8>, String> {
    msgpack::pack(&values).map_err(|e| e.to_string())
}

fn make_methods(player: &P) -> Vec<CallbackHold> {
    METHODS
        .iter()
        .map(|(_, method)| {
            let weak: Weak<RefCell<XPlayer>> = Rc::downgrade(player);
            let method = *method;
            let callback = Callback::raw(move |args| {
                let Some(player) = weak.upgrade() else {
                    return Ok(vec![0x90]);
                };
                let values: Vec<Value> = msgpack::unpack(args).map_err(|e| e.to_string())?;
                results(method(&player, &values)?)
            });
            callback.hold()
        })
        .collect()
}

/// Calls a method by name, as RunStaticPlayerMethod does.
pub fn call_method(player: &P, name: &str, args: &[Value]) -> R {
    let overridden = player
        .borrow()
        .overrides
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, f)| f.clone());
    if let Some(f) = overridden {
        let Some(f) = lua::func(&f) else {
            return Err(format!(
                "attempt to call a {} value (field '{name}')",
                type_name(&f)
            ));
        };
        let packed = msgpack::pack_args(args).map_err(|e| e.to_string())?;
        let result = f.call_raw(&packed).map_err(|e| e.to_string())?;
        if result.is_empty() || result == [0xC0] {
            return Ok(Vec::new());
        }
        return msgpack::unpack(&result).map_err(|e| e.to_string());
    }
    match method_index(name) {
        Some(i) => (METHODS[i].1)(player, args),
        None => Err(format!(
            "Attempted to call invalid method on playerId {}: {}",
            player.borrow().source,
            name
        )),
    }
}

// --- the table that other resources receive ----------------------------------------------

/// The xPlayer table: its fields and its methods.
pub fn to_value(player: &P) -> Value {
    let p = player.borrow();
    let mut pairs: Vec<(Value, Value)> = Vec::with_capacity(24 + METHODS.len());
    let mut field = |k: &str, v: Value| {
        if !v.is_nil() {
            pairs.push((s(k), v));
        }
    };
    field("accounts", accounts_value(&p, false));
    field("coords", p.coords.clone());
    field("group", p.group.clone());
    field("identifier", s(p.identifier.as_str()));
    field("ssn", p.ssn.clone());
    field("inventory", inventory_list(&p));
    field("job", p.job.clone());
    field("loadout", loadout_value(&p, false));
    field("name", p.name.clone());
    field("playerId", Value::from(p.source));
    field("source", Value::from(p.source));
    field("variables", p.variables.clone());
    field("weight", p.weight.value());
    field("maxWeight", p.max_weight.clone());
    field("metadata", p.metadata.clone());
    field("lastPlaytime", p.last_playtime.clone());
    field("paycheckEnabled", p.paycheck_enabled.clone());
    field("admin", Value::Boolean(p.admin));
    field("license", p.license.clone());
    if p.spawned {
        field("spawned", Value::Boolean(true));
    }
    for ((name, _), hold) in METHODS.iter().zip(p.methods.iter()) {
        pairs.push((s(*name), lua::func_value(hold.ref_string())));
    }
    for (name, f) in &p.overrides {
        pairs.retain(|(k, _)| str_of(k) != Some(name.as_str()));
        pairs.push((s(name.as_str()), f.clone()));
    }
    Value::Map(pairs)
}

// --- function overrides (server/modules/player/overrides.lua) ------------------------------

thread_local! {
    /// `Core.PlayerFunctionOverrides`: the tables by index, in the order
    /// they were registered.
    static OVERRIDES: RefCell<Vec<(Value, Value)>> = const { RefCell::new(Vec::new()) };
}

/// `ESX.RegisterPlayerFunctionOverrides(index, overrides)`.
pub fn register_overrides(index: &Value, overrides: &Value) {
    OVERRIDES.with(|o| {
        let mut o = o.borrow_mut();
        match o.iter_mut().find(|(k, _)| lua::same_key(k, index)) {
            Some(entry) => entry.1 = overrides.clone(),
            None if !overrides.is_nil() => o.push((index.clone(), overrides.clone())),
            None => {}
        }
        o.retain(|(_, v)| !v.is_nil());
    });
}

/// `ESX.SetPlayerFunctionOverride(index)`: checks the index, as the
/// original; Lua ESX applies every registered table all the same.
pub fn set_override(index: &Value) {
    let known = OVERRIDES.with(|o| o.borrow().iter().any(|(k, _)| lua::same_key(k, index)));
    if !truthy(index) || !known {
        println!("[^3WARNING^7] No valid index provided.");
    }
}

/// `self[fnName] = fn(self)` for each function of each registered table.
fn apply_overrides(player: &P) {
    let tables = OVERRIDES.with(|o| o.borrow().clone());
    for (_, funcs) in tables {
        for (name, factory) in lua::pairs(&funcs) {
            let Some(factory) = lua::func(factory) else {
                println!(
                    "^1SCRIPT ERROR: attempt to call a {} value (local 'fn')^7",
                    type_name(factory)
                );
                continue;
            };
            let this = to_value(player);
            match factory.call::<_, Value>(&(this,)) {
                Ok(f) => {
                    let name = tostring(&name);
                    let mut p = player.borrow_mut();
                    p.overrides.retain(|(n, _)| *n != name);
                    if !f.is_nil() {
                        p.overrides.push((name, f));
                    }
                }
                Err(e) => println!("^1SCRIPT ERROR: {e}^7"),
            }
        }
    }
}
