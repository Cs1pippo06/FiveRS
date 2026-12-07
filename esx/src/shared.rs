// SPDX-License-Identifier: GPL-3.0-only
//! The ESX object that other resources receive (`getSharedObject`), and the
//! exports of es_extended.
//!
//! The object holds the functions of the Lua part as they are, and the
//! functions of this module, made once: every copy carries the same
//! references.

use std::cell::RefCell;

use fivers::handler::IntoReturn;
use fivers::natives::server as natives;
use fivers::prelude::*;
use fivers::refs::CallbackHold;
use fivers::{msgpack, Value};

use crate::bridge::{config_bool, get_bridge};
use crate::lua::{self, get, s, str_of, tostring, truthy, Num};
use crate::player::{self, P};
use crate::{registry, session};

/// Any number of return values.
pub struct Multi(pub Vec<Value>);

impl IntoReturn for Multi {
    fn into_return(self) -> Result<Vec<u8>, String> {
        msgpack::pack(&self.0).map_err(|e| e.to_string())
    }
}

type R = Result<Vec<Value>, String>;

fn arg(args: &[Value], i: usize) -> &Value {
    args.get(i).unwrap_or(&Value::Nil)
}

fn one(v: Value) -> R {
    Ok(vec![v])
}

fn source_of(value: &Value) -> Option<i64> {
    Num::of(value)
        .filter(|n| n.f().fract() == 0.0)
        .map(|n| n.f() as i64)
}

fn player_value(p: Option<P>) -> Value {
    p.map(|p| player::to_value(&p)).unwrap_or(Value::Nil)
}

/// `GetPlayers()`: the ids of the players, as strings.
fn get_players() -> Value {
    let count = natives::get_num_player_indices();
    Value::Array(
        (0..count)
            .filter_map(natives::get_player_from_index)
            .map(s)
            .collect(),
    )
}

/// `xPlayer[key] == val`, with `job` compared by name.
fn matches(p: &P, key: &str, val: &Value) -> bool {
    if key == "job" {
        // A job table is never equal to the value, so only the name counts.
        return str_of(val).is_some_and(|v| player::job_name(p) == v);
    }
    // In Lua a table equals only itself, never a copy.
    if matches!(val, Value::Map(_) | Value::Array(_)) {
        return false;
    }
    let table = player::to_value(p);
    get(&table, key).is_some_and(|v| lua::same_key(v, val))
}

fn entry(p: &P, minimal: bool) -> Value {
    if minimal {
        Value::from(p.borrow().source)
    } else {
        player::to_value(p)
    }
}

/// `ESX.GetExtendedPlayers(key, val, minimal)`.
fn get_extended_players(key: &Value, val: &Value, minimal: bool) -> Value {
    let players = player::all();
    let Some(key) = (if truthy(key) {
        Some(tostring(key))
    } else {
        None
    }) else {
        return Value::Array(players.iter().map(|p| entry(p, minimal)).collect());
    };
    if matches!(val, Value::Map(_) | Value::Array(_)) {
        // xPlayers[value] for each value of the list, as checkTable fills it.
        let values: Vec<Value> = lua::ipairs(val).into_iter().cloned().collect();
        let mut out: Vec<(Value, Vec<Value>)> = Vec::new();
        for v in &values {
            if !out.iter().any(|(k, _)| lua::same_key(k, v)) {
                out.push((v.clone(), Vec::new()));
            }
        }
        for p in &players {
            for v in &values {
                if matches(p, &key, v) {
                    if let Some((_, list)) = out.iter_mut().find(|(k, _)| lua::same_key(k, v)) {
                        list.push(entry(p, minimal));
                    }
                }
            }
        }
        if out.is_empty() {
            return lua::empty();
        }
        return Value::Map(
            out.into_iter()
                .map(|(k, list)| (k, Value::Array(list)))
                .collect(),
        );
    }
    Value::Array(
        players
            .iter()
            .filter(|p| matches(p, &key, val))
            .map(|p| entry(p, minimal))
            .collect(),
    )
}

/// `ESX.GetNumPlayers(key, val)`.
fn get_num_players(key: &Value, val: &Value) -> Value {
    if !truthy(key) {
        return Value::from(lua::len(&get_players()) as i64);
    }
    let key_text = tostring(key);
    if matches!(val, Value::Map(_) | Value::Array(_)) {
        if key_text == "job" {
            let counts: Vec<(Value, Value)> = lua::ipairs(val)
                .into_iter()
                .map(|v| (v.clone(), Value::from(session::job_count(&tostring(v)))))
                .collect();
            return if counts.is_empty() {
                lua::empty()
            } else {
                Value::Map(counts)
            };
        }
        let filtered = get_extended_players(key, val, false);
        let counts: Vec<(Value, Value)> = lua::pairs(&filtered)
            .into_iter()
            .map(|(k, list)| (k, Value::from(lua::len(list) as i64)))
            .collect();
        return if counts.is_empty() {
            lua::empty()
        } else {
            Value::Map(counts)
        };
    }
    if key_text == "job" {
        return Value::from(session::job_count(&tostring(val)));
    }
    Value::from(lua::len(&get_extended_players(key, val, false)) as i64)
}

/// `ESX.TriggerClientEvent(eventName, playerIds, ...)`.
fn trigger_client_event(args: &[Value]) -> R {
    let name = tostring(arg(args, 0));
    let rest = args.get(2..).unwrap_or(&[]);
    match arg(args, 1) {
        target @ (Value::Integer(_) | Value::F64(_) | Value::F32(_)) => {
            let _ = events::trigger_client_event(&name, lua::tostring(target), &rest);
        }
        list => {
            for id in lua::ipairs(list) {
                let _ = events::trigger_client_event(&name, lua::tostring(id), &rest);
            }
        }
    }
    Ok(vec![])
}

/// Calls a function and gives all its return values.
fn call_all<A: serde::Serialize + ?Sized>(f: &fivers::FuncRef, args: &A) -> R {
    let packed = msgpack::pack_args(args).map_err(|e| e.to_string())?;
    let result = f.call_raw(&packed).map_err(|e| e.to_string())?;
    if result.is_empty() || result == [0xC0] {
        return Ok(vec![]);
    }
    msgpack::unpack(&result).map_err(|e| e.to_string())
}

type Sync = fn(&[Value]) -> R;

/// The functions of the shared object that this module runs.
const FUNCTIONS: &[(&str, Sync)] = &[
    ("GetPlayers", |_| one(get_players())),
    ("GetExtendedPlayers", |a| {
        one(get_extended_players(
            arg(a, 0),
            arg(a, 1),
            truthy(arg(a, 2)),
        ))
    }),
    ("GetNumPlayers", |a| {
        one(get_num_players(arg(a, 0), arg(a, 1)))
    }),
    ("GetPlayerFromId", |a| {
        let id = Num::parse(arg(a, 0)).and_then(|n| source_of(&n.value()));
        one(player_value(id.and_then(player::get_player)))
    }),
    ("GetPlayerFromIdentifier", |a| {
        one(player_value(
            str_of(arg(a, 0)).and_then(player::by_identifier),
        ))
    }),
    ("GetPlayerIdFromIdentifier", |a| {
        one(str_of(arg(a, 0))
            .and_then(player::by_identifier)
            .map(|p| Value::from(p.borrow().source))
            .unwrap_or(Value::Nil))
    }),
    ("IsPlayerLoaded", |a| {
        one(Value::Boolean(
            source_of(arg(a, 0)).and_then(player::get_player).is_some(),
        ))
    }),
    ("GetIdentifier", |a| {
        // Two results, as `identifier:gsub(...)` gives the count too.
        let id = Num::parse(arg(a, 0)).map(|n| n.f() as i64).unwrap_or(-1);
        let (identifier, count) = session::get_identifier_counted(id)?;
        Ok(vec![s(identifier), Value::from(count)])
    }),
    ("Trace", |a| {
        if config_bool("EnableDebug") {
            println!("[^2TRACE^7] {}^7", tostring(arg(a, 0)));
        }
        Ok(vec![])
    }),
    ("TriggerClientEvent", trigger_client_event),
    ("RegisterServerCallback", |a| {
        let owner = natives::get_invoking_resource().unwrap_or_else(crate::resource);
        call_all(
            &get_bridge().register_callback,
            &(arg(a, 0), arg(a, 1), owner),
        )
    }),
    ("TriggerClientCallback", |a| {
        let mut all = vec![arg(a, 1).clone(), arg(a, 0).clone(), arg(a, 2).clone()];
        all.extend_from_slice(a.get(3..).unwrap_or(&[]));
        call_all(&get_bridge().trigger_callback, &all)
    }),
    ("DoesServerCallbackExist", |a| {
        call_all(&get_bridge().callback_valid, &(arg(a, 0),))
    }),
    ("GetItemLabel", |a| one(registry::item_label(arg(a, 0)))),
    ("GetItems", |_| one(registry::items_value())),
    ("UseItem", |a| {
        registry::use_item(arg(a, 0), arg(a, 1), a.get(2..).unwrap_or(&[]));
        Ok(vec![])
    }),
    ("GetUsableItems", |_| one(registry::usable_items())),
    ("RegisterUsableItem", |a| {
        let name = tostring(arg(a, 0));
        match lua::func(arg(a, 1)) {
            Some(cb) => registry::register_usable(&name, cb),
            None => println!("[^3WARNING^7] RegisterUsableItem: ^5{name}^7 needs a function"),
        }
        Ok(vec![])
    }),
];

fn sync_callback(f: Sync) -> CallbackHold {
    Callback::raw(move |args| {
        let values: Vec<Value> = msgpack::unpack(args).map_err(|e| e.to_string())?;
        msgpack::pack(&f(&values)?).map_err(|e| e.to_string())
    })
    .hold()
}

thread_local! {
    static HOLDS: RefCell<Vec<CallbackHold>> = const { RefCell::new(Vec::new()) };
    /// The part of the shared object that does not change: functions.
    static FIXED: RefCell<Vec<(Value, Value)>> = const { RefCell::new(Vec::new()) };
}

type V = Value;

/// Builds the functions of the shared object, once the bridge is loaded.
pub fn init() {
    let mut fixed: Vec<(Value, Value)> = Vec::new();
    let mut holds = Vec::new();
    let mut add = |name: &str, hold: CallbackHold| {
        fixed.push((s(name), lua::func_value(hold.ref_string())));
        holds.push(hold);
    };
    for (name, f) in FUNCTIONS {
        add(name, sync_callback(*f));
    }
    add(
        "GetJobs",
        Callback::new_async(|job_type: V| async move {
            registry::wait_for_jobs().await;
            registry::get_jobs(&job_type)
        })
        .hold(),
    );
    add(
        "DoesJobExist",
        Callback::new_async(|job: V, grade: V| async move {
            registry::wait_for_jobs().await;
            registry::does_job_exist(&job, &s(tostring(&grade)))
        })
        .hold(),
    );
    add(
        "RefreshJobs",
        Callback::new_async(|| async { registry::refresh_jobs().await }).hold(),
    );
    add(
        "RefreshJob",
        Callback::new_async(|name: V| async move { registry::refresh_job(&name).await }).hold(),
    );
    add(
        "RefreshItems",
        Callback::new_async(|| async { registry::refresh_items().await.map(|n| n as i64) }).hold(),
    );
    add(
        "AddItems",
        Callback::new_async(|items: V| async move { registry::add_items(&items).await }).hold(),
    );
    add(
        "AwaitClientCallback",
        Callback::new_async(
            |player: V, name: V, a1: V, a2: V, a3: V, a4: V, a5: V, a6: V| async move {
                let mut args = vec![name, player, a1, a2, a3, a4, a5, a6];
                while args.len() > 2 && args.last().is_some_and(Value::is_nil) {
                    args.pop();
                }
                let values = get_bridge()
                    .await_callback
                    .call_async_all(&args)
                    .await
                    .map_err(|e| e.to_string())?;
                Ok::<_, String>(Multi(values))
            },
        )
        .hold(),
    );

    // ESX.OneSync: the functions of esx_lib that compat.lua sets, and the
    // Spawn functions of this module.
    let mut onesync: Vec<(Value, Value)> = get(&get_bridge().esx, "OneSync")
        .map(|t| {
            lua::pairs(t)
                .into_iter()
                .map(|(k, v)| (k, v.clone()))
                .collect()
        })
        .unwrap_or_default();
    for (name, hold) in crate::onesync::functions() {
        onesync.retain(|(k, _)| str_of(k) != Some(name));
        onesync.push((s(name), lua::func_value(hold.ref_string())));
        holds.push(hold);
    }
    fixed.push((s("OneSync"), Value::Map(onesync)));
    for (name, hold) in crate::services::functions() {
        fixed.push((s(name), lua::func_value(hold.ref_string())));
        holds.push(hold);
    }

    let names: Vec<Value> = fixed.iter().map(|(k, _)| k.clone()).collect();
    let mut all: Vec<(Value, Value)> = lua::pairs(&get_bridge().esx)
        .into_iter()
        .filter(|(k, _)| {
            !names.contains(k) && !matches!(str_of(k), Some("Players" | "Jobs" | "Items"))
        })
        .map(|(k, v)| (k, v.clone()))
        .collect();
    all.extend(fixed);
    FIXED.with(|f| *f.borrow_mut() = all);
    HOLDS.with(|h| *h.borrow_mut() = holds);
}

/// The ESX table: its functions, and the players, jobs and items of now.
pub fn shared_object() -> Value {
    let mut pairs = FIXED.with(|f| f.borrow().clone());
    let players: Vec<(Value, Value)> = player::all()
        .iter()
        .map(|p| (Value::from(p.borrow().source), player::to_value(p)))
        .collect();
    pairs.push((
        s("Players"),
        if players.is_empty() {
            lua::empty()
        } else {
            Value::Map(players)
        },
    ));
    pairs.push((s("Jobs"), registry::jobs_value()));
    pairs.push((s("Items"), registry::items_value()));
    Value::Map(pairs)
}

/// `Core.RegisteredCommands`, for the command suggestions of clients.
pub fn registered_commands() -> Value {
    crate::commands::registered()
}

/// The exports and the `esx:getSharedObject` event.
pub fn register_exports() {
    exports::export("getSharedObject", shared_object);
    events::on("esx:getSharedObject", |cb: Value| {
        if let Some(cb) = lua::func(&cb) {
            let _ = cb.invoke(&(shared_object(),));
        }
    });
    exports::export(
        "RunStaticPlayerMethod",
        |src: V,
         method: V,
         a1: V,
         a2: V,
         a3: V,
         a4: V,
         a5: V,
         a6: V,
         a7: V,
         a8: V|
         -> Result<Multi, String> {
            let Some(p) = source_of(&src).and_then(player::get_player) else {
                return Ok(Multi(vec![]));
            };
            let mut args = vec![a1, a2, a3, a4, a5, a6, a7, a8];
            while args.last().is_some_and(Value::is_nil) {
                args.pop();
            }
            let name = tostring(&method);
            if player::method_index(&name).is_none() {
                return Err(format!(
                    "Attempted to call invalid method on playerId {}: {}",
                    tostring(&src),
                    name
                ));
            }
            player::call_method(&p, &name, &args).map(Multi)
        },
    );
    exports::export("SavePlayer", |id: V, cb: V| {
        let p = Num::parse(&id)
            .and_then(|n| source_of(&n.value()))
            .and_then(player::get_player);
        let cb = lua::func(&cb).map(|f| {
            Box::new(move |success: bool| {
                let _ = f.invoke(&(success,));
            }) as Box<dyn FnOnce(bool)>
        });
        session::save_player(p, cb, false);
    });
    exports::export_async(
        "WithPlayerPersistence",
        |identifier: V, action: V, fail_closed: V| async move {
            let (a, b) = session::with_persistence_export(identifier, action, fail_closed).await?;
            Ok::<_, String>(Multi(vec![a, b]))
        },
    );
}
