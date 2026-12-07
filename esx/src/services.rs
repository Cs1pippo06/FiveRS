// SPDX-License-Identifier: GPL-3.0-only
//! The smaller server modules of es_extended: the base callbacks
//! (server/modules/callbacks/base.lua), creating jobs at runtime
//! (server/modules/createJob.lua), npwd (server/modules/npwd.lua) and the
//! guard against resources that break ESX
//! (server/modules/system/resource_guard.lua).

use std::cell::RefCell;

use fivers::natives::server as natives;
use fivers::prelude::*;
use fivers::refs::CallbackHold;
use fivers::{Callback, FuncRef, Value};

use crate::bridge::get_bridge;
use crate::lua::{self, get, obj, s, str_of, tostring, truthy, Num};
use crate::player::{self, P};
use crate::util::{method1, script_error};
use crate::{db, logging, onesync, registry, session, vehicle};

// --- base callbacks -------------------------------------------------------------------------

fn register_callback(name: &str, f: impl Fn(Value, FuncRef, Vec<Value>) + 'static) {
    let cb = Callback::raw(move |args| {
        let values: Vec<Value> = fivers::msgpack::unpack(args).map_err(|e| e.to_string())?;
        let mut values = values.into_iter();
        let source = values.next().unwrap_or(Value::Nil);
        let reply = values.next().unwrap_or(Value::Nil);
        let Some(reply) = lua::func(&reply) else {
            return Err("attempt to call a nil value (local 'cb')".into());
        };
        f(source, reply, values.collect());
        Ok(vec![0x90])
    });
    let _ = get_bridge()
        .register_callback
        .call::<_, Value>(&(name, &cb, crate::resource()));
    HOLDS.with(|h| h.borrow_mut().push(cb.hold()));
}

thread_local! {
    static HOLDS: RefCell<Vec<CallbackHold>> = const { RefCell::new(Vec::new()) };
}

fn reply(cb: &FuncRef, value: Value) {
    let _ = cb.invoke(&(value,));
}

fn player_data(p: &P) -> Value {
    obj(vec![
        ("identifier", s(p.borrow().identifier.as_str())),
        ("accounts", method1(p, "getAccounts", &[])),
        ("inventory", method1(p, "getInventory", &[])),
        ("job", method1(p, "getJob", &[])),
        ("loadout", method1(p, "getLoadout", &[])),
        ("money", method1(p, "getMoney", &[])),
        ("position", method1(p, "getCoords", &[Value::Boolean(true)])),
        ("metadata", method1(p, "getMeta", &[])),
    ])
}

fn is_admin(source: &Value) -> bool {
    crate::util::source_of(source).is_some_and(|id| player::is_player_admin_source(id, None))
}

fn finite(value: &Value) -> Option<f64> {
    match value {
        Value::Integer(_) | Value::F32(_) | Value::F64(_) => {
            Num::of(value).map(Num::f).filter(|f| f.is_finite())
        }
        _ => None,
    }
}

fn register_base_callbacks() {
    register_callback("esx:getPlayerData", |source, cb, _| {
        let p = crate::util::source_of(&source).and_then(player::get_player);
        reply(&cb, p.as_ref().map(player_data).unwrap_or(Value::Nil));
    });
    register_callback("esx:isUserAdmin", |source, cb, _| {
        reply(&cb, Value::Boolean(is_admin(&source)));
    });
    register_callback("esx:getGameBuild", |_, cb, _| {
        let build = natives::get_convar("sv_enforceGameBuild", "1604").unwrap_or_default();
        reply(
            &cb,
            lua::parse_number(&build)
                .map(Num::value)
                .unwrap_or(Value::Nil),
        );
    });
    register_callback("esx:getOtherPlayerData", |source, cb, args| {
        if !is_admin(&source) {
            return reply(&cb, Value::Nil);
        }
        let target = args.first().and_then(crate::util::player_id_of);
        let p = target.and_then(player::get_player);
        reply(&cb, p.as_ref().map(player_data).unwrap_or(Value::Nil));
    });
    register_callback("esx:getPlayerNames", |source, cb, args| {
        let players = args.into_iter().next().unwrap_or(Value::Nil);
        if !matches!(players, Value::Map(_) | Value::Array(_)) {
            return reply(&cb, lua::empty());
        }
        let names: Vec<(Value, Value)> = lua::pairs(&players)
            .into_iter()
            .filter(|(id, _)| !lua::same_key(id, &source))
            .filter_map(|(id, _)| {
                let p = crate::util::player_id_of(&id).and_then(player::get_player)?;
                let name = method1(&p, "getName", &[]);
                (!name.is_nil()).then_some((id, name))
            })
            .collect();
        reply(
            &cb,
            if names.is_empty() {
                lua::empty()
            } else {
                Value::Map(names)
            },
        );
    });
    register_callback("esx:spawnVehicle", |source, cb, args| {
        println!("[^3WARNING^7] esx:spawnVehicle callback is deprecated and will be removed in a future update.");
        if !is_admin(&source) {
            return reply(&cb, Value::Boolean(false));
        }
        let Some(id) = crate::util::source_of(&source) else {
            return reply(&cb, Value::Boolean(false));
        };
        let data = args
            .into_iter()
            .next()
            .filter(|v| matches!(v, Value::Map(_) | Value::Array(_)))
            .unwrap_or_else(lua::empty);
        let ped = natives::get_player_ped(id.to_string());
        if ped == 0 || !natives::does_entity_exist(ped) {
            return reply(&cb, Value::Boolean(false));
        }
        let model = get(&data, "model").cloned().unwrap_or(Value::Nil);
        let model_ok = match &model {
            Value::String(_) => str_of(&model).is_some_and(|m| !m.is_empty()),
            other => finite(other).is_some_and(|f| f == f.floor()),
        };
        let model = if model_ok {
            model
        } else {
            Value::from(fivers::joaat("ADDER") as i32)
        };
        let raw = get(&data, "coords").cloned().unwrap_or(Value::Nil);
        let fin = |k: &str| {
            lua::vector(&raw)
                .and_then(|v| {
                    let i = ["x", "y", "z", "w"].iter().position(|x| *x == k)?;
                    v.get(i).map(|f| *f as f64)
                })
                .or_else(|| get(&raw, k).and_then(finite))
                .filter(|f| f.is_finite())
        };
        let coords = match (fin("x"), fin("y"), fin("z")) {
            (Some(x), Some(y), Some(z)) => [x, y, z],
            _ => crate::util::entity_xyz(ped),
        };
        let heading = get(&data, "heading")
            .and_then(Num::parse)
            .map(Num::f)
            .filter(|f| f.is_finite())
            .or_else(|| match lua::type_name(&raw) {
                "vector4" => fin("w"),
                "table" => get(&raw, "w")
                    .and_then(Num::parse)
                    .or_else(|| get(&raw, "heading").and_then(Num::parse))
                    .map(Num::f)
                    .filter(|f| f.is_finite()),
                _ => None,
            })
            .unwrap_or_else(|| natives::get_entity_heading(ped) as f64);
        let props = get(&data, "props")
            .filter(|v| matches!(v, Value::Map(_) | Value::Array(_)))
            .cloned()
            .unwrap_or_else(lua::empty);
        let warp = get(&data, "warp").is_some_and(truthy);
        spawn_now(async move {
            let net_id = match onesync::spawn_vehicle(&model, coords, heading, props, None).await {
                Ok(id) => id,
                Err(e) => {
                    script_error(&e);
                    return reply(&cb, Value::Boolean(false));
                }
            };
            if let (true, Some(net_id)) = (warp, net_id) {
                let vehicle = natives::network_get_entity_from_network_id(net_id);
                let mut timeout = 0;
                while vehicle != 0
                    && natives::does_entity_exist(vehicle)
                    && natives::get_player_ped(id.to_string()) == ped
                    && natives::does_entity_exist(ped)
                    && natives::get_vehicle_ped_is_in(ped, false) != vehicle
                    && timeout <= 15
                {
                    natives::task_warp_ped_into_vehicle(ped, vehicle, -1);
                    timeout += 1;
                    wait(0).await;
                }
            }
            reply(&cb, net_id.map(Value::from).unwrap_or(Value::Nil));
        });
    });
}

// --- creating jobs ---------------------------------------------------------------------------

fn job_notify(kind: &str, resource: &str, message: &str) {
    let tag = match kind {
        "SUCCESS" => "^2[SUCCESS]^7",
        "ERROR" => "^1[ERROR]^7",
        _ => "^6[INFO]^7",
    };
    println!("^5[{resource}]^7-{tag} {message}");
}

fn empty_text(value: &Value) -> bool {
    value.is_nil() || str_of(value) == Some("")
}

/// `ESX.CreateJob(name, label, grades, jobType)`.
async fn create_job(
    name: Value,
    label: Value,
    grades: Value,
    job_type: Value,
) -> Result<bool, String> {
    let resource = natives::get_invoking_resource().unwrap_or_else(|| "nil".into());
    if empty_text(&name) {
        job_notify("ERROR", &resource, "Missing argument `name`");
        return Ok(false);
    }
    if empty_text(&label) {
        job_notify("ERROR", &resource, "Missing argument `label`");
        return Ok(false);
    }
    if lua::pairs(&grades).is_empty() {
        job_notify("ERROR", &resource, "Missing argument `grades`");
        return Ok(false);
    }
    let name_text = tostring(&name);
    let (mut label, mut job_type) = (
        label,
        if matches!(job_type, Value::String(_)) {
            job_type
        } else {
            s("civ")
        },
    );

    let existing = db::call(
        "single",
        "SELECT `label`, `type` FROM `jobs` WHERE `name` = ?",
        Value::Array(vec![name.clone()]),
    )
    .await?;
    let mut existing_grades: Vec<String> = Vec::new();
    let exists = !existing.is_nil();
    if exists {
        label = get(&existing, "label").cloned().unwrap_or(Value::Nil);
        job_type = get(&existing, "type").cloned().unwrap_or(Value::Nil);
        let rows = db::call(
            "query",
            "SELECT `grade` FROM `job_grades` WHERE `job_name` = ?",
            Value::Array(vec![name.clone()]),
        )
        .await?;
        for row in lua::ipairs(&rows) {
            existing_grades.push(get(row, "grade").map(tostring).unwrap_or_default());
        }
    }

    let mut queries: Vec<Value> = Vec::new();
    if !exists {
        queries.push(obj(vec![
            (
                "query",
                s("INSERT INTO `jobs` (`name`, `label`, `type`) VALUES (?, ?, ?)"),
            ),
            (
                "values",
                Value::Array(vec![name.clone(), label.clone(), job_type.clone()]),
            ),
        ]));
    }
    let mut new_grades: Vec<Value> = Vec::new();
    for (_, grade) in lua::pairs(&grades) {
        let field = |k: &str| get(grade, k).cloned().unwrap_or(Value::Nil);
        if existing_grades.contains(&tostring(&field("grade"))) {
            continue;
        }
        let skin = |k: &str| match get(grade, k).filter(|v| truthy(v)) {
            Some(v) => s(crate::json::encode(v)),
            None => s("{}"),
        };
        let (male, female) = (skin("skin_male"), skin("skin_female"));
        new_grades.push(obj(vec![
            ("grade", field("grade")),
            ("name", field("name")),
            ("label", field("label")),
            ("salary", field("salary")),
            ("skin_male", male.clone()),
            ("skin_female", female.clone()),
        ]));
        queries.push(obj(vec![
            (
                "query",
                s("INSERT INTO job_grades (job_name, grade, name, label, salary, skin_male, skin_female) VALUES (?, ?, ?, ?, ?, ?, ?)"),
            ),
            (
                "values",
                Value::Array(vec![
                    name.clone(),
                    field("grade"),
                    field("name"),
                    field("label"),
                    field("salary"),
                    male,
                    female,
                ]),
            ),
        ]));
    }
    if queries.is_empty() {
        job_notify(
            "ERROR",
            &resource,
            &format!("Job or grades already exists: `{name_text}`"),
        );
        return Ok(false);
    }
    let result = db::call_with("transaction", Value::Array(queries), lua::empty()).await;
    if !result.as_ref().is_ok_and(truthy) {
        if let Err(e) = result {
            script_error(&e);
        }
        job_notify(
            "ERROR",
            &resource,
            &format!("Failed to insert one or more grades for job: `{name_text}`"),
        );
        return Ok(false);
    }

    let mut job = registry::job(&name_text).unwrap_or_else(|| {
        obj(vec![
            ("name", name.clone()),
            ("label", label.clone()),
            ("type", job_type.clone()),
            ("grades", lua::empty()),
        ])
    });
    let mut table = get(&job, "grades").cloned().unwrap_or_else(lua::empty);
    for g in &new_grades {
        let field = |k: &str| get(g, k).cloned().unwrap_or(Value::Nil);
        lua::set(
            &mut table,
            &tostring(&field("grade")),
            obj(vec![
                ("job_name", name.clone()),
                ("grade", field("grade")),
                ("name", field("name")),
                ("label", field("label")),
                ("salary", field("salary")),
                ("skin_male", field("skin_male")),
                ("skin_female", field("skin_female")),
            ]),
        );
    }
    lua::set(&mut job, "grades", table);
    registry::set_job(&name_text, job.clone());
    job_notify(
        "SUCCESS",
        &resource,
        &format!("Job created successfully: `{name_text}`"),
    );
    let _ = events::trigger_event("esx:jobCreated", &(name, job));
    Ok(true)
}

// --- npwd -------------------------------------------------------------------------------------

fn npwd_started() -> bool {
    natives::get_resource_state("npwd").is_some_and(|s| s.contains("start"))
}

fn npwd_new_player(p: &P) {
    let data = obj(vec![
        ("source", Value::from(p.borrow().source)),
        ("identifier", s(p.borrow().identifier.as_str())),
        ("firstname", method1(p, "get", &[s("firstName")])),
        ("lastname", method1(p, "get", &[s("lastName")])),
    ]);
    if let Err(e) = exports::call_export::<_, Value>("npwd", "newPlayer", &(data,)) {
        script_error(&e.to_string());
    }
}

thread_local! {
    static NPWD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn register_npwd() {
    NPWD.with(|n| n.set(npwd_started()));
    events::on("onServerResourceStart", |resource: String| {
        if resource != "npwd" {
            return;
        }
        let started = npwd_started();
        NPWD.with(|n| n.set(started));
        if started {
            for p in player::all() {
                npwd_new_player(&p);
            }
        }
    });
    events::on("onServerResourceStop", |resource: String| {
        if resource == "npwd" {
            NPWD.with(|n| n.set(false));
        }
    });
    events::on("esx:playerLoaded", |id: Value| {
        if !NPWD.with(|n| n.get()) {
            return;
        }
        if let Some(p) = crate::util::source_of(&id).and_then(player::get_player) {
            npwd_new_player(&p);
        }
    });
    events::on("esx:playerLogout", |id: Value| {
        if !NPWD.with(|n| n.get()) {
            return;
        }
        if let Err(e) = exports::call_export::<_, Value>("npwd", "unloadPlayer", &(id,)) {
            script_error(&e.to_string());
        }
    });
}

// --- the resource guard ------------------------------------------------------------------------

const FORBIDDEN: [&str; 8] = [
    "essentialmode",
    "es_admin2",
    "basic-gamemode",
    "mapmanager",
    "fivem-map-skater",
    "fivem-map-hipster",
    "qb-core",
    "default_spawnpoint",
];

fn stop_error(resource: &str) {
    script_error(&format!(
        "WE STOPPED A RESOURCE THAT WILL BREAK ^1ESX^1, PLEASE REMOVE ^5{resource}^1"
    ));
}

fn register_resource_guard() {
    events::on("txAdmin:events:scheduledRestart", |data: Value| {
        let seconds = get(&data, "secondsRemaining").and_then(Num::of).map(Num::f);
        if seconds == Some(60.0) {
            spawn(async {
                wait(50000).await;
                session::save_players(None);
            });
        }
    });
    events::on("txAdmin:events:serverShuttingDown", || {
        session::save_players(None);
    });
    events::on("onResourceStart", |resource: String| {
        if !FORBIDDEN.contains(&resource.to_lowercase().as_str()) {
            return;
        }
        spawn_now(async move {
            while natives::get_resource_state(resource.as_str()).as_deref() != Some("started") {
                wait(0).await;
            }
            natives::stop_resource(resource.as_str());
            stop_error(&resource);
        });
    });
    for resource in FORBIDDEN {
        let state = natives::get_resource_state(resource).unwrap_or_default();
        if state == "started" || state == "starting" {
            natives::stop_resource(resource);
            stop_error(resource);
        }
    }
}

// --- the functions of the shared object -------------------------------------------------

fn values(args: &[u8]) -> Result<Vec<Value>, String> {
    fivers::msgpack::unpack(args).map_err(|e| e.to_string())
}

fn sync(f: impl Fn(&[Value]) -> Result<Value, String> + 'static) -> CallbackHold {
    Callback::raw(move |args| {
        let values = values(args)?;
        let result = f(&values)?;
        fivers::msgpack::pack(&vec![result]).map_err(|e| e.to_string())
    })
    .hold()
}

fn at(args: &[Value], i: usize) -> Value {
    args.get(i).cloned().unwrap_or(Value::Nil)
}

/// The functions of the shared object that these modules add.
pub fn functions() -> Vec<(&'static str, CallbackHold)> {
    vec![
        (
            "RegisterCommand",
            sync(|a| {
                crate::commands::register_lua(a);
                Ok(Value::Nil)
            }),
        ),
        (
            "DiscordLog",
            sync(|a| {
                logging::discord_log(&at(a, 0), &at(a, 1), &at(a, 2), &at(a, 3));
                Ok(Value::Nil)
            }),
        ),
        (
            "DiscordLogFields",
            sync(|a| {
                logging::discord_log_fields(&at(a, 0), &at(a, 1), &at(a, 2), &at(a, 3));
                Ok(Value::Nil)
            }),
        ),
        (
            "RegisterPlayerFunctionOverrides",
            sync(|a| {
                player::register_overrides(&at(a, 0), &at(a, 1));
                Ok(Value::Nil)
            }),
        ),
        (
            "SetPlayerFunctionOverride",
            sync(|a| {
                player::set_override(&at(a, 0));
                Ok(Value::Nil)
            }),
        ),
        (
            "GetExtendedVehicleFromPlate",
            sync(|a| vehicle::from_plate(&at(a, 0))),
        ),
        (
            "CreateExtendedVehicle",
            Callback::new_async(|owner: Value, plate: Value, coords: Value| {
                vehicle::create(owner, plate, coords)
            })
            .hold(),
        ),
        (
            "GetVehicleType",
            Callback::new_async(|model: Value, player: Value, cb: Value| async move {
                let (player, cb) = match (lua::func(&player), lua::func(&cb)) {
                    (Some(f), _) if cb.is_nil() => (None, Some(f)),
                    (_, f) => (crate::util::source_of(&player), f),
                };
                let kind = vehicle::get_vehicle_type(&model, player).await;
                let value = kind.map(s).unwrap_or(Value::Nil);
                match cb {
                    Some(cb) => {
                        let _ = cb.invoke(&(value,));
                        Value::Nil
                    }
                    None => value,
                }
            })
            .hold(),
        ),
        (
            "CreateJob",
            Callback::new_async(|name: Value, label: Value, grades: Value, kind: Value| {
                create_job(name, label, grades, kind)
            })
            .hold(),
        ),
        (
            "CreatePickup",
            sync(|a| Ok(crate::inventory::create_pickup_lua(a))),
        ),
    ]
}

/// Registers the callbacks and the event handlers of these modules.
pub fn register() {
    register_base_callbacks();
    register_npwd();
    register_resource_guard();
}
