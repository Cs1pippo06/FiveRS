// SPDX-License-Identifier: GPL-3.0-only
//! The phone of npwd, enabled when the player has the item `phone`
//! (client/modules/npwd.lua).

use std::cell::Cell;

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::Value;

use crate::data;
use crate::lua::{self, get, str_of, Num};
use crate::secure::from_server;

thread_local! {
    static NPWD: Cell<bool> = const { Cell::new(false) };
}

fn npwd_started() -> bool {
    natives::get_resource_state("npwd").is_some_and(|s| s.contains("start"))
}

fn call(name: &str, value: bool) {
    let _ = exports::call_export::<_, Value>("npwd", name, &(value,));
}

fn check_phone() {
    if !NPWD.with(Cell::get) {
        return;
    }
    let phone = data::search_inventory(&lua::s("phone"), false);
    let count = get(&phone, "count")
        .and_then(Num::of)
        .map(|n| n.f())
        .unwrap_or(0.0);
    call("setPhoneDisabled", count <= 0.0);
}

pub fn register() {
    NPWD.with(|n| n.set(npwd_started()));

    events::on_net("esx:playerLoaded", check_phone);

    events::on("onClientResourceStart", |resource: String| {
        if resource != "npwd" {
            return;
        }
        NPWD.with(|n| n.set(npwd_started()));
        if data::is_loaded() {
            check_phone();
        }
    });

    events::on("onClientResourceStop", |resource: String| {
        if resource == "npwd" {
            NPWD.with(|n| n.set(false));
        }
    });

    events::on_net("esx:onPlayerLogout", || {
        if !from_server() || !NPWD.with(Cell::get) {
            return;
        }
        call("setPhoneVisible", false);
        call("setPhoneDisabled", true);
    });

    events::on_net("esx:removeInventoryItem", |item: Value, count: Value| {
        if !from_server() || !NPWD.with(Cell::get) {
            return;
        }
        if str_of(&item) == Some("phone") && Num::of(&count).is_some_and(|n| n.f() == 0.0) {
            call("setPhoneDisabled", true);
        }
    });

    events::on_net("esx:addInventoryItem", |item: Value| {
        if !from_server() || !NPWD.with(Cell::get) || str_of(&item) != Some("phone") {
            return;
        }
        call("setPhoneDisabled", false);
    });
}
