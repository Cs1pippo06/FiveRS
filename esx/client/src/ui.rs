// SPDX-License-Identifier: GPL-3.0-only
//! Notifications, context menus, the inventory notification, the optional
//! UI resources (client/modules/ui/*.lua except menu.lua) and the NUI
//! message chunks (client/modules/wrapper.lua).

use std::cell::RefCell;
use std::collections::HashMap;

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::{FuncRef, Value};

use crate::bridge::get_bridge;
use crate::lua::{self, get, obj, str_of, tostring, truthy};
use crate::secure::from_server;
use crate::util::{call_logged, call_wait, i32_of, xyz, R};

const ADDONS: [&str; 4] = ["esx_progressbar", "esx_notify", "esx_textui", "esx_context"];

thread_local! {
    /// `Core.AddonResourcesState`: which optional resources exist, as they
    /// were when the client started.
    static ADDON_STATE: RefCell<HashMap<&'static str, bool>> = RefCell::new(HashMap::new());
    /// The NUI messages that arrive in chunks, by id.
    static CHUNKS: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

/// `Core.IsResourceFound(resource)`.
fn resource_found(resource: &str) -> Result<(), String> {
    let found = ADDON_STATE.with(|s| s.borrow().get(resource).copied().unwrap_or(false));
    if found {
        Ok(())
    } else {
        Err(format!("Resource [^5{resource}^1] is Missing!"))
    }
}

/// `Core.IsResourceFound(resource) and exports[resource]:name(...)`.
pub async fn addon_call(resource: &str, name: &str, args: Vec<Value>) -> R {
    resource_found(resource)?;
    let f: FuncRef = exports::get_export(resource, name).map_err(|e| e.to_string())?;
    call_wait(&f, &args).await
}

/// `ESX.ShowNotification(message, type, length, title, position)`.
pub async fn show_notification(args: Vec<Value>) -> R {
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let kind = if truthy(&arg(1)) {
        arg(1)
    } else {
        lua::s("info")
    };
    let length = if truthy(&arg(2)) {
        arg(2)
    } else {
        Value::from(5000)
    };
    addon_call(
        "esx_notify",
        "Notify",
        vec![kind, length, arg(0), arg(3), arg(4)],
    )
    .await
}

/// `ESX.ShowAdvancedNotification(...)`.
pub fn show_advanced_notification(args: &[Value]) {
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let text = |v: Value| tostring(&v);
    natives::add_text_entry("esxAdvancedNotification", text(arg(2)));
    natives::begin_text_command_thefeed_post("esxAdvancedNotification");
    if truthy(&arg(7)) {
        natives::thefeed_set_next_post_background_color(i32_of(&arg(7)));
    }
    let dict = str_of(&arg(3)).unwrap_or("").to_string();
    natives::end_text_command_thefeed_post_messagetext(
        dict.as_str(),
        dict.as_str(),
        false,
        i32_of(&arg(4)),
        text(arg(0)),
        text(arg(1)),
    );
    let save = arg(6).is_nil() || truthy(&arg(6));
    natives::end_text_command_thefeed_post_ticker(truthy(&arg(5)), save);
}

/// `ESX.ShowHelpNotification(msg, thisFrame, beep, duration)`.
pub fn show_help_notification(args: &[Value]) {
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    natives::add_text_entry("esxHelpNotification", tostring(&arg(0)));
    if truthy(&arg(1)) {
        natives::display_help_text_this_frame("esxHelpNotification", false);
    } else {
        natives::begin_text_command_display_help("esxHelpNotification");
        let beep = arg(2).is_nil() || truthy(&arg(2));
        let duration = if truthy(&arg(3)) { i32_of(&arg(3)) } else { -1 };
        natives::end_text_command_display_help(0, false, beep, duration);
    }
}

/// `ESX.ShowFloatingHelpNotification(msg, coords)`.
pub fn show_floating_help_notification(args: &[Value]) {
    let msg = args.first().map(tostring).unwrap_or_default();
    let (x, y, z) = xyz(args.get(1).unwrap_or(&Value::Nil));
    natives::add_text_entry("esxFloatingHelpNotification", msg);
    natives::set_floating_help_text_world_position(1, x, y, z);
    natives::set_floating_help_text_style(1, 1, 2, -1, 3, 0);
    natives::begin_text_command_display_help("esxFloatingHelpNotification");
    natives::end_text_command_display_help(2, false, false, -1);
}

/// `ESX.DrawMissionText(msg, time)`.
pub fn draw_mission_text(args: &[Value]) {
    natives::clear_prints();
    natives::begin_text_command_print("STRING");
    natives::add_text_component_substring_player_name(
        args.first().map(tostring).unwrap_or_default(),
    );
    natives::end_text_command_print(args.get(1).map(i32_of).unwrap_or(0), true);
}

/// `stripHtml` of context.lua: the tags out, `&nbsp;` as a space, the
/// spaces joined and trimmed.
fn strip_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        match rest[start + 1..].find('>') {
            Some(end) => {
                out.push_str(&rest[..start]);
                rest = &rest[start + 1 + end + 1..];
            }
            None => break,
        }
    }
    out.push_str(rest);
    let out = out.replace("&nbsp;", " ");
    let mut joined = String::with_capacity(out.len());
    let mut in_space = false;
    for c in out.chars() {
        if matches!(c, ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r') {
            if !in_space {
                joined.push(' ');
            }
            in_space = true;
        } else {
            joined.push(c);
            in_space = false;
        }
    }
    joined.trim_matches(' ').to_string()
}

/// `sanitizeContextElements(elements)`.
pub fn sanitize_context(elements: Value) -> Value {
    let Value::Array(mut items) = elements else {
        if let Value::Map(_) = &elements {
            let mut elements = elements;
            for i in 1..=lua::len(&elements) {
                if let Value::Map(pairs) = &mut elements {
                    if let Some((_, element)) = pairs
                        .iter_mut()
                        .find(|(k, _)| lua::same_key(k, &Value::from(i as i64)))
                    {
                        sanitize_element(element);
                    }
                }
            }
            return elements;
        }
        return elements;
    };
    for element in items.iter_mut() {
        if element.is_nil() {
            break;
        }
        sanitize_element(element);
    }
    Value::Array(items)
}

fn sanitize_element(element: &mut Value) {
    if !matches!(element, Value::Map(_)) {
        return;
    }
    for key in ["title", "description", "label", "inputPlaceholder"] {
        if let Some(Value::String(s)) = get(element, key) {
            if let Some(text) = s.as_str() {
                let clean = strip_html(text);
                lua::set(element, key, lua::s(clean));
            }
        }
    }
}

/// `ESX.UI.ShowInventoryItemNotification(add, item, count)`.
pub fn show_inventory_item_notification(add: Value, item: Value, count: Value) {
    let message = obj(vec![
        ("action", lua::s("inventoryNotification")),
        ("add", add),
        ("item", item),
        ("count", count),
    ]);
    call_logged(
        &get_bridge().lib.nui_send,
        &(message,),
        "client/modules/ui/inventory.lua",
    );
}

pub fn register() {
    ADDON_STATE.with(|s| {
        let mut s = s.borrow_mut();
        for name in ADDONS {
            s.insert(
                name,
                natives::get_resource_state(name).as_deref() != Some("missing"),
            );
        }
    });

    events::on_net(
        "esx:showInventoryItemNotification",
        |add: Value, item: Value, count: Value| {
            if !from_server() {
                return;
            }
            if !matches!(add, Value::Boolean(_)) || str_of(&item).is_none() {
                return;
            }
            let count = lua::Num::parse(&count)
                .map(|n| n.value())
                .unwrap_or(Value::from(1));
            show_inventory_item_notification(add, item, count);
        },
    );

    events::on_net(
        "esx:showNotification",
        |a: Value, b: Value, c: Value, d: Value, e: Value| {
            spawn_now(async move {
                if let Err(err) = show_notification(vec![a, b, c, d, e]).await {
                    crate::util::script_error("client/modules/ui/notifications.lua", &err);
                }
            });
        },
    );
    events::on_net(
        "esx:showAdvancedNotification",
        |a: Value, b: Value, c: Value, d: Value, e: Value, f: Value, g: Value, h: Value| {
            show_advanced_notification(&[a, b, c, d, e, f, g, h]);
        },
    );
    events::on_net(
        "esx:showHelpNotification",
        |a: Value, b: Value, c: Value, d: Value| {
            show_help_notification(&[a, b, c, d]);
        },
    );

    // client/modules/wrapper.lua: NUI messages too big for one callback.
    natives::register_nui_callback_type("__chunk");
    events::on("__cfx_nui:__chunk", |data: Value, cb: Value| {
        let id = get(&data, "id").map(tostring).unwrap_or_default();
        let chunk = get(&data, "chunk").map(tostring).unwrap_or_default();
        let finished = CHUNKS.with(|c| {
            let mut c = c.borrow_mut();
            let text = c.entry(id.clone()).or_default();
            text.push_str(&chunk);
            if get(&data, "end").is_some_and(truthy) {
                c.remove(&id)
            } else {
                None
            }
        });
        if let Some(text) = finished {
            let message = crate::json::decode(&text).unwrap_or(Value::Nil);
            let kind = get(&data, "__type").map(tostring).unwrap_or_default();
            let _ = events::trigger_event(
                &format!("{}:message:{kind}", crate::resource()),
                &(message,),
            );
        }
        if let Some(cb) = lua::func(&cb) {
            let _ = cb.invoke(&("",));
        }
    });
}

/// `ESX.TextUI(...)`, `ESX.HideUI()`, the progress bar and the context
/// menus: calls of the optional resources.
pub fn addon_function(name: &str) -> Option<(&'static str, &'static str, bool)> {
    Some(match name {
        "Progressbar" => ("esx_progressbar", "Progressbar", false),
        "CancelProgressbar" => ("esx_progressbar", "CancelProgressbar", false),
        "TextUI" => ("esx_textui", "TextUI", false),
        "HideUI" => ("esx_textui", "HideUI", false),
        "OpenContext" => ("esx_context", "Open", true),
        "PreviewContext" => ("esx_context", "Preview", false),
        "CloseContext" => ("esx_context", "Close", false),
        "RefreshContext" => ("esx_context", "Refresh", true),
        _ => return None,
    })
}

/// The arguments of a context call, its elements sanitized: the elements
/// are the second argument of Open and the first of Refresh.
pub fn context_args(name: &str, mut args: Vec<Value>) -> Vec<Value> {
    let index = if name == "OpenContext" { 1 } else { 0 };
    if let Some(elements) = args.get_mut(index) {
        let value = std::mem::replace(elements, Value::Nil);
        *elements = sanitize_context(value);
    }
    args
}
