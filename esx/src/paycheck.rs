// SPDX-License-Identifier: GPL-3.0-only
//! The paycheck (server/modules/paycheck.lua): each `Config.PaycheckInterval`
//! the players get the salary of their grade, from the society account of
//! their job when `Config.EnableSocietyPayouts` is on.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use fivers::prelude::*;
use fivers::{Callback, Value};

use crate::bridge::{config_bool, config_get};
use crate::logging::{discord_log_fields, field};
use crate::lua::{self, get, s, str_of, tostring, truthy, Num};
use crate::player::{self, P};
use crate::util::{method, script_error, tr};

fn config_int(key: &str, default: f64, min: f64) -> f64 {
    let value = Num::parse(&config_get(key)).map(Num::f).unwrap_or(default);
    value.floor().max(min)
}

/// A local event whose handler answers with a callback, at once.
fn ask(event: &str, name: &Value) -> Value {
    let result = Rc::new(RefCell::new(Value::Nil));
    let slot = result.clone();
    let cb = Callback::new(move |value: Value| {
        *slot.borrow_mut() = value;
    });
    let _ = events::trigger_event(event, &(name, &cb));
    let value = result.borrow().clone();
    value
}

struct Society {
    account_name: Value,
    account: Value,
    available: f64,
    pending: f64,
}

fn money(account: &Value) -> f64 {
    get(account, "money")
        .and_then(Num::of)
        .map(Num::f)
        .unwrap_or(0.0)
}

fn societies(players: &[P]) -> HashMap<String, Option<Society>> {
    let mut accounts = HashMap::new();
    if !config_bool("EnableSocietyPayouts") {
        return accounts;
    }
    for p in players {
        let job = player::job_name(p);
        if job.is_empty() || accounts.contains_key(&job) {
            continue;
        }
        let society = ask("esx_society:getSociety", &s(job.as_str()));
        let entry = if truthy(&society) {
            let account_name = get(&society, "account").cloned().unwrap_or(Value::Nil);
            let account = ask("esx_addonaccount:getSharedAccount", &account_name);
            Some(Society {
                available: if truthy(&account) {
                    money(&account)
                } else {
                    0.0
                },
                account_name,
                account,
                pending: 0.0,
            })
        } else {
            None
        };
        accounts.insert(job, entry);
    }
    accounts
}

fn flush(accounts: &mut HashMap<String, Option<Society>>) {
    for entry in accounts.values_mut().flatten() {
        if !truthy(&entry.account) {
            continue;
        }
        if entry.pending > 0.0 {
            match get(&entry.account, "removeMoney").and_then(lua::func) {
                Some(f) => {
                    if let Err(e) = f.invoke(&(Num::Float(entry.pending).value(),)) {
                        script_error(&e.to_string());
                    }
                }
                None => script_error("attempt to call a nil value (field 'removeMoney')"),
            }
            entry.pending = 0.0;
        }
        let account = ask("esx_addonaccount:getSharedAccount", &entry.account_name);
        if truthy(&account) {
            entry.available = money(&account);
            entry.account = account;
        }
    }
}

fn log(title: &str, p: &P, salary: &Value) {
    if !config_bool("LogPaycheck") {
        return;
    }
    let (name, source) = {
        let x = p.borrow();
        (x.name.clone(), Value::from(x.source))
    };
    discord_log_fields(
        &s("Paycheck"),
        &s(title),
        &s("green"),
        &Value::Array(vec![
            field("Player", name),
            field("ID", source),
            field("Amount", salary.clone()),
        ]),
    );
}

fn notify(source: i64, bank: &str, subtitle: &str, message: String, icon: i64) {
    let _ = events::trigger_client_event(
        "esx:showAdvancedNotification",
        source as i32,
        &(bank, subtitle, message, "CHAR_BANK_MAZE", icon),
    );
}

fn pay(p: &P, accounts: &mut HashMap<String, Option<Society>>, bank: &str, received: &str) {
    let source = p.borrow().source;
    if !player::get_player(source).is_some_and(|now| Rc::ptr_eq(&now, p)) {
        return;
    }
    let job = p.borrow().job.clone();
    let field_of = |k: &str| get(&job, k).cloned().unwrap_or(Value::Nil);
    let grade = field_of("grade_name");
    let unemployed = str_of(&grade) == Some("unemployed");
    let base = field_of("grade_salary");
    let salary = if unemployed || truthy(&field_of("onDuty")) {
        base
    } else {
        let multiplier = Num::of(&config_get("OffDutyPaycheckMultiplier"))
            .map(Num::f)
            .unwrap_or(0.0);
        let value = Num::of(&base).map(Num::f).unwrap_or(0.0) * multiplier;
        lua::round(Num::Float(value)).value()
    };
    let amount = Num::of(&salary).map(Num::f).unwrap_or(0.0);
    if !truthy(&p.borrow().paycheck_enabled) || amount <= 0.0 {
        return;
    }
    if unemployed {
        method(
            p,
            "addAccountMoney",
            &[s("bank"), salary.clone(), s("Welfare Check")],
        );
        notify(
            source,
            bank,
            received,
            tr("received_help", std::slice::from_ref(&salary)),
            9,
        );
        return log("Paycheck - Unemployment Benefits", p, &salary);
    }
    let label = tostring(&field_of("label"));
    if config_bool("EnableSocietyPayouts") {
        let name = tostring(&field_of("name"));
        if let Some(Some(entry)) = accounts.get_mut(&name) {
            if truthy(&entry.account) && entry.available >= amount {
                entry.available -= amount;
                entry.pending += amount;
                method(
                    p,
                    "addAccountMoney",
                    &[s("bank"), salary.clone(), s("Paycheck")],
                );
                notify(
                    source,
                    bank,
                    received,
                    tr("received_salary", std::slice::from_ref(&salary)),
                    9,
                );
                log(&format!("Paycheck - {label}"), p, &salary);
            } else {
                notify(source, bank, "", tr("company_nomoney", &[]), 1);
            }
            return;
        }
        method(
            p,
            "addAccountMoney",
            &[s("bank"), salary.clone(), s("Paycheck")],
        );
        notify(
            source,
            bank,
            received,
            tr("received_salary", std::slice::from_ref(&salary)),
            9,
        );
        return log(&format!("Paycheck - {label}"), p, &salary);
    }
    method(
        p,
        "addAccountMoney",
        &[s("bank"), salary.clone(), s("Paycheck")],
    );
    notify(
        source,
        bank,
        received,
        tr("received_salary", std::slice::from_ref(&salary)),
        9,
    );
    log("Paycheck - Generic", p, &salary);
}

/// `StartPayCheck()`.
pub fn start() {
    spawn(async {
        loop {
            let interval = Num::of(&config_get("PaycheckInterval"))
                .map(|n| n.f().max(0.0) as u32)
                .unwrap_or(0);
            wait(interval).await;
            let jitter = config_int("PaycheckJitter", 0.0, 0.0) as u32;
            if jitter > 0 {
                wait(lua::random(1, jitter)).await;
            }
            let players = player::all();
            let mut accounts = societies(&players);
            let batch = config_int("PaycheckBatchSize", 100.0, 1.0) as usize;
            let delay = config_int("PaycheckBatchDelay", 250.0, 0.0) as u32;
            let bank = tr("bank", &[]);
            let received = tr("received_paycheck", &[]);
            for (i, p) in players.iter().enumerate() {
                pay(p, &mut accounts, &bank, &received);
                if (i + 1) % batch == 0 {
                    flush(&mut accounts);
                    wait(delay).await;
                }
            }
            flush(&mut accounts);
        }
    });
}
