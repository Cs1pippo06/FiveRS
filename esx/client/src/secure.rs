// SPDX-License-Identifier: GPL-3.0-only
//! `ESX.SecureNetEvent` (client/modules/core/events.lua): network events
//! that a local `TriggerEvent` cannot fake, removed with the resource that
//! registered them.

use std::cell::RefCell;
use std::collections::HashMap;

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::{EventHandler, Source, Value};

use crate::lua;
use crate::util::script_error;

thread_local! {
    static EVENTS: RefCell<HashMap<String, Vec<EventHandler>>> = RefCell::new(HashMap::new());
}

/// Whether the event being handled came from the server: a local event has
/// no source.
pub fn from_server() -> bool {
    events::source() != Source::None
}

/// `ESX.SecureNetEvent(name, func)` for another resource: `func` is called
/// with the arguments of the event, from the server only.
pub fn register_for(name: &str, func: Value) {
    let invoker = natives::get_invoking_resource();
    let resource = match invoker.as_deref() {
        Some(r) if r != "unknown" => r.to_string(),
        _ => "es_extended".to_string(),
    };
    let Some(func) = lua::func(&func) else {
        return;
    };
    let event_name = name.to_string();
    let handler = events::on_net(
        name,
        move |a1: Value,
              a2: Value,
              a3: Value,
              a4: Value,
              a5: Value,
              a6: Value,
              a7: Value,
              a8: Value| {
            if !from_server() {
                return;
            }
            let mut args = vec![a1, a2, a3, a4, a5, a6, a7, a8];
            while args.last().is_some_and(Value::is_nil) {
                args.pop();
            }
            if let Err(e) = crate::util::call_all(&func, &args) {
                script_error(&format!("SecureNetEvent {event_name}"), &e);
            }
        },
    );
    EVENTS.with(|e| e.borrow_mut().entry(resource).or_default().push(handler));
}

pub fn register() {
    events::on("onResourceStop", |resource: String| {
        if let Some(list) = EVENTS.with(|e| e.borrow_mut().remove(&resource)) {
            for handler in list {
                handler.remove();
            }
        }
    });
}
