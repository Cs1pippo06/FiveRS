// SPDX-License-Identifier: GPL-3.0-only
//! Vehicles on the server: the types of vehicle models, which the clients
//! report (server/modules/vehicle/types.lua), the extended vehicles of
//! owned_vehicles (server/classes/vehicle*.lua) and the storage of job
//! vehicles (server/modules/player/job_vehicle_storage.lua).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};

use fivers::natives::server as natives;
use fivers::prelude::*;
use fivers::{Callback, Value};

use crate::bridge::get_bridge;
use crate::lua::{self, get, obj, s, str_of, tostring, Num};
use crate::player::{self, XPlayer, P};
use crate::util::{distance, entity_xyz, script_error, xyz};
use crate::{db, onesync};

// --- the types of vehicle models -------------------------------------------------------

const KVP_KEY: &str = "esx_vehicleTypes";
const KVP_VERSION: i64 = 2;
const CONFIRMATIONS_REQUIRED: usize = 2;
const PRELOAD_PAGE_SIZE: i64 = 256;
const PRELOAD_MAX_MODELS: i64 = 10000;
const PRELOAD_MAX_MODEL_LENGTH: usize = 64;
const PRELOAD_TIMEOUT: u32 = 10000;

const VALID_TYPES: [&str; 8] = [
    "automobile",
    "bike",
    "boat",
    "heli",
    "plane",
    "submarine",
    "trailer",
    "train",
];

fn valid(kind: &str) -> bool {
    VALID_TYPES.contains(&kind)
}

struct Preload {
    id: i64,
    player_id: i64,
    player: Weak<RefCell<XPlayer>>,
    reporter: String,
    offset: i64,
    count: i64,
    total: Option<i64>,
    models: HashSet<i64>,
    request: u64,
}

#[derive(Default)]
struct Types {
    /// `Core.vehicleTypesByModel`.
    by_model: HashMap<i64, String>,
    stored: HashMap<String, String>,
    reports: HashMap<i64, HashMap<String, String>>,
    /// The reporters asked about each model; a new map for each round.
    asked: HashMap<i64, Rc<RefCell<HashSet<String>>>>,
    persist_queued: bool,
    preload_reporters: HashSet<String>,
    preload_attempts: Vec<Weak<RefCell<XPlayer>>>,
    preload: Option<Rc<RefCell<Preload>>>,
    preload_sequence: i64,
    preload_generation: u64,
    request_sequence: u64,
}

thread_local! {
    static TYPES: RefCell<Types> = RefCell::new(Types::default());
}

/// `joaat(model)` for a name, the number itself for a number.
pub fn model_hash(model: &Value) -> Option<i64> {
    match model {
        Value::String(_) => str_of(model).map(|m| fivers::joaat(m) as i32 as i64),
        _ => Num::of(model).map(|n| n.f() as i64),
    }
}

fn persist() {
    let queued = TYPES.with(|t| std::mem::replace(&mut t.borrow_mut().persist_queued, true));
    if queued {
        return;
    }
    spawn(async {
        wait(1000).await;
        let stored = TYPES.with(|t| {
            let mut t = t.borrow_mut();
            t.persist_queued = false;
            t.stored.clone()
        });
        if stored.is_empty() {
            natives::delete_resource_kvp(KVP_KEY);
            return;
        }
        let types = Value::Map(stored.into_iter().map(|(k, v)| (s(k), s(v))).collect());
        let text = crate::json::encode(&obj(vec![
            ("version", Value::from(KVP_VERSION)),
            ("types", types),
        ]));
        natives::set_resource_kvp(KVP_KEY, text);
    });
}

fn reporter_key(player_id: i64) -> String {
    natives::get_player_identifier_by_type(player_id.to_string(), "license")
        .unwrap_or_else(|| format!("source:{player_id}"))
}

fn votes(reports: &HashMap<String, String>, kind: &str) -> usize {
    reports.values().filter(|v| v.as_str() == kind).count()
}

fn asked_set(model: i64) -> Rc<RefCell<HashSet<String>>> {
    TYPES.with(|t| {
        t.borrow_mut()
            .asked
            .entry(model)
            .or_insert_with(|| Rc::new(RefCell::new(HashSet::new())))
            .clone()
    })
}

/// Asks a player's game for the type of a model, and gives the answer to
/// `cb`, false when the player changed or the type is not valid.
fn ask_player(model: i64, player_id: i64, cb: Option<Box<dyn FnOnce(Option<String>)>>) {
    let player = player::get_player(player_id);
    let reporter = reporter_key(player_id);
    let asked = asked_set(model);
    asked.borrow_mut().insert(reporter.clone());
    let weak = player.as_ref().map(Rc::downgrade);
    let cb = RefCell::new(cb);
    let reply = Callback::new(move |kind: Value| {
        let cb = cb.borrow_mut().take();
        let same = match (&weak, player::get_player(player_id)) {
            (Some(w), Some(now)) => w.upgrade().is_some_and(|p| Rc::ptr_eq(&p, &now)),
            (None, None) => true,
            _ => false,
        };
        if !same || reporter_key(player_id) != reporter {
            if let Some(cb) = cb {
                cb(None);
            }
            return;
        }
        let current = TYPES.with(|t| t.borrow().asked.get(&model).cloned());
        if current.is_some_and(|c| Rc::ptr_eq(&c, &asked)) {
            cache_type(model, str_of(&kind), Some(player_id), false);
        }
        if let Some(cb) = cb {
            cb(str_of(&kind).filter(|k| valid(k)).map(str::to_string));
        }
    });
    let _ = get_bridge().trigger_callback.call::<_, Value>(&(
        "esx:GetVehicleType",
        player_id,
        &reply,
        model,
    ));
}

fn request_confirmation(model: i64) {
    let asked = TYPES.with(|t| t.borrow().asked.get(&model).cloned());
    for p in player::all() {
        let id = p.borrow().source;
        let key = reporter_key(id);
        if !asked.as_ref().is_some_and(|a| a.borrow().contains(&key)) {
            ask_player(model, id, None);
            return;
        }
    }
}

/// `Core.CacheVehicleType(model, vehicleType, playerId, skipConfirmation)`.
pub fn cache_type(model: i64, kind: Option<&str>, player_id: Option<i64>, skip_confirmation: bool) {
    let Some(kind) = kind.filter(|k| valid(k)) else {
        let reported = TYPES.with(|t| t.borrow().reports.contains_key(&model));
        if player_id.is_some() && !skip_confirmation && reported {
            request_confirmation(model);
        }
        return;
    };
    let key = model.to_string();
    let confirmed = TYPES.with(|t| {
        let mut t = t.borrow_mut();
        if t.stored.contains_key(&key) {
            return None;
        }
        let reports = t.reports.entry(model).or_default();
        if let Some(id) = player_id {
            reports.insert(reporter_key(id), kind.to_string());
        }
        let count = votes(reports, kind);
        if count >= CONFIRMATIONS_REQUIRED {
            t.stored.insert(key.clone(), kind.to_string());
            t.reports.remove(&model);
            t.asked.remove(&model);
            t.by_model.insert(model, kind.to_string());
            return Some(true);
        }
        let current = t.by_model.get(&model).cloned();
        let better = match &current {
            None => true,
            Some(c) => count > votes(t.reports.get(&model).unwrap(), c),
        };
        if better {
            t.by_model.insert(model, kind.to_string());
        }
        Some(false)
    });
    match confirmed {
        Some(true) => persist(),
        Some(false) if player_id.is_some() && !skip_confirmation => {
            request_confirmation(model);
        }
        _ => {}
    }
}

fn restore() {
    let Some(stored) = natives::get_resource_kvp_string(KVP_KEY) else {
        return;
    };
    let decoded = crate::json::decode(&stored);
    let types = decoded.as_ref().and_then(|d| {
        let version = get(d, "version").and_then(Num::of).map(|n| n.f() as i64);
        (version == Some(KVP_VERSION))
            .then(|| get(d, "types").cloned())
            .flatten()
            .filter(|t| matches!(t, Value::Map(_) | Value::Array(_)))
    });
    let Some(types) = types else {
        natives::delete_resource_kvp(KVP_KEY);
        return;
    };
    TYPES.with(|t| {
        let mut t = t.borrow_mut();
        for (model, kind) in lua::pairs(&types) {
            let model = Num::parse(&model).map(|n| n.f() as i64);
            if let (Some(model), Some(kind)) = (model, str_of(kind).filter(|k| valid(k))) {
                t.by_model.insert(model, kind.to_string());
                t.stored.insert(model.to_string(), kind.to_string());
            }
        }
    });
}

fn is_current_preload(session: &Rc<RefCell<Preload>>) -> bool {
    let current = TYPES.with(|t| t.borrow().preload.clone());
    if !current.is_some_and(|c| Rc::ptr_eq(&c, session)) {
        return false;
    }
    let s = session.borrow();
    let same = match (s.player.upgrade(), player::get_player(s.player_id)) {
        (Some(a), Some(b)) => Rc::ptr_eq(&a, &b),
        _ => false,
    };
    same && reporter_key(s.player_id) == s.reporter
}

fn finish_preload(session: &Rc<RefCell<Preload>>, success: bool) {
    let generation = TYPES.with(|t| {
        let mut t = t.borrow_mut();
        if !t.preload.as_ref().is_some_and(|c| Rc::ptr_eq(c, session)) {
            return None;
        }
        t.preload = None;
        let s = session.borrow();
        if success && s.count > 0 {
            t.preload_reporters.insert(s.reporter.clone());
        }
        Some(t.preload_generation)
    });
    if let Some(generation) = generation {
        spawn(async move {
            wait(0).await;
            if TYPES.with(|t| t.borrow().preload_generation) == generation {
                start_next_preload();
            }
        });
    }
}

/// Checks a page of `esx:GetVehicleTypes`: the types, their count, the
/// total and the next offset, or None for a page that is not as expected.
#[allow(clippy::type_complexity)]
fn normalize_page(
    session: &Preload,
    page: &Value,
) -> Option<(Vec<(i64, String)>, i64, i64, Option<i64>)> {
    let types = get(page, "types").filter(|t| matches!(t, Value::Map(_) | Value::Array(_)))?;
    let total = get(page, "total").and_then(Num::of)?;
    if total.f().fract() != 0.0 {
        return None;
    }
    let total = total.f() as i64;
    if total < session.offset
        || total > PRELOAD_MAX_MODELS
        || session.total.is_some_and(|t| t != total)
    {
        return None;
    }
    let last = (session.offset + PRELOAD_PAGE_SIZE).min(total);
    let next = (last < total).then_some(last);
    let page_next = get(page, "nextOffset")
        .and_then(Num::of)
        .map(|n| n.f() as i64);
    if page_next != next {
        return None;
    }
    let mut out: Vec<(i64, String)> = Vec::new();
    let mut count = 0;
    for (name, kind) in lua::pairs(types) {
        count += 1;
        let name = str_of(&name)?;
        let kind = str_of(kind)?;
        if count > last - session.offset
            || name.is_empty()
            || name.len() > PRELOAD_MAX_MODEL_LENGTH
            || !valid(kind)
        {
            return None;
        }
        let model = fivers::joaat(&name.to_lowercase()) as i32 as i64;
        if out.iter().any(|(m, _)| *m == model) || session.models.contains(&model) {
            return None;
        }
        out.push((model, kind.to_string()));
    }
    Some((out, count, total, next))
}

fn request_preload_page(session: Rc<RefCell<Preload>>) {
    if !is_current_preload(&session) {
        return finish_preload(&session, false);
    }
    let request = TYPES.with(|t| {
        let mut t = t.borrow_mut();
        t.request_sequence += 1;
        t.request_sequence
    });
    session.borrow_mut().request = request;
    {
        let session = session.clone();
        spawn(async move {
            wait(PRELOAD_TIMEOUT).await;
            let current = TYPES.with(|t| t.borrow().preload.clone());
            if current.is_some_and(|c| Rc::ptr_eq(&c, &session))
                && session.borrow().request == request
            {
                finish_preload(&session, false);
            }
        });
    }
    let (player_id, offset, id) = {
        let s = session.borrow();
        (s.player_id, s.offset, s.id)
    };
    let for_reply = session.clone();
    let reply = Callback::new(move |page: Value| {
        let session = for_reply.clone();
        let current = TYPES.with(|t| t.borrow().preload.clone());
        if !current.is_some_and(|c| Rc::ptr_eq(&c, &session)) || session.borrow().request != request
        {
            return;
        }
        if !is_current_preload(&session) {
            return finish_preload(&session, false);
        }
        let Some((types, count, total, next)) = normalize_page(&session.borrow(), &page) else {
            return finish_preload(&session, false);
        };
        let (reporter, player_id) = {
            let mut s = session.borrow_mut();
            s.request = 0;
            s.total = Some(total);
            s.count += count;
            (s.reporter.clone(), s.player_id)
        };
        for (model, kind) in types {
            session.borrow_mut().models.insert(model);
            let stored = TYPES.with(|t| t.borrow().stored.contains_key(&model.to_string()));
            if !stored {
                asked_set(model).borrow_mut().insert(reporter.clone());
                cache_type(model, Some(&kind), Some(player_id), true);
            }
        }
        let Some(next) = next else {
            return finish_preload(&session, true);
        };
        session.borrow_mut().offset = next;
        let session = session.clone();
        spawn(async move {
            wait(50).await;
            request_preload_page(session);
        });
    });
    let sent = get_bridge().trigger_callback.call::<_, Value>(&(
        "esx:GetVehicleTypes",
        player_id,
        &reply,
        offset,
        id,
    ));
    if sent.is_err() {
        finish_preload(&session, false);
    }
}

fn start_next_preload() {
    let busy = TYPES.with(|t| {
        let t = t.borrow();
        t.preload.is_some() || t.preload_reporters.len() >= CONFIRMATIONS_REQUIRED
    });
    if busy {
        return;
    }
    for p in player::all() {
        let id = p.borrow().source;
        let Some(reporter) = natives::get_player_identifier_by_type(id.to_string(), "license")
        else {
            continue;
        };
        let session = TYPES.with(|t| {
            let mut t = t.borrow_mut();
            t.preload_attempts.retain(|w| w.strong_count() > 0);
            let attempted = t
                .preload_attempts
                .iter()
                .any(|w| w.upgrade().is_some_and(|x| Rc::ptr_eq(&x, &p)));
            if t.preload_reporters.contains(&reporter) || attempted {
                return None;
            }
            t.preload_attempts.push(Rc::downgrade(&p));
            t.preload_sequence += 1;
            let session = Rc::new(RefCell::new(Preload {
                id: t.preload_sequence,
                player_id: id,
                player: Rc::downgrade(&p),
                reporter: reporter.clone(),
                offset: 0,
                count: 0,
                total: None,
                models: HashSet::new(),
                request: 0,
            }));
            t.preload = Some(session.clone());
            Some(session)
        });
        if let Some(session) = session {
            request_preload_page(session);
            return;
        }
    }
}

/// `ESX.GetVehicleType(model, player)`: the type of a model, asked to the
/// player's game when it is not known.
pub async fn get_vehicle_type(model: &Value, player_id: Option<i64>) -> Option<String> {
    let model = model_hash(model)?;
    let known = TYPES.with(|t| t.borrow().by_model.get(&model).cloned());
    if let Some(kind) = known {
        if let Some(id) = player_id {
            let reported = TYPES.with(|t| t.borrow().reports.contains_key(&model));
            if reported {
                let asked = TYPES.with(|t| t.borrow().asked.get(&model).cloned());
                if !asked.is_some_and(|a| a.borrow().contains(&reporter_key(id))) {
                    ask_player(model, id, None);
                }
            }
        }
        return Some(kind);
    }
    let id = player_id?;
    let (signal, slot) = db::pending();
    ask_player(
        model,
        id,
        Some(Box::new(move |kind| {
            db::resolve(&slot, Ok(kind.map(s).unwrap_or(Value::Nil)));
        })),
    );
    signal
        .await
        .ok()
        .and_then(|v| str_of(&v).map(str::to_string))
}

fn register_types() {
    restore();
    events::on("esx:playerLoaded", start_next_preload);
    events::on("esx:playerDropped", |id: Value| {
        let Some(id) = Num::of(&id).map(|n| n.f() as i64) else {
            return;
        };
        let session = TYPES.with(|t| t.borrow().preload.clone());
        if let Some(session) = session {
            if session.borrow().player_id == id {
                finish_preload(&session, false);
            }
        }
    });
    let _ = commands::register_command("clearvehicletypes", false, |source: i32| {
        if source != 0 {
            println!("^1[ERROR]^7 This command can only be run from the server console.");
            return;
        }
        TYPES.with(|t| {
            let mut t = t.borrow_mut();
            let generation = t.preload_generation + 1;
            *t = Types::default();
            t.preload_generation = generation;
        });
        natives::delete_resource_kvp(KVP_KEY);
        println!("^2[SUCCESS]^7 Cleared the vehicle type cache.");
    });
}

// --- extended vehicles ----------------------------------------------------------------------

struct VehicleData {
    plate: String,
    entity: i32,
    net_id: i32,
    model_hash: Value,
    owner: String,
}

thread_local! {
    /// `Core.vehicles`, by plate.
    static VEHICLES: RefCell<HashMap<String, VehicleData>> = RefCell::new(HashMap::new());
    static STORING: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

fn entity_state(entity: i32, key: &str) -> Value {
    StateBag::entity(entity)
        .ok()
        .and_then(|bag| bag.get::<Value>(key).ok().flatten())
        .unwrap_or(Value::Nil)
}

fn set_entity_state(entity: i32, key: &str, value: &Value, replicated: bool) {
    if let Ok(bag) = StateBag::entity(entity) {
        let _ = bag.set_replicated(key, value, replicated);
    }
}

/// `xVehicle:isValid()`.
fn is_valid(plate: &Rc<RefCell<String>>) -> bool {
    let key = plate.borrow().clone();
    let state = VEHICLES.with(|v| {
        v.borrow()
            .get(&key)
            .map(|d| (d.net_id, d.owner.clone(), d.plate.clone()))
    });
    let Some((net_id, owner, data_plate)) = state else {
        return false;
    };
    let entity = natives::network_get_entity_from_network_id(net_id);
    if entity <= 0
        || entity_state(entity, "owner") != s(owner.as_str())
        || entity_state(entity, "plate") != s(data_plate.as_str())
    {
        spawn_now(delete(plate.clone(), None, false));
        return false;
    }
    VEHICLES.with(|v| {
        if let Some(d) = v.borrow_mut().get_mut(&key) {
            d.entity = entity;
        }
    });
    true
}

/// `xVehicle:delete(garageName, isImpound)`.
async fn delete(plate: Rc<RefCell<String>>, garage: Option<String>, impound: bool) {
    let key = plate.borrow().clone();
    let data = VEHICLES.with(|v| {
        v.borrow()
            .get(&key)
            .map(|d| (d.net_id, d.plate.clone(), d.owner.clone()))
    });
    let Some((net_id, data_plate, owner)) = data else {
        return;
    };
    let entity = natives::network_get_entity_from_network_id(net_id);
    if entity != 0
        && natives::does_entity_exist(entity)
        && natives::get_entity_type(entity) == 2
        && entity_state(entity, "owner") == s(owner.as_str())
    {
        natives::delete_entity(entity);
    }
    let (query, params) = match garage {
        Some(garage) if impound => (
            "UPDATE `owned_vehicles` SET `stored` = true, `parking` = NULL, `pound` = ? WHERE `plate` = ? AND `owner` = ?",
            vec![s(garage), s(data_plate), s(owner)],
        ),
        Some(garage) => (
            "UPDATE `owned_vehicles` SET `stored` = true, `pound` = NULL, `parking` = ? WHERE `plate` = ? AND `owner` = ?",
            vec![s(garage), s(data_plate), s(owner)],
        ),
        None => (
            "UPDATE `owned_vehicles` SET `stored` = true WHERE `plate` = ? AND `owner` = ?",
            vec![s(data_plate), s(owner)],
        ),
    };
    if let Err(e) = db::call("update", query, Value::Array(params)).await {
        script_error(&e);
    }
    let _ = events::trigger_event("esx:deletedExtendedVehicle", &(vehicle_value(&plate),));
    VEHICLES.with(|v| v.borrow_mut().remove(&key));
}

fn affected(result: &Result<Value, String>) -> f64 {
    result
        .as_ref()
        .ok()
        .and_then(Num::of)
        .map(Num::f)
        .unwrap_or(0.0)
}

/// The xVehicle table: its plate and its methods, called with `:`.
fn vehicle_value(plate: &Rc<RefCell<String>>) -> Value {
    fn getter(plate: &Rc<RefCell<String>>, f: fn(&VehicleData) -> Value) -> Value {
        let plate = plate.clone();
        let cb = Callback::new(move |_this: Value| -> Value {
            if !is_valid(&plate) {
                return Value::Nil;
            }
            let key = plate.borrow().clone();
            VEHICLES.with(|v| v.borrow().get(&key).map(f).unwrap_or(Value::Nil))
        });
        lua::func_value(cb.ref_string())
    }
    let p = plate.clone();
    let is_valid_cb = Callback::new(move |_this: Value| is_valid(&p));
    let p = plate.clone();
    let delete_cb = Callback::new_async(move |_this: Value, garage: Value, impound: Value| {
        let garage = str_of(&garage).map(str::to_string);
        let impound = impound == Value::Boolean(true);
        delete(p.clone(), garage, impound)
    });
    let p = plate.clone();
    let set_plate_cb =
        Callback::new_async(move |_this: Value, new_plate: Value| set_plate(p.clone(), new_plate));
    let p = plate.clone();
    let set_props_cb =
        Callback::new_async(move |_this: Value, props: Value| set_props(p.clone(), props));
    let p = plate.clone();
    let set_owner_cb =
        Callback::new_async(move |_this: Value, owner: Value| set_owner(p.clone(), owner));
    obj(vec![
        ("plate", s(plate.borrow().as_str())),
        ("isValid", lua::func_value(is_valid_cb.ref_string())),
        ("delete", lua::func_value(delete_cb.ref_string())),
        ("getNetId", getter(plate, |d| Value::from(d.net_id))),
        ("getEntity", getter(plate, |d| Value::from(d.entity))),
        ("getPlate", getter(plate, |d| s(d.plate.as_str()))),
        ("getModelHash", getter(plate, |d| d.model_hash.clone())),
        ("getOwner", getter(plate, |d| s(d.owner.as_str()))),
        ("setPlate", lua::func_value(set_plate_cb.ref_string())),
        ("setProps", lua::func_value(set_props_cb.ref_string())),
        ("setOwner", lua::func_value(set_owner_cb.ref_string())),
    ])
}

async fn set_plate(plate: Rc<RefCell<String>>, new_plate: Value) -> Result<bool, String> {
    if !is_valid(&plate) {
        return Ok(false);
    }
    let Some(new_plate) = str_of(&new_plate).map(str::to_string) else {
        return Err("Expected 'plate' to be a string".into());
    };
    let key = plate.borrow().clone();
    let Some((old, owner, entity)) = VEHICLES.with(|v| {
        v.borrow()
            .get(&key)
            .map(|d| (d.plate.clone(), d.owner.clone(), d.entity))
    }) else {
        return Ok(false);
    };
    let result = db::call(
        "update",
        "UPDATE `owned_vehicles` SET `plate` = ? WHERE `plate` = ? AND `owner` = ?",
        Value::Array(vec![s(new_plate.as_str()), s(old.as_str()), s(owner)]),
    )
    .await;
    if affected(&result) <= 0.0 {
        delete(plate, None, false).await;
        return Ok(false);
    }
    set_entity_state(entity, "plate", &s(new_plate.as_str()), false);
    natives::set_vehicle_number_plate_text(entity, new_plate.as_str());
    VEHICLES.with(|v| {
        let mut v = v.borrow_mut();
        if let Some(mut d) = v.remove(&old) {
            d.plate = new_plate.clone();
            v.insert(new_plate.clone(), d);
        }
    });
    *plate.borrow_mut() = new_plate.clone();
    let _ = events::trigger_event("esx:changedExtendedVehiclePlate", &(new_plate, old));
    wait(0).await;
    Ok(true)
}

async fn set_props(plate: Rc<RefCell<String>>, props: Value) -> Result<bool, String> {
    if !is_valid(&plate) {
        return Ok(false);
    }
    if !matches!(props, Value::Map(_) | Value::Array(_)) {
        return Err("Expected 'props' to be a table".into());
    }
    let key = plate.borrow().clone();
    let Some((data_plate, owner, entity)) = VEHICLES.with(|v| {
        v.borrow()
            .get(&key)
            .map(|d| (d.plate.clone(), d.owner.clone(), d.entity))
    }) else {
        return Ok(false);
    };
    let result = db::call(
        "update",
        "UPDATE `owned_vehicles` SET `vehicle` = ? WHERE `plate` = ? AND `owner` = ?",
        Value::Array(vec![
            s(crate::json::encode(&props)),
            s(data_plate),
            s(owner),
        ]),
    )
    .await;
    if affected(&result) <= 0.0 {
        delete(plate, None, false).await;
        return Ok(false);
    }
    set_entity_state(entity, "VehicleProperties", &props, true);
    Ok(true)
}

async fn set_owner(plate: Rc<RefCell<String>>, new_owner: Value) -> Result<bool, String> {
    if !is_valid(&plate) {
        return Ok(false);
    }
    let Some(new_owner) = str_of(&new_owner).map(str::to_string) else {
        return Err("Expected 'owner' to be a string".into());
    };
    let key = plate.borrow().clone();
    let Some((data_plate, owner, entity)) = VEHICLES.with(|v| {
        v.borrow()
            .get(&key)
            .map(|d| (d.plate.clone(), d.owner.clone(), d.entity))
    }) else {
        return Ok(false);
    };
    if owner == new_owner {
        return Ok(true);
    }
    let result = db::call(
        "update",
        "UPDATE `owned_vehicles` SET `owner` = ? WHERE owner = ? AND `plate` = ?",
        Value::Array(vec![s(new_owner.as_str()), s(owner), s(data_plate)]),
    )
    .await;
    if affected(&result) <= 0.0 {
        delete(plate, None, false).await;
        return Ok(false);
    }
    set_entity_state(entity, "owner", &s(new_owner.as_str()), false);
    VEHICLES.with(|v| {
        if let Some(d) = v.borrow_mut().get_mut(&key) {
            d.owner = new_owner;
        }
    });
    Ok(true)
}

/// `ESX.GetExtendedVehicleFromPlate(plate)`.
pub fn from_plate(plate: &Value) -> Result<Value, String> {
    let Some(plate) = str_of(plate) else {
        return Err("Expected 'plate' to be a string".into());
    };
    if !VEHICLES.with(|v| v.borrow().contains_key(plate)) {
        return Ok(Value::Nil);
    }
    let cell = Rc::new(RefCell::new(plate.to_string()));
    Ok(if is_valid(&cell) {
        vehicle_value(&cell)
    } else {
        Value::Nil
    })
}

/// `ESX.CreateExtendedVehicle(owner, plate, coords)`.
pub async fn create(owner: Value, plate: Value, coords: Value) -> Result<Value, String> {
    let Some(owner) = str_of(&owner).map(str::to_string) else {
        return Err("Expected 'owner' to be a string".into());
    };
    let Some(plate_text) = str_of(&plate).map(str::to_string) else {
        return Err("Expected 'plate' to be a string".into());
    };
    let c = match lua::vector(&coords) {
        Some(c) if lua::type_name(&coords) == "vector4" => c,
        _ => return Err("Expected 'coords' to be a vector4".into()),
    };
    let existing = from_plate(&plate)?;
    if !existing.is_nil() {
        return Ok(existing);
    }
    let props = db::call(
        "scalar",
        "SELECT `vehicle` FROM `owned_vehicles` WHERE `stored` = true AND `owner` = ? AND `plate` = ? LIMIT 1",
        Value::Array(vec![s(owner.as_str()), s(plate_text.as_str())]),
    )
    .await?;
    let Some(text) = str_of(&props) else {
        return Ok(Value::Nil);
    };
    let mut props = crate::json::decode(text).ok_or("Expected value but found invalid token")?;
    let model = get(&props, "model").cloned().unwrap_or(Value::Nil);
    if lua::type_name(&model) != "number" {
        let hash = model_hash(&model).ok_or("bad argument #1 to 'joaat' (string expected)")?;
        lua::set(&mut props, "model", Value::from(hash));
    }
    let model = get(&props, "model").cloned().unwrap_or(Value::Nil);
    let position = [c[0] as f64, c[1] as f64, c[2] as f64];
    let net_id =
        match onesync::spawn_vehicle(&model, position, c[3] as f64, props.clone(), None).await? {
            Some(id) => id,
            None => return Ok(Value::Nil),
        };
    let entity = natives::network_get_entity_from_network_id(net_id);
    if entity <= 0 {
        return Ok(Value::Nil);
    }
    set_entity_state(entity, "owner", &s(owner.as_str()), false);
    set_entity_state(entity, "plate", &s(plate_text.as_str()), false);
    VEHICLES.with(|v| {
        v.borrow_mut().insert(
            plate_text.clone(),
            VehicleData {
                plate: plate_text.clone(),
                entity,
                net_id,
                model_hash: model,
                owner: owner.clone(),
            },
        )
    });
    db::call(
        "update",
        "UPDATE `owned_vehicles` SET `stored` = false WHERE `owner` = ? AND `plate` = ?",
        Value::Array(vec![s(owner), s(plate_text.as_str())]),
    )
    .await?;
    let cell = Rc::new(RefCell::new(plate_text));
    let value = vehicle_value(&cell);
    let _ = events::trigger_event("esx:createdExtendedVehicle", &(value.clone(),));
    Ok(value)
}

// --- storing job vehicles ------------------------------------------------------------------

fn normalize_plate(plate: &Value) -> Option<String> {
    get_bridge()
        .normalize_plate
        .call::<_, Value>(&(plate,))
        .ok()
        .and_then(|v| str_of(&v).map(str::to_string))
}

/// The export `StoreJobVehicle(playerId, plates, locations)`.
async fn store_job_vehicle(player_id: Value, plates: Value, locations: Value) -> Value {
    let id = crate::util::player_id_of(&player_id);
    let Some(player) = id.and_then(player::get_player) else {
        return Value::Boolean(false);
    };
    let id = id.unwrap();
    let count = lua::len(&plates);
    if !matches!(plates, Value::Array(_) | Value::Map(_)) || !(1..=32).contains(&count) {
        return Value::Boolean(false);
    }
    let job = player.borrow().job.clone();
    if get(&job, "onDuty") == Some(&Value::Boolean(false)) {
        return Value::Boolean(false);
    }
    let ped = natives::get_player_ped(id.to_string());
    if ped == 0 {
        return Value::Boolean(false);
    }
    let coords = entity_xyz(ped);
    let near = lua::pairs(&locations).into_iter().any(|(_, location)| {
        ["Vehicles", "Helicopters"].iter().any(|category| {
            get(location, category).is_some_and(|garages| {
                lua::ipairs(garages).into_iter().any(|garage| {
                    get(garage, "Spawner")
                        .and_then(xyz)
                        .is_some_and(|spawner| distance(coords, spawner) <= 35.0)
                })
            })
        })
    });
    if !near {
        return Value::Boolean(false);
    }
    let allowed: HashSet<String> = lua::ipairs(&plates)
        .into_iter()
        .filter_map(normalize_plate)
        .collect();
    let identifier = player.borrow().identifier.clone();
    let job_name = get(&job, "name").map(tostring).unwrap_or_default();
    let bucket = natives::get_player_routing_bucket(id.to_string());
    let vehicles: Vec<i32> = natives::get_all_vehicles();
    for entity in vehicles {
        let Some(plate) = natives::get_vehicle_number_plate_text(entity)
            .map(s)
            .as_ref()
            .and_then(normalize_plate)
        else {
            continue;
        };
        if !allowed.contains(&plate)
            || STORING.with(|st| st.borrow().contains(&plate))
            || !natives::does_entity_exist(entity)
            || natives::get_entity_routing_bucket(entity) != bucket
            || distance(entity_xyz(entity), coords) > 30.0
        {
            continue;
        }
        STORING.with(|st| st.borrow_mut().insert(plate.clone()));
        let result = store_one(&player, id, entity, &plate, &identifier, &job_name).await;
        STORING.with(|st| st.borrow_mut().remove(&plate));
        match result {
            Err(e) => println!("[es_extended] Job vehicle storage failed: {e}"),
            Ok(true) => return s(plate),
            Ok(false) => {}
        }
    }
    Value::Boolean(false)
}

async fn store_one(
    player: &P,
    id: i64,
    entity: i32,
    plate: &str,
    identifier: &str,
    job: &str,
) -> Result<bool, String> {
    let row = db::call(
        "single",
        "SELECT vehicle FROM owned_vehicles\n                    WHERE owner = ? AND plate = ? AND job = ? AND stored = 0",
        Value::Array(vec![s(identifier), s(plate), s(job)]),
    )
    .await?;
    if row.is_nil() || !natives::does_entity_exist(entity) {
        return Ok(false);
    }
    let props = get(&row, "vehicle")
        .and_then(str_of)
        .and_then(crate::json::decode);
    let ped = natives::get_player_ped(id.to_string());
    let same = player::get_player(id).is_some_and(|p| Rc::ptr_eq(&p, player));
    let model_ok = props
        .as_ref()
        .and_then(|p| get(p, "model"))
        .and_then(Num::of)
        .is_some_and(|m| m.f() as i64 == natives::get_entity_model(entity) as i64);
    if !same
        || ped == 0
        || distance(entity_xyz(entity), entity_xyz(ped)) > 30.0
        || natives::get_entity_routing_bucket(entity)
            != natives::get_player_routing_bucket(id.to_string())
        || !model_ok
    {
        return Ok(false);
    }
    for seat in -1..=15 {
        if natives::get_ped_in_vehicle_seat(entity, seat) != 0 {
            return Ok(false);
        }
    }
    natives::delete_entity(entity);
    let deadline = fivers::now() + 2000;
    while natives::does_entity_exist(entity) && fivers::now() < deadline {
        wait(0).await;
    }
    if natives::does_entity_exist(entity) {
        return Ok(false);
    }
    let changed = db::call(
        "update",
        "UPDATE owned_vehicles SET stored = 1\n                    WHERE owner = ? AND plate = ? AND job = ? AND stored = 0",
        Value::Array(vec![s(identifier), s(plate), s(job)]),
    )
    .await?;
    Ok(Num::of(&changed).is_some_and(|n| n.f() == 1.0))
}

thread_local! {
    static REGISTERED: Cell<bool> = const { Cell::new(false) };
}

pub fn register() {
    if REGISTERED.with(|r| r.replace(true)) {
        return;
    }
    register_types();
    exports::export_async(
        "StoreJobVehicle",
        |player: Value, plates: Value, locations: Value| {
            store_job_vehicle(player, plates, locations)
        },
    );
}
