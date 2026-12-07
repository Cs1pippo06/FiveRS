// SPDX-License-Identifier: GPL-3.0-only
//! The jobs and the items of the database: ESX.Jobs and ESX.Items, and the
//! usable items (server/modules/jobs/registry.lua, server/modules/items/*).

use std::cell::RefCell;
use std::collections::HashMap;

use fivers::prelude::*;
use fivers::{FuncRef, Value};

use crate::db;
use crate::lua::{self, get, obj, s, str_of, tostring, Num};

#[derive(Default)]
struct Jobs {
    loaded: bool,
    /// Name, then the job table with its grades, in the order of the database.
    list: Vec<(String, Value)>,
}

#[derive(Default)]
struct Items {
    list: Vec<(String, Value)>,
    usable: HashMap<String, FuncRef>,
}

thread_local! {
    static JOBS: RefCell<Jobs> = RefCell::new(Jobs::default());
    static ITEMS: RefCell<Items> = RefCell::new(Items::default());
}

/// A table from its pairs: an empty one packs as Lua packs `{}`.
fn table(pairs: Vec<(Value, Value)>) -> Value {
    if pairs.is_empty() {
        lua::empty()
    } else {
        Value::Map(pairs)
    }
}

// --- jobs ------------------------------------------------------------------------

pub fn jobs_loaded() -> bool {
    JOBS.with(|j| j.borrow().loaded)
}

/// Waits until the jobs are loaded, as `while not Core.JobsLoaded`.
pub async fn wait_for_jobs() {
    while !jobs_loaded() {
        wait(200).await;
    }
}

/// The table of a job, with its grades.
pub fn job(name: &str) -> Option<Value> {
    JOBS.with(|j| {
        j.borrow()
            .list
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    })
}

/// The grade of a job, by the text of its number.
pub fn grade(job_table: &Value, grade: &str) -> Option<Value> {
    get(job_table, "grades")
        .and_then(|g| get(g, grade))
        .cloned()
}

/// `ESX.DoesJobExist(job, grade)`, once the jobs are loaded.
pub fn does_job_exist(name: &Value, grade_value: &Value) -> bool {
    let Some(name) = str_of(name) else {
        return false;
    };
    let key = tostring(grade_value);
    JOBS.with(|j| {
        j.borrow()
            .list
            .iter()
            .find(|(n, _)| n == name)
            .is_some_and(|(_, job)| get(job, "grades").and_then(|g| get(g, &key)).is_some())
    })
}

/// `ESX.Jobs[name] = job`.
pub fn set_job(name: &str, job: Value) {
    JOBS.with(|j| {
        let mut j = j.borrow_mut();
        match j.list.iter_mut().find(|(n, _)| n == name) {
            Some(entry) => entry.1 = job,
            None => j.list.push((name.to_string(), job)),
        }
    });
}

/// `ESX.Jobs`.
pub fn jobs_value() -> Value {
    JOBS.with(|j| {
        table(
            j.borrow()
                .list
                .iter()
                .map(|(n, v)| (s(n.as_str()), v.clone()))
                .collect(),
        )
    })
}

/// `ESX.GetJobs(jobType)`: all jobs, or those of a type or of a list of types.
pub fn get_jobs(job_type: &Value) -> Value {
    let types: Vec<String> = match job_type {
        Value::Nil | Value::Boolean(false) => return jobs_value(),
        Value::String(t) => vec![t.as_str().unwrap_or("").to_string()],
        other => lua::ipairs(other).into_iter().map(tostring).collect(),
    };
    JOBS.with(|j| {
        table(
            j.borrow()
                .list
                .iter()
                .filter(|(_, job)| {
                    get(job, "type")
                        .and_then(str_of)
                        .is_some_and(|t| types.iter().any(|x| x == t))
                })
                .map(|(n, v)| (s(n.as_str()), v.clone()))
                .collect(),
        )
    })
}

fn rows(result: Value) -> Vec<Value> {
    match result {
        Value::Array(rows) => rows,
        _ => Vec::new(),
    }
}

/// `ESX.RefreshJobs()`. An error of the database stops it, as the await
/// of the MySQL library raises it.
pub async fn refresh_jobs() -> Result<(), String> {
    JOBS.with(|j| j.borrow_mut().loaded = false);
    let jobs = rows(db::call("query", "SELECT * FROM jobs", lua::empty()).await?);
    let grades = rows(db::call("query", "SELECT * FROM job_grades", lua::empty()).await?);

    let mut list: Vec<(String, Value)> = Vec::new();
    for mut job in jobs {
        let Some(name) = get(&job, "name").and_then(str_of).map(str::to_string) else {
            continue;
        };
        lua::set(&mut job, "grades", Value::Map(Vec::new()));
        match list.iter_mut().find(|(n, _)| *n == name) {
            Some(slot) => slot.1 = job,
            None => list.push((name, job)),
        }
    }
    for grade_row in grades {
        let job_name = tostring(get(&grade_row, "job_name").unwrap_or(&Value::Nil));
        match list.iter_mut().find(|(n, _)| *n == job_name) {
            Some((_, job)) => {
                let key = get(&grade_row, "grade").map(tostring).unwrap_or_default();
                if let Some(table) = lua::get_mut(job, "grades") {
                    lua::set(table, &key, grade_row);
                }
            }
            None => println!(
                "[^3WARNING^7] Ignoring job grades for ^5\"{job_name}\"^0 due to missing job"
            ),
        }
    }
    list.retain(|(name, job)| {
        let has = get(job, "grades").is_some_and(|g| !lua::pairs(g).is_empty());
        if !has {
            println!("[^3WARNING^7] Ignoring job ^5\"{name}\"^0 due to no job grades found");
        }
        has
    });

    if !list.iter().any(|(n, _)| n == "unemployed") {
        list.push((
            "unemployed".into(),
            obj(vec![
                ("name", s("unemployed")),
                ("label", s("Unemployed")),
                ("type", s("civ")),
                ("whitelisted", Value::Boolean(false)),
                ("grades", Value::Map(Vec::new())),
            ]),
        ));
    }
    let unemployed = list
        .iter_mut()
        .find(|(n, _)| n == "unemployed")
        .map(|(_, j)| j)
        .unwrap();
    if get(unemployed, "grades")
        .and_then(|g| get(g, "0"))
        .is_none()
    {
        if get(unemployed, "grades").is_none() {
            lua::set(unemployed, "grades", Value::Map(Vec::new()));
        }
        let grades = lua::get_mut(unemployed, "grades").unwrap();
        lua::set(
            grades,
            "0",
            obj(vec![
                ("grade", Value::from(0)),
                ("name", s("unemployed")),
                ("label", s("Unemployed")),
                ("salary", Value::from(200)),
                ("skin_male", s("{}")),
                ("skin_female", s("{}")),
            ]),
        );
        println!("[^3WARNING^7] Missing unemployed grade 0, using the default fallback");
    }

    JOBS.with(|j| j.borrow_mut().list = list);
    let _ = events::trigger_event("esx:jobsRefreshed", &());
    JOBS.with(|j| j.borrow_mut().loaded = true);
    Ok(())
}

/// `ESX.RefreshJob(jobName)`.
pub async fn refresh_job(name: &Value) -> Result<bool, String> {
    let Some(name) = str_of(name).filter(|n| !n.is_empty()).map(str::to_string) else {
        return Ok(false);
    };
    let params = Value::Array(vec![s(name.as_str())]);
    let job = db::call(
        "single",
        "SELECT * FROM jobs WHERE name = ?",
        params.clone(),
    )
    .await?;
    if !matches!(job, Value::Map(_)) {
        return Ok(remove_stale_job(&name, "missing job"));
    }
    let grades = match db::call(
        "query",
        "SELECT * FROM job_grades WHERE job_name = ?",
        params,
    )
    .await?
    {
        Value::Array(rows) => rows,
        other => {
            return Err(format!(
                "attempt to get length of a {} value (local 'jobGrades')",
                lua::type_name(&other)
            ))
        }
    };
    if grades.is_empty() {
        return Ok(remove_stale_job(&name, "no job grades found"));
    }
    let mut job = job;
    let mut table = Value::Map(Vec::new());
    for g in grades {
        let key = get(&g, "grade").map(tostring).unwrap_or_default();
        lua::set(&mut table, &key, g);
    }
    lua::set(&mut job, "grades", table);
    JOBS.with(|j| {
        let mut j = j.borrow_mut();
        match j.list.iter_mut().find(|(n, _)| *n == name) {
            Some(slot) => slot.1 = job.clone(),
            None => j.list.push((name.clone(), job.clone())),
        }
    });
    for player in crate::player::all() {
        if crate::player::job_name(&player) == name {
            let _ = crate::player::refresh_job(&player);
        }
    }
    let _ = events::trigger_event("esx:jobRefreshed", &(name.as_str(), job));
    Ok(true)
}

fn remove_stale_job(name: &str, reason: &str) -> bool {
    JOBS.with(|j| j.borrow_mut().list.retain(|(n, _)| n != name));
    println!("[^3WARNING^7] Ignoring refresh of job ^5\"{name}\"^0 due to {reason}");
    if name == "unemployed" || !does_job_exist(&s("unemployed"), &Value::from(0)) {
        return false;
    }
    for player in crate::player::all() {
        if crate::player::job_name(&player) == name {
            let _ = crate::player::set_job(
                &player,
                &s("unemployed"),
                &Value::from(0),
                &Value::Boolean(false),
            );
        }
    }
    let _ = events::trigger_event("esx:jobRemoved", &(name, reason));
    false
}

// --- items -------------------------------------------------------------------------

/// The registry entry of an item: label, weight, rare, canRemove.
pub fn item(name: &str) -> Option<Value> {
    ITEMS.with(|i| {
        i.borrow()
            .list
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    })
}

pub fn item_exists(name: &str) -> bool {
    ITEMS.with(|i| i.borrow().list.iter().any(|(n, _)| n == name))
}

/// The weight of an item, 0 if it has none.
pub fn item_weight(name: &str) -> Option<Num> {
    ITEMS.with(|i| {
        i.borrow()
            .list
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| get(v, "weight").and_then(Num::of).unwrap_or(Num::Int(0)))
    })
}

/// `ESX.Items`.
pub fn items_value() -> Value {
    ITEMS.with(|i| {
        table(
            i.borrow()
                .list
                .iter()
                .map(|(n, v)| (s(n.as_str()), v.clone()))
                .collect(),
        )
    })
}

/// `ESX.GetItemLabel(item)`.
pub fn item_label(name: &Value) -> Value {
    match str_of(name).and_then(item) {
        Some(entry) => get(&entry, "label").cloned().unwrap_or(Value::Nil),
        None => {
            println!(
                "[^3WARNING^7] Attemting to get invalid Item -> ^5{}^7",
                tostring(name)
            );
            Value::Nil
        }
    }
}

/// `ESX.RefreshItems()`: the number of items.
pub async fn refresh_items() -> Result<usize, String> {
    let items = rows(db::call("query", "SELECT * FROM items", lua::empty()).await?);
    let count = items.len();
    let mut list: Vec<(String, Value)> = Vec::with_capacity(count);
    for row in items {
        let Some(name) = get(&row, "name").and_then(str_of).map(str::to_string) else {
            continue;
        };
        let mut entry = Vec::new();
        for (key, column) in [
            ("label", "label"),
            ("weight", "weight"),
            ("rare", "rare"),
            ("canRemove", "can_remove"),
        ] {
            if let Some(v) = get(&row, column) {
                entry.push((s(key), v.clone()));
            }
        }
        let entry = Value::Map(entry);
        match list.iter_mut().find(|(n, _)| *n == name) {
            Some(slot) => slot.1 = entry,
            None => list.push((name, entry)),
        }
    }
    ITEMS.with(|i| i.borrow_mut().list = list);
    crate::player::refresh_inventories();
    Ok(count)
}

/// `ESX.AddItems(items)`.
pub async fn add_items(items: &Value) -> Result<(), String> {
    if !matches!(items, Value::Array(_) | Value::Map(_)) {
        return Ok(());
    }
    let mut rows_to_insert: Vec<(String, Value, Value, bool, bool)> = Vec::new();
    for item in lua::ipairs(items) {
        let name = get(item, "name");
        let Some(name_text) = name.and_then(str_of) else {
            println!(
                "^1[AddItems]^0 Invalid item name: {}",
                name.map(tostring).unwrap_or("nil".into())
            );
            continue;
        };
        if item_exists(name_text) {
            continue;
        }
        let label = get(item, "label").cloned().unwrap_or(Value::Nil);
        if str_of(&label).is_none() {
            println!("^1[AddItems]^0 Invalid label for item '{name_text}'");
            continue;
        }
        let weight = get(item, "weight").cloned().unwrap_or(Value::from(1));
        if Num::of(&weight).is_none() {
            println!("^1[AddItems]^0 Invalid weight for item '{name_text}'");
            continue;
        }
        let rare = match get(item, "rare") {
            None => false,
            Some(Value::Boolean(b)) => *b,
            Some(_) => {
                println!("^1[AddItems]^0 Invalid rare flag for item '{name_text}'");
                continue;
            }
        };
        let can_remove = !matches!(get(item, "canRemove"), Some(Value::Boolean(false)));
        rows_to_insert.push((name_text.to_string(), label, weight, rare, can_remove));
    }
    if rows_to_insert.is_empty() {
        return Ok(());
    }
    let parameters = Value::Array(
        rows_to_insert
            .iter()
            .map(|(n, l, w, r, c)| {
                Value::Array(vec![
                    s(n.as_str()),
                    l.clone(),
                    w.clone(),
                    Value::Boolean(*r),
                    Value::Boolean(*c),
                ])
            })
            .collect(),
    );
    let _ = db::call(
        "prepare",
        "INSERT IGNORE INTO `items` (`name`, `label`, `weight`, `rare`, `can_remove`) VALUES (?, ?, ?, ?, ?)",
        parameters,
    )
    .await?;
    ITEMS.with(|i| {
        let mut i = i.borrow_mut();
        for (n, l, w, r, c) in rows_to_insert {
            let entry = obj(vec![
                ("label", l),
                ("weight", w),
                ("rare", Value::Boolean(r)),
                ("canRemove", Value::Boolean(c)),
            ]);
            match i.list.iter_mut().find(|(name, _)| *name == n) {
                Some(slot) => slot.1 = entry,
                None => i.list.push((n, entry)),
            }
        }
    });
    crate::player::refresh_inventories();
    Ok(())
}

// --- usable items --------------------------------------------------------------------

pub fn is_usable(name: &str) -> bool {
    ITEMS.with(|i| i.borrow().usable.contains_key(name))
}

/// `ESX.RegisterUsableItem(item, cb)`.
pub fn register_usable(name: &str, callback: FuncRef) {
    ITEMS.with(|i| i.borrow_mut().usable.insert(name.to_string(), callback));
    crate::player::mark_usable(name);
}

/// `ESX.UseItem(source, item, ...)`.
pub fn use_item(source: &Value, name: &Value, rest: &[Value]) {
    let name_text = str_of(name).unwrap_or("").to_string();
    if !item_exists(&name_text) {
        println!(
            "[^3WARNING^7] Item ^5\"{}\"^7 was used but does not exist!",
            tostring(name)
        );
        return;
    }
    let callback = ITEMS.with(|i| i.borrow().usable.get(&name_text).cloned());
    if let Some(callback) = callback {
        let mut args = vec![source.clone(), name.clone()];
        args.extend_from_slice(rest);
        if let Err(e) = callback.invoke(&args) {
            let text = e.to_string();
            if text.is_empty() {
                println!("[^3WARNING^7] An error occured when using item ^5\"{name_text}\"^7! This was not caused by ESX.");
            } else {
                println!("{text}");
            }
        }
    }
}

/// `ESX.GetUsableItems()`.
pub fn usable_items() -> Value {
    ITEMS.with(|i| {
        table(
            i.borrow()
                .usable
                .keys()
                .map(|k| (s(k.as_str()), Value::Boolean(true)))
                .collect(),
        )
    })
}
