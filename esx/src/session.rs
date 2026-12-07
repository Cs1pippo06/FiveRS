// SPDX-License-Identifier: GPL-3.0-only
//! Players that join, load, are created and leave
//! (server/modules/player/session/*), and saving them
//! (server/modules/player/save.lua).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::rc::{Rc, Weak};

use fivers::natives::server as natives;
use fivers::prelude::*;
use fivers::{FuncRef, Value};

use crate::bridge::{config_bool, config_get};
use crate::db;
use crate::json;
use crate::lua::{self, get, obj, s, str_of, tostring, truthy, Num};
use crate::player::{self, Account, NewPlayer, Weapon, XPlayer, P};
use crate::registry;

// --- natives that the benchmark replaces -----------------------------------------------

/// `GetPlayerName(id)`.
pub fn player_name(id: i64) -> Option<String> {
    #[cfg(feature = "bench")]
    if let Some(name) = crate::bench::player_name(id) {
        return Some(name);
    }
    natives::get_player_name(id.to_string())
}

fn identifier_by_type(id: i64, kind: &str) -> Option<String> {
    #[cfg(feature = "bench")]
    if let Some(identifier) = crate::bench::identifier(id, kind) {
        return Some(identifier);
    }
    natives::get_player_identifier_by_type(id.to_string(), kind)
}

/// `ESX.GetIdentifier(playerId)`.
pub fn get_identifier(id: i64) -> Result<String, String> {
    get_identifier_counted(id).map(|(identifier, _)| identifier)
}

/// `ESX.GetIdentifier(playerId)` with its second result, the count of
/// `gsub`.
pub fn get_identifier_counted(id: i64) -> Result<(String, i64), String> {
    if natives::get_convar_int("sv_fxdkMode", 0) == 1 {
        return Ok(("ESX-DEBUG-LICENCE".into(), 0));
    }
    let kind = tostring(&config_get("Identifier"));
    let identifier = identifier_by_type(id, &kind).ok_or_else(|| {
        format!(
            "[ESX] GetIdentifier failed: no identifier found for playerId {id} with type '{kind}'"
        )
    })?;
    let prefix = format!("{kind}:");
    let count = identifier.matches(prefix.as_str()).count() as i64;
    Ok((identifier.replace(&prefix, ""), count))
}

fn drop_player(id: i64, reason: &str) {
    natives::drop_player(id.to_string(), reason);
}

// --- loading --------------------------------------------------------------------------

pub struct Loading {
    identifier: String,
}

thread_local! {
    static LOADING: RefCell<HashMap<i64, Rc<Loading>>> = RefCell::new(HashMap::new());
    static JOB_COUNTS: RefCell<HashMap<String, i64>> = RefCell::new(HashMap::new());
    static PLAYER_COUNT: Cell<i64> = const { Cell::new(0) };
}

/// `Core.PlayerSession.IsPlayerLoadActive(playerId, loading)`.
fn is_load_active(id: i64, loading: Option<&Rc<Loading>>) -> bool {
    if player_name(id).is_none() {
        return false;
    }
    let Some(loading) = loading else {
        return true;
    };
    let current = LOADING.with(|l| l.borrow().get(&id).is_some_and(|x| Rc::ptr_eq(x, loading)));
    current && get_identifier(id).ok().as_deref() == Some(loading.identifier.as_str())
}

fn cancel_load(id: i64) {
    LOADING.with(|l| l.borrow_mut().remove(&id));
}

async fn wait_for_jobs(id: i64, loading: Option<&Rc<Loading>>) -> bool {
    while !registry::jobs_loaded() {
        if loading.is_some() && !is_load_active(id, loading) {
            return false;
        }
        wait(50).await;
    }
    true
}

fn set_job_count(job: &str, count: i64) {
    let count = count.max(0);
    JOB_COUNTS.with(|c| c.borrow_mut().insert(job.to_string(), count));
    let _ = StateBag::global().set(&format!("{job}:count"), &count);
}

pub fn job_count(job: &str) -> i64 {
    JOB_COUNTS.with(|c| c.borrow().get(job).copied().unwrap_or(0))
}

fn increment_job(job: &str) {
    set_job_count(job, job_count(job) + 1);
}

fn decrement_job(job: &str) {
    set_job_count(job, job_count(job) - 1);
}

fn set_player_count(count: i64) {
    PLAYER_COUNT.with(|c| c.set(count));
    let _ = StateBag::global().set("playerCount", &count);
}

pub fn reset_player_count() {
    set_player_count(0);
}

/// `Core.PlayerSession.OnPlayerJoined(playerId, loading)`.
pub async fn on_player_joined(id: i64, loading: Option<Rc<Loading>>) -> Result<(), String> {
    let Ok(identifier) = get_identifier(id) else {
        drop_player(id, "there was an error loading your character!\nError code: identifier-missing-ingame\n\nThe cause of this error is not known, your identifier could not be found. Please come back later or report this problem to the server administration team.");
        return Ok(());
    };
    if player::by_identifier(&identifier).is_some() {
        drop_player(id, &format!("there was an error loading your character!\nError code: identifier-active-ingame\n\nThis error is caused by a player on this server who has the same identifier as you have. Make sure you are not playing on the same Rockstar account.\n\nYour Rockstar identifier: {identifier}"));
        return Ok(());
    }
    let result = db::call(
        "scalar",
        "SELECT 1 FROM users WHERE identifier = ?",
        Value::Array(vec![s(identifier.as_str())]),
    )
    .await?;
    if !is_load_active(id, loading.as_ref()) {
        return Ok(());
    }
    if truthy(&result) {
        load_esx_player(identifier, id, false, loading).await
    } else {
        create_esx_player(identifier, id, loading).await
    }
}

/// The `esx:onPlayerJoined` event of a client.
async fn join_player(id: i64) -> Result<(), String> {
    let busy = player::get_player(id).is_some() || LOADING.with(|l| l.borrow().contains_key(&id));
    if busy || player_name(id).is_none() {
        return Ok(());
    }
    let Ok(identifier) = get_identifier(id) else {
        drop_player(
            id,
            "There was an error loading your character: identifier missing.",
        );
        return Ok(());
    };
    let loading = Rc::new(Loading { identifier });
    LOADING.with(|l| l.borrow_mut().insert(id, loading.clone()));
    let result = async {
        if !wait_for_jobs(id, Some(&loading)).await || !is_load_active(id, Some(&loading)) {
            return Ok(());
        }
        on_player_joined(id, Some(loading.clone())).await
    }
    .await;
    let current = LOADING.with(|l| l.borrow().get(&id).is_some_and(|x| Rc::ptr_eq(x, &loading)));
    if current {
        cancel_load(id);
    }
    result
}

fn decode_object(value: Option<&Value>) -> Option<Value> {
    match value {
        Some(v @ (Value::Map(_) | Value::Array(_))) => Some(v.clone()),
        Some(Value::String(text)) => match text
            .as_str()
            .filter(|t| !t.is_empty())
            .and_then(json::decode)
        {
            Some(v @ (Value::Map(_) | Value::Array(_))) => Some(v),
            _ => None,
        },
        _ => None,
    }
}

/// `json.decode` of a column that is not empty. For text that is not JSON
/// the error is what Lua raises when it iterates the nil that json.decode
/// gives.
fn decode_column(value: Option<&Value>) -> Result<Option<Value>, String> {
    match value {
        Some(Value::String(text)) if !text.as_str().unwrap_or("").is_empty() => {
            json::decode(text.as_str().unwrap_or(""))
                .map(Some)
                .ok_or_else(|| {
                    "bad argument #1 to 'for iterator' (table expected, got nil)".to_string()
                })
        }
        _ => Ok(None),
    }
}

fn load_query() -> String {
    let mut query = String::from(
        "SELECT `accounts`, `ssn`, `job`, `job_grade`, `group`, `position`, `inventory`, `skin`, `loadout`, `metadata`",
    );
    if config_bool("Multichar") || config_bool("Identity") {
        query.push_str(", `firstname`, `lastname`, `dateofbirth`, `sex`, `height`");
    }
    query.push_str(" FROM `users` WHERE identifier = ?");
    query
}

async fn load_player(
    identifier: String,
    id: i64,
    is_new: bool,
    loading: Option<Rc<Loading>>,
) -> Result<(), String> {
    if !is_load_active(id, loading.as_ref()) {
        return Ok(());
    }
    let result = db::call(
        "prepare",
        &load_query(),
        Value::Array(vec![s(identifier.as_str())]),
    )
    .await?;
    if !is_load_active(id, loading.as_ref()) {
        return Ok(());
    }
    if !matches!(result, Value::Map(_)) {
        println!("[^1ERROR^7] esx_core could not load data for identifier ^5{identifier}^7");
        drop_player(id, "There was an error loading your character!\nError code: data-load-failed\n\nYour character data could not be retrieved. Please reconnect, and contact the server administration team if this keeps happening.");
        return Ok(());
    }

    // json.decode gives nil for text that is not JSON: `or {}` takes over.
    let saved = decode_column(get(&result, "accounts"))
        .ok()
        .flatten()
        .unwrap_or_else(lua::empty);
    let starting = config_get("StartingAccountMoney");
    let mut accounts = Vec::new();
    for (name, data) in lua::pairs(&config_get("Accounts")) {
        let round = match get(data, "round") {
            None => true,
            Some(v) => truthy(v),
        };
        let money = lua::get_key(&saved, &name)
            .or_else(|| lua::get_key(&starting, &name))
            .and_then(Num::of)
            .unwrap_or(Num::Int(0));
        accounts.push(Account {
            name: tostring(&name),
            money,
            label: get(data, "label").cloned().unwrap_or(Value::Nil),
            round,
        });
    }

    let ssn = get(&result, "ssn").cloned().unwrap_or(Value::Nil);
    let mut job_name = get(&result, "job").cloned().unwrap_or(Value::Nil);
    let mut grade = tostring(get(&result, "job_grade").unwrap_or(&Value::Nil));
    if !registry::does_job_exist(&job_name, &s(grade.as_str())) {
        println!(
            "[^3WARNING^7] Ignoring invalid job for ^5{identifier}^7 [job: ^5{}^7, grade: ^5{grade}^7]",
            tostring(&job_name)
        );
        job_name = s("unemployed");
        grade = "0".into();
    }
    let job_def = registry::job(str_of(&job_name).unwrap_or("")).unwrap_or(Value::Nil);
    let grade_row = registry::grade(&job_def, &grade).unwrap_or(Value::Nil);
    let grade_number = lua::parse_number(&grade)
        .map(Num::value)
        .unwrap_or(Value::Nil);
    let mut job = player::job_table(&job_def, &grade_row, Value::Nil, grade_number);
    lua::set(&mut job, "onDuty", Value::Nil);

    let counts = decode_object(get(&result, "inventory")).unwrap_or_else(lua::empty);
    let (inventory, weight) = player::build_inventory(&counts);

    let group = match get(&result, "group") {
        Some(g) if str_of(g) == Some("superadmin") => {
            println!("[^3WARNING^7] ^5Superadmin^7 detected, setting group to ^5admin^7");
            s("admin")
        }
        Some(g) => g.clone(),
        None => s("user"),
    };

    let mut loadout = Vec::new();
    if let Some(saved) = decode_column(get(&result, "loadout"))? {
        for (name, weapon) in lua::pairs(&saved) {
            if let Ok(label) = crate::weapons::label(&name) {
                loadout.push(Weapon {
                    name: tostring(&name),
                    ammo: get(weapon, "ammo").cloned().unwrap_or(Value::Nil),
                    label,
                    components: get(weapon, "components")
                        .map(|c| lua::ipairs(c).into_iter().cloned().collect())
                        .unwrap_or_default(),
                    tint: get(weapon, "tintIndex").cloned().unwrap_or(Value::from(0)),
                });
            }
        }
    }

    let coordinates = match decode_object(get(&result, "position"))
        .as_ref()
        .and_then(player::coordinates)
    {
        Some(c) => c,
        None => {
            let Some(c) = player::default_coordinates() else {
                println!("[^1ERROR^7] No valid Config.DefaultSpawns for player ^5{identifier}^7");
                drop_player(id, "There was an error loading your character!\nError code: invalid-spawn-config\n\nContact the server administration team.");
                return Ok(());
            };
            if get(&result, "position")
                .and_then(str_of)
                .is_some_and(|p| !p.is_empty())
            {
                println!("[^3WARNING^7] Invalid saved position for ^5{identifier}^7; using a configured spawn.");
            }
            c
        }
    };
    let sex = get(&result, "sex").cloned().unwrap_or(Value::Nil);
    let skin = decode_object(get(&result, "skin")).unwrap_or_else(|| {
        obj(vec![(
            "sex",
            Value::from(if str_of(&sex) == Some("f") { 1 } else { 0 }),
        )])
    });
    let metadata = decode_column(get(&result, "metadata"))
        .ok()
        .flatten()
        .unwrap_or_else(lua::empty);
    let name = player_name(id).map(s).unwrap_or(Value::Nil);

    let player = player::create(NewPlayer {
        source: id,
        identifier: identifier.clone(),
        ssn: ssn.clone(),
        group,
        accounts,
        inventory,
        weight,
        job,
        loadout,
        name: name.clone(),
        coords: player::coords_table(coordinates),
        metadata,
    });
    set_player_count(PLAYER_COUNT.with(Cell::get) + 1);
    player::insert(&player);

    let mut first_name = s("John");
    let mut last_name = s("Doe");
    let mut dateofbirth = s("01/01/2000");
    let mut height = Value::from(120);
    let mut user_sex = Value::Nil;
    let mut user_name = name;
    if let Some(first) = get(&result, "firstname").filter(|f| str_of(f) != Some("")) {
        let last = get(&result, "lastname").cloned().unwrap_or(Value::Nil);
        first_name = first.clone();
        last_name = last.clone();
        user_name = s(format!("{} {}", tostring(first), tostring(&last)));
        player::call_method(&player, "set", &[s("firstName"), first.clone()])?;
        player::call_method(&player, "set", &[s("lastName"), last])?;
        player::call_method(&player, "setName", &[user_name.clone()])?;
        if let Some(dob) = get(&result, "dateofbirth") {
            dateofbirth = dob.clone();
            player::call_method(&player, "set", &[s("dateofbirth"), dob.clone()])?;
        }
        if !sex.is_nil() {
            user_sex = sex.clone();
            player::call_method(&player, "set", &[s("sex"), sex.clone()])?;
        }
        if let Some(h) = get(&result, "height") {
            height = h.clone();
            player::call_method(&player, "set", &[s("height"), h.clone()])?;
        }
    }

    let _ = events::trigger_event("esx:playerLoaded", &(id, player::to_value(&player), is_new));

    let user_data = {
        let p = player.borrow();
        let mut data = obj(vec![
            ("accounts", player::accounts_value(&p, false)),
            ("inventory", player::to_inventory(&p)),
            ("loadout", player::loadout_value(&p, false)),
            ("weight", p.weight.value()),
            ("name", user_name),
            ("identifier", s(identifier.as_str())),
            ("firstName", first_name),
            ("lastName", last_name),
            ("dateofbirth", dateofbirth),
            ("height", height),
            ("dead", Value::Boolean(false)),
            ("ssn", ssn),
            ("job", p.job.clone()),
            ("group", p.group.clone()),
            ("coords", p.coords.clone()),
            ("skin", skin.clone()),
            ("metadata", p.metadata.clone()),
            ("maxWeight", p.max_weight.clone()),
            ("variables", p.variables.clone()),
        ]);
        if !user_sex.is_nil() {
            lua::set(&mut data, "sex", user_sex);
        }
        data
    };
    let mut user_data = user_data;
    lua::set(&mut user_data, "money", player::get_money(&player));
    let _ = events::trigger_client_event("esx:playerLoaded", id as i32, &(user_data, is_new, skin));
    let _ = events::trigger_client_event(
        "esx:registerSuggestions",
        id as i32,
        &(crate::shared::registered_commands(),),
    );
    let shown = tostring(&player.borrow().name);
    println!("[^2INFO^0] Player ^5\"{shown}\"^0 has connected to the server. ID: ^5{id}^7");
    Ok(())
}

/// `loadESXPlayer(identifier, playerId, isNew, loading)`.
pub async fn load_esx_player(
    identifier: String,
    id: i64,
    is_new: bool,
    loading: Option<Rc<Loading>>,
) -> Result<(), String> {
    let key = identifier.clone();
    let (result, _) = with_persistence(
        &key,
        move |existing| async move {
            if existing.is_some() {
                drop_player(id, "There is already an active session for this character.");
                return Ok((Value::Nil, Value::Nil));
            }
            load_player(identifier, id, is_new, loading).await?;
            Ok((Value::Nil, Value::Nil))
        },
        false,
    )
    .await?;
    let _ = result;
    Ok(())
}

// --- creation -----------------------------------------------------------------------------

/// `Core.generateSSN(true)`: a number that is valid, without looking in
/// the database.
pub fn ssn_candidate() -> String {
    const RESERVED: [&str; 3] = ["078-05-1120", "219-09-9999", "123-45-6789"];
    loop {
        let area = lua::random(1, 899);
        if area == 666 {
            continue;
        }
        let group = lua::random(1, 99);
        let serial = lua::random(1, 9999);
        if area == 987 && group == 65 && (4320..=4329).contains(&serial) {
            continue;
        }
        let candidate = format!("{area:03}-{group:02}-{serial:04}");
        if !RESERVED.contains(&candidate.as_str()) {
            return candidate;
        }
    }
}

/// `Core.generateSSN()`.
async fn generate_ssn() -> Result<String, String> {
    loop {
        let candidate = ssn_candidate();
        let exists = db::call(
            "scalar",
            "SELECT 1 FROM `users` WHERE `ssn` = ? LIMIT 1",
            Value::Array(vec![s(candidate.as_str())]),
        )
        .await?;
        if !truthy(&exists) {
            return Ok(candidate);
        }
    }
}

/// `Core.PlayerSession.CreateESXPlayer(identifier, playerId, data, loading)`.
async fn create_esx_player(
    identifier: String,
    id: i64,
    loading: Option<Rc<Loading>>,
) -> Result<(), String> {
    if !is_load_active(id, loading.as_ref()) {
        return Ok(());
    }
    let mut accounts = Value::Map(Vec::new());
    for (name, money) in lua::pairs(&config_get("StartingAccountMoney")) {
        lua::set(&mut accounts, &tostring(&name), money.clone());
    }
    let mut group = "user";
    if player::is_player_admin_source(id, None) {
        println!(
            "[^2INFO^0] Player ^5{id}^0 Has been granted admin permissions via ^5Ace Perms^7."
        );
        group = "admin";
    }
    let mut query = String::from(
        "INSERT INTO `users` SET `accounts` = ?, `identifier` = ?, `ssn` = ?, `group` = ?",
    );
    let mut parameters = vec![
        s(json::encode(&accounts)),
        s(identifier.as_str()),
        s(generate_ssn().await?),
        s(group),
    ];
    let starting = config_get("StartingInventoryItems");
    if truthy(&starting) {
        query.push_str(", `inventory` = ?");
        parameters.push(s(json::encode(&starting)));
    }
    db::call("prepare", &query, Value::Array(parameters)).await?;
    if is_load_active(id, loading.as_ref()) {
        load_esx_player(identifier, id, true, loading).await?;
    }
    Ok(())
}

// --- leaving ----------------------------------------------------------------------------------

/// `Core.PlayerSession.OnPlayerDropped(playerId, reason, cb)`. Without a
/// callback, it returns once the player is saved and removed.
pub async fn on_player_dropped(id: i64, reason: Value, cb: Option<DropCallback>) {
    cancel_load(id);
    let (signal, slot) = db::pending();
    let done: Rc<RefCell<Option<DropCallback>>> = Rc::new(RefCell::new(None));
    let waiting = cb.is_none();
    match cb {
        Some(cb) => *done.borrow_mut() = Some(cb),
        None => {
            let slot = slot.clone();
            *done.borrow_mut() = Some(Box::new(move || db::resolve(&slot, Ok(Value::Nil))));
        }
    }
    let resolve = {
        let done = done.clone();
        Rc::new(move || {
            if let Some(f) = done.borrow_mut().take() {
                f();
            }
        })
    };
    let Some(player) = player::get_player(id) else {
        resolve();
        return;
    };
    let _ = player::call_method(&player, "beginAccountShutdown", &[]);
    let _ = events::trigger_event("esx:playerDropped", &(id, reason));
    decrement_job(&player::job_name(&player));
    while player.borrow().pending_operations > 0 {
        wait(50).await;
    }
    save_player(
        Some(player.clone()),
        Some(finish_drop(player, resolve)),
        true,
    );
    if waiting {
        let _ = signal.await;
    }
}

fn finish_drop(player: P, resolve: Rc<dyn Fn()>) -> Box<dyn FnOnce(bool)> {
    Box::new(move |success| {
        if !success {
            println!(
                "[es_extended] Final save failed for {}; retaining session and retrying",
                player.borrow().identifier
            );
            set_timeout(5000, move || {
                save_player(
                    Some(player.clone()),
                    Some(finish_drop(player, resolve)),
                    true,
                );
            });
            return;
        }
        set_player_count((PLAYER_COUNT.with(Cell::get) - 1).max(0));
        player::remove(&player);
        resolve();
    })
}

// --- saving -----------------------------------------------------------------------------------

const SAVE_QUERY: &str = "UPDATE `users` SET `accounts` = ?, `job` = ?, `job_grade` = ?, `group` = ?, `position` = ?, `inventory` = ?, `loadout` = ?, `metadata` = ? WHERE `identifier` = ?";
const SAVE_BATCH_SIZE: usize = 25;
const SAVE_BATCH_INTERVAL: u32 = 50;

type SaveCallback = Box<dyn FnOnce(bool)>;

struct Request {
    player: P,
    callbacks: Vec<SaveCallback>,
    force: bool,
}

#[derive(Default)]
struct Queue {
    busy: bool,
    pending: Option<Request>,
}

#[derive(Default)]
struct AllSave {
    saving: bool,
    callbacks: Vec<SaveCallback>,
    repeat: bool,
    failed: bool,
}

/// A callback to run once.
type DropCallback = Box<dyn FnOnce()>;

/// What the last save wrote for a player: the player, the parameters as
/// text, and when.
type Fingerprint = (Weak<RefCell<XPlayer>>, String, i64);

thread_local! {
    static QUEUES: RefCell<HashMap<String, Queue>> = RefCell::new(HashMap::new());
    static LOCKS: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    static FINGERPRINTS: RefCell<HashMap<usize, Fingerprint>> = RefCell::new(HashMap::new());
    static ALL: RefCell<AllSave> = RefCell::new(AllSave::default());
    /// While SavePlayers saves a batch: the writes, sent together after.
    static COLLECT: RefCell<Option<Vec<Write>>> = const { RefCell::new(None) };
}

fn key_of(player: &P) -> usize {
    Rc::as_ptr(player) as usize
}

fn forget_fingerprint(player: &P) {
    FINGERPRINTS.with(|f| f.borrow_mut().remove(&key_of(player)));
}

fn fingerprint_of(player: &P) -> Option<(String, i64)> {
    FINGERPRINTS.with(|f| {
        let mut f = f.borrow_mut();
        f.retain(|_, (weak, _, _)| weak.strong_count() > 0);
        f.get(&key_of(player)).map(|(_, v, t)| (v.clone(), *t))
    })
}

fn update_health_and_armor(player: &P) -> Result<(), String> {
    let source = player.borrow().source;
    let ped = if player::is_current(player) {
        natives::get_player_ped(source.to_string())
    } else {
        0
    };
    if ped != 0 && natives::does_entity_exist(ped) {
        let dead = Player::new(source as i32)
            .state()
            .get::<Value>("isDead")
            .ok()
            .flatten()
            .is_some_and(|v| truthy(&v));
        if !dead {
            let health = natives::get_entity_health(ped) as i64;
            let armor = natives::get_ped_armour(ped) as i64;
            let mut p = player.borrow_mut();
            lua::set(&mut p.metadata, "health", Value::from(health));
            lua::set(&mut p.metadata, "armor", Value::from(armor));
        }
    }
    let playtime = player::get_play_time(player);
    lua::set(&mut player.borrow_mut().metadata, "lastPlaytime", playtime);
    Ok(())
}

fn execute_save(player: P, force: bool, cb: SaveCallback) -> Result<(), (String, SaveCallback)> {
    if !player.borrow().spawned {
        cb(true);
        return Ok(());
    }
    if let Err(e) = update_health_and_armor(&player) {
        return Err((e, cb));
    }
    let coords = match player::get_coords(&player, false, true) {
        Ok(c) => c,
        Err(e) => return Err((e, cb)),
    };
    let (parameters, fingerprint, identifier) = {
        let p = player.borrow();
        let job_name = get(&p.job, "name").cloned().unwrap_or(Value::Nil);
        let job_grade = get(&p.job, "grade").cloned().unwrap_or(Value::Nil);
        let parameters = vec![
            s(json::encode(&player::accounts_value(&p, true))),
            job_name,
            job_grade,
            p.group.clone(),
            s(json::encode(&coords)),
            s(json::encode(&player::to_inventory_minimal(&p))),
            s(json::encode(&player::loadout_value(&p, true))),
            s(json::encode(&p.metadata)),
            s(p.identifier.as_str()),
        ];
        let mut metadata = p.metadata.clone();
        lua::set(&mut metadata, "lastPlaytime", Value::Nil);
        if matches!(&metadata, Value::Map(m) if m.is_empty()) {
            metadata = lua::empty();
        }
        let mut list: Vec<Value> = parameters[..7].to_vec();
        list.push(metadata);
        (
            parameters,
            json::encode(&Value::Array(list)),
            p.identifier.clone(),
        )
    };
    if !force {
        if let Some((previous, time)) = fingerprint_of(&player) {
            if previous == fingerprint && natives::get_game_timer() - time < 60000 {
                cb(true);
                return Ok(());
            }
        }
    }
    let write = Write {
        parameters,
        identifier,
        done: Box::new(move |affected| confirm(player, fingerprint, affected, cb)),
    };
    let write = COLLECT.with(|c| match c.borrow_mut().as_mut() {
        Some(list) => {
            list.push(write);
            None
        }
        None => Some(write),
    });
    if let Some(write) = write {
        spawn_now(async move {
            let affected = write_one(&write.parameters, &write.identifier).await;
            (write.done)(affected);
        });
    }
    Ok(())
}

/// `confirmed(affectedRows)` of the original: the save succeeded when the
/// UPDATE matched at most one row.
fn confirm(player: P, fingerprint: String, affected: Option<Num>, cb: SaveCallback) {
    let success = affected.is_some_and(|a| Num::Int(0).le(a) && a.le(Num::Int(1)));
    if success {
        let weak = Rc::downgrade(&player);
        let time = natives::get_game_timer();
        FINGERPRINTS.with(|f| {
            f.borrow_mut()
                .insert(key_of(&player), (weak, fingerprint, time))
        });
    }
    if affected.is_some_and(|a| a.eq(Num::Int(1))) {
        let (name, source) = {
            let p = player.borrow();
            (tostring(&p.name), p.source)
        };
        println!("[^2INFO^7] Saved player ^5\"{name}^7\"");
        let _ = events::trigger_event("esx:playerSaved", &(source, player::to_value(&player)));
    }
    cb(success);
}

/// The UPDATE of one player, and the COUNT of the original when it
/// changed no row: the affected rows, or None for a failure.
async fn write_one(parameters: &[Value], identifier: &str) -> Option<Num> {
    let affected = db::call("prepare", SAVE_QUERY, Value::Array(parameters.to_vec()))
        .await
        .ok()
        .and_then(|v| Num::of(&v));
    if !affected.is_some_and(|a| a.eq(Num::Int(0))) {
        return affected;
    }
    let count = db::call(
        "scalar",
        "SELECT COUNT(*) FROM users WHERE identifier = ?",
        Value::Array(vec![s(identifier)]),
    )
    .await
    .ok()
    .and_then(|v| Num::parse(&v));
    count
        .is_some_and(|c| c.eq(Num::Int(1)))
        .then_some(Num::Int(0))
}

/// The write of a player's save, held while a batch of SavePlayers is
/// collected.
struct Write {
    parameters: Vec<Value>,
    identifier: String,
    done: Box<dyn FnOnce(Option<Num>)>,
}

/// The columns of SAVE_QUERY, in the order of its parameters.
const SAVE_COLUMNS: [&str; 8] = [
    "accounts",
    "job",
    "job_grade",
    "group",
    "position",
    "inventory",
    "loadout",
    "metadata",
];

/// Writes the saves of a batch with one UPDATE, where the original sends
/// one per player: `SET col = CASE identifier WHEN ? THEN ? ... END`. The
/// database counts matched rows (oxmysql connects with CLIENT_FOUND_ROWS),
/// so a player's UPDATE affects one row exactly when the player has a row:
/// one SELECT, sent at the same time, tells which. If the UPDATE fails, each
/// player is written alone, as in the original, so that one bad row does
/// not fail the others.
async fn write_batch(writes: Vec<Write>) {
    if writes.len() == 1 {
        for write in writes {
            let affected = write_one(&write.parameters, &write.identifier).await;
            (write.done)(affected);
        }
        return;
    }
    let whens = vec!["WHEN ? THEN ?"; writes.len()].join(" ");
    let marks = vec!["?"; writes.len()].join(", ");
    let sets: Vec<String> = SAVE_COLUMNS
        .iter()
        .map(|c| format!("`{c}` = CASE `identifier` {whens} END"))
        .collect();
    let query = format!(
        "UPDATE `users` SET {} WHERE `identifier` IN ({marks})",
        sets.join(", ")
    );
    let mut parameters = Vec::with_capacity(writes.len() * (SAVE_COLUMNS.len() * 2 + 1));
    for column in 0..SAVE_COLUMNS.len() {
        for w in &writes {
            parameters.push(s(w.identifier.as_str()));
            parameters.push(w.parameters.get(column).cloned().unwrap_or(Value::Nil));
        }
    }
    let identifiers: Vec<Value> = writes.iter().map(|w| s(w.identifier.as_str())).collect();
    parameters.extend(identifiers.iter().cloned());

    // Both go at once: an UPDATE does not make rows, so the SELECT gives the
    // same answer before or after it.
    let update = db::call("update", &query, Value::Array(parameters));
    let found = db::call(
        "query",
        &format!("SELECT `identifier` FROM `users` WHERE `identifier` IN ({marks})"),
        Value::Array(identifiers),
    );
    let updated = update.await.ok().and_then(|v| Num::of(&v)).is_some();
    if !updated {
        for write in writes {
            spawn_now(async move {
                let affected = write_one(&write.parameters, &write.identifier).await;
                (write.done)(affected);
            });
        }
        return;
    }
    // The comparison of the column is not case sensitive, as in the WHERE.
    let existing: Option<HashSet<String>> = found.await.ok().map(|rows| {
        lua::ipairs(&rows)
            .into_iter()
            .filter_map(|row| {
                get(row, "identifier")
                    .and_then(str_of)
                    .map(str::to_lowercase)
            })
            .collect()
    });
    for write in writes {
        let affected = match &existing {
            Some(set) => set
                .contains(&write.identifier.to_lowercase())
                .then_some(Num::Int(1)),
            None => None,
        };
        (write.done)(affected);
    }
}

fn pump_save(identifier: &str) {
    if LOCKS.with(|l| l.borrow().contains(identifier)) {
        return;
    }
    let request = QUEUES.with(|q| {
        let mut q = q.borrow_mut();
        let queue = q.get_mut(identifier)?;
        if queue.busy {
            return None;
        }
        let request = queue.pending.take()?;
        queue.busy = true;
        Some(request)
    });
    let Some(Request {
        player,
        callbacks,
        force,
    }) = request
    else {
        return;
    };
    let key = identifier.to_string();
    let finish: SaveCallback = Box::new(move |success| {
        QUEUES.with(|q| {
            if let Some(queue) = q.borrow_mut().get_mut(&key) {
                queue.busy = false;
            }
        });
        for callback in callbacks {
            callback(success);
        }
        let again = QUEUES.with(|q| {
            let mut q = q.borrow_mut();
            match q.get(&key) {
                Some(queue) if queue.pending.is_some() => true,
                Some(queue) if !queue.busy => {
                    q.remove(&key);
                    false
                }
                _ => false,
            }
        });
        if again {
            pump_save(&key);
        }
    });
    if let Err((error, finish)) = execute_save(player, force, finish) {
        println!("[es_extended] save failed for {identifier}: {error}");
        finish(false);
    }
}

/// `Core.SavePlayer(xPlayer, cb, force)`.
pub fn save_player(player: Option<P>, cb: Option<SaveCallback>, force: bool) {
    let Some(player) = player else {
        if let Some(cb) = cb {
            cb(false);
        }
        return;
    };
    let identifier = player.borrow().identifier.clone();
    QUEUES.with(|q| {
        let mut q = q.borrow_mut();
        let queue = q.entry(identifier.clone()).or_default();
        let request = queue.pending.get_or_insert_with(|| Request {
            player: player.clone(),
            callbacks: Vec::new(),
            force: false,
        });
        request.player = player.clone();
        request.force = request.force || force;
        if let Some(cb) = cb {
            request.callbacks.push(cb);
        }
    });
    pump_save(&identifier);
}

/// `Core.SavePlayers(cb)`.
pub fn save_players(cb: Option<SaveCallback>) {
    let start_now = ALL.with(|a| {
        let mut a = a.borrow_mut();
        if let Some(cb) = cb {
            a.callbacks.push(cb);
        }
        if a.saving {
            a.repeat = true;
            return false;
        }
        a.saving = true;
        true
    });
    if !start_now {
        return;
    }
    spawn_now(async {
        let players: Vec<P> = player::all()
            .into_iter()
            .filter(|p| p.borrow().spawned)
            .collect();
        let mut all_succeeded = true;
        if !players.is_empty() {
            let start = natives::get_game_timer();
            let total = players.len();
            let mut saved = 0;
            let mut index = 0;
            while index < total {
                let last = (index + SAVE_BATCH_SIZE).min(total);
                let batch: Vec<P> = players[index..last]
                    .iter()
                    .filter(|p| player::is_current(p))
                    .cloned()
                    .collect();
                if !batch.is_empty() {
                    let (signal, slot) = db::pending();
                    let pending = Rc::new(Cell::new(batch.len()));
                    let failed = Rc::new(Cell::new(false));
                    COLLECT.with(|c| *c.borrow_mut() = Some(Vec::new()));
                    for p in &batch {
                        let pending = pending.clone();
                        let failed = failed.clone();
                        let slot = slot.clone();
                        save_player(
                            Some(p.clone()),
                            Some(Box::new(move |success| {
                                if !success {
                                    failed.set(true);
                                }
                                pending.set(pending.get() - 1);
                                if pending.get() == 0 {
                                    db::resolve(&slot, Ok(Value::Nil));
                                }
                            })),
                            false,
                        );
                    }
                    let writes = COLLECT.with(|c| c.borrow_mut().take()).unwrap_or_default();
                    if !writes.is_empty() {
                        spawn_now(write_batch(writes));
                    }
                    let _ = signal.await;
                    if failed.get() {
                        all_succeeded = false;
                    }
                }
                saved += batch.len();
                index = last;
                if index < total {
                    wait(SAVE_BATCH_INTERVAL).await;
                }
            }
            complete_all(all_succeeded);
            let elapsed = natives::get_game_timer() - start;
            println!(
                "[^2INFO^7] Saved ^5{saved}^7 {} over ^5{elapsed}^7 ms",
                if saved > 1 { "players" } else { "player" }
            );
            return;
        }
        complete_all(all_succeeded);
    });
}

fn complete_all(succeeded: bool) {
    let next = ALL.with(|a| {
        let mut a = a.borrow_mut();
        if !succeeded {
            a.failed = true;
        }
        a.saving = false;
        if a.repeat {
            a.repeat = false;
            return None;
        }
        let callbacks = std::mem::take(&mut a.callbacks);
        let ok = !a.failed;
        a.failed = false;
        Some((callbacks, ok))
    });
    match next {
        None => save_players(None),
        Some((callbacks, ok)) => {
            for callback in callbacks {
                callback(ok);
            }
        }
    }
}

/// `Core.WithPlayerPersistence(identifier, action, failClosed)`: runs the
/// action while no save of the player runs, and gives its two results.
pub async fn with_persistence<F, Fut>(
    identifier: &str,
    action: F,
    fail_closed: bool,
) -> Result<(Value, Value), String>
where
    F: FnOnce(Option<P>) -> Fut,
    Fut: Future<Output = Result<(Value, Value), String>>,
{
    while LOCKS.with(|l| l.borrow().contains(identifier)) {
        wait(0).await;
    }
    LOCKS.with(|l| l.borrow_mut().insert(identifier.to_string()));
    while QUEUES.with(|q| q.borrow().get(identifier).is_some_and(|q| q.busy)) {
        wait(0).await;
    }
    let player = player::by_identifier(identifier);
    let mut operation = false;
    let result = match &player {
        Some(p) => {
            operation = player::call_method(p, "beginAccountOperation", &[])
                .ok()
                .and_then(|v| v.into_iter().next())
                == Some(Value::Boolean(true));
            if operation {
                action(player.clone()).await
            } else {
                Ok((Value::Boolean(false), s("session_closing")))
            }
        }
        None => action(None).await,
    };
    if let (Err(e), true) = (&result, fail_closed) {
        println!("[es_extended] Unresolved economic operation for {identifier}; persistence remains locked: {e}");
        return Err(e.clone());
    }
    if let Some(p) = &player {
        if operation {
            let _ = player::call_method(p, "endAccountOperation", &[]);
        }
        forget_fingerprint(p);
    }
    LOCKS.with(|l| l.borrow_mut().remove(identifier));
    pump_save(identifier);
    match result {
        Ok(values) => Ok(values),
        Err(e) => {
            println!("[es_extended] Persistence operation failed: {e}");
            Ok((Value::Boolean(false), s(e)))
        }
    }
}

/// The `WithPlayerPersistence` export: the action is a function of another
/// resource, called with the xPlayer or nil.
pub async fn with_persistence_export(
    identifier: Value,
    action: Value,
    fail_closed: Value,
) -> Result<(Value, Value), String> {
    let identifier = tostring(&identifier);
    let action = lua::func(&action).ok_or("attempt to call a nil value (local 'action')")?;
    with_persistence(
        &identifier,
        move |player| call_action(action, player),
        truthy(&fail_closed),
    )
    .await
}

async fn call_action(action: FuncRef, player: Option<P>) -> Result<(Value, Value), String> {
    let argument = player.as_ref().map(player::to_value).unwrap_or(Value::Nil);
    let values = action
        .call_async_all(&(argument,))
        .await
        .map_err(|e| e.to_string())?;
    let mut values = values.into_iter();
    Ok((
        values.next().unwrap_or(Value::Nil),
        values.next().unwrap_or(Value::Nil),
    ))
}

/// The save of every player each 10 minutes.
pub fn start_db_sync() {
    spawn(async {
        loop {
            wait(10 * 60 * 1000).await;
            save_players(None);
        }
    });
}

// --- events -----------------------------------------------------------------------------------

/// The handlers of the session events.
pub fn register_events() {
    events::on_net_async("esx:onPlayerJoined", || {
        let id = events::source().player();
        async move {
            let Some(id) = id else {
                return;
            };
            if let Err(e) = join_player(id as i64).await {
                println!("^1SCRIPT ERROR: {e}^7");
            }
        }
    });
    events::on_net("esx:onPlayerSpawn", || {
        if let Some(id) = events::source().player() {
            if let Some(p) = player::get_player(id as i64) {
                p.borrow_mut().spawned = true;
            }
        }
    });
    events::on_async("playerDropped", |reason: Value| {
        let id = events::source().player();
        async move {
            if let Some(id) = id {
                on_player_dropped(id as i64, reason, None).await;
            }
        }
    });
    events::on_async(
        "esx:onPlayerDropped",
        |id: Value, reason: Value, cb: Value| async move {
            let Some(id) = Num::parse(&id).map(|n| n.f() as i64) else {
                return;
            };
            let cb: Option<Box<dyn FnOnce()>> = lua::func(&cb).map(|f| {
                Box::new(move || {
                    let _ = f.invoke(&());
                }) as Box<dyn FnOnce()>
            });
            on_player_dropped(id, reason, cb).await;
        },
    );
    events::on_async("esx:playerLogout", |id: Value, cb: Value| async move {
        let Some(number) = Num::of(&id).map(|n| n.f() as i64) else {
            return;
        };
        let cb = lua::func(&cb);
        on_player_dropped(
            number,
            s("esx_player_logout"),
            Some(Box::new(move || {
                let _ = events::trigger_client_event("esx:onPlayerLogout", number as i32, &());
                if let Some(cb) = cb {
                    let _ = cb.invoke(&());
                }
            })),
        )
        .await;
    });
    events::on(
        "esx:playerLoaded",
        |_id: Value, xplayer: Value, is_new: Value| {
            let job = get(&xplayer, "job")
                .and_then(|j| get(j, "name"))
                .map(tostring)
                .unwrap_or_default();
            increment_job(&job);
            if truthy(&is_new) {
                if let Some(source) = get(&xplayer, "source").and_then(Num::of) {
                    let _ = Player::new(source.f() as i32)
                        .state()
                        .set_replicated("isNew", &true, false);
                }
            }
        },
    );
    events::on("esx:setJob", |_id: Value, job: Value, last: Value| {
        decrement_job(&get(&last, "name").map(tostring).unwrap_or_default());
        increment_job(&get(&job, "name").map(tostring).unwrap_or_default());
    });
    events::on(
        "chatMessage",
        |id: Value, _author: Value, message: Value| {
            let Some(source) = Num::of(&id).map(|n| n.f() as i64) else {
                return;
            };
            let Some(text) = str_of(&message) else {
                return;
            };
            if let Some(p) = player::get_player(source) {
                if text.starts_with('/') && source > 0 {
                    events::cancel_event();
                    let command: String = text
                        .chars()
                        .skip_while(|c| !c.is_alphanumeric())
                        .take_while(|c| c.is_alphanumeric())
                        .collect();
                    let message =
                        crate::bridge::translate("commanderror_invalidcommand", &[s(command)]);
                    let _ = player::call_method(&p, "showNotification", &[s(message)]);
                }
            }
        },
    );
    if !config_bool("Multichar") {
        events::on_async(
            "playerConnecting",
            |_name: Value, _kick: Value, deferrals: Value| {
                let id = events::source().player();
                async move {
                    let Some(id) = id else {
                        return;
                    };
                    let call = |name: &str, args: &[Value]| {
                        if let Some(f) = get(&deferrals, name).and_then(lua::func) {
                            let _ = f.invoke(args);
                        }
                    };
                    call("defer", &[]);
                    wait(0).await;
                    let id = id as i64;
                    let identifier = get_identifier(id).ok();
                    let onesync = natives::get_convar("onesync", "off").unwrap_or_default();
                    if !crate::bridge::get_bridge().is_enhanced
                        && (onesync == "off" || onesync == "legacy")
                    {
                        return call("done", &[s(format!("[ESX] ESX Requires Onesync Infinity to work. This server currently has Onesync set to: {onesync}"))]);
                    }
                    if !crate::database_connected() {
                        return call("done", &[s("[ESX] OxMySQL Was Unable To Connect to your database. Please make sure it is turned on and correctly configured in your server.cfg")]);
                    }
                    if identifier.is_none()
                        && natives::get_resource_state("esx_identity").as_deref() != Some("started")
                    {
                        return call("done", &[s("[ESX] There was an error loading your character!\nError code: identifier-missing\n\nThe cause of this error is not known, your identifier could not be found. Please come back later or report this problem to the server administration team.")]);
                    }
                    let Some(existing) = identifier.as_deref().and_then(player::by_identifier)
                    else {
                        return call("done", &[]);
                    };
                    let source = existing.borrow().source;
                    if natives::get_player_ping(source.to_string()) > 0 {
                        return call("done", &[s(format!("[ESX] There was an error loading your character!\nError code: identifier-active\n\nThis error is caused by a player on this server who has the same identifier as you have. Make sure you are not playing on the same account.\n\nYour identifier: {}", identifier.unwrap_or_default()))]);
                    }
                    call("update", &[s("[ESX] Cleaning stale player entry...")]);
                    on_player_dropped(source, s("esx_stale_player_obj"), None).await;
                    call("done", &[]);
                }
            },
        );
    }
}
