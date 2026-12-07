// SPDX-License-Identifier: GPL-3.0-only
//! `ESX.UI.Menu` (client/modules/ui/menu.lua): the menu types that menu
//! resources register, and the menus that are open.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use fivers::natives::client as natives;
use fivers::prelude::*;
use fivers::refs::CallbackHold;
use fivers::{Callback, FuncRef, Value};

use crate::lua::{self, obj, s, tostring};
use crate::util::{call_all, lua_eq, script_error, R};

const FILE: &str = "client/modules/ui/menu.lua";

struct MenuType {
    open: Value,
    close: Value,
}

pub struct Menu {
    id: u64,
    kind: Value,
    namespace: Value,
    resource_name: String,
    name: Value,
    data: RefCell<Value>,
    submit: Value,
    cancel: Value,
    change: Value,
    on_close: Value,
    /// The reference strings of the methods, by name.
    methods: RefCell<Vec<(&'static str, String)>>,
}

type M = Rc<Menu>;

thread_local! {
    static TYPES: RefCell<Vec<(Value, MenuType)>> = const { RefCell::new(Vec::new()) };
    /// `ESX.UI.Menu.Opened`: a slot set to nil stays, as in the Lua table.
    static OPENED: RefCell<Vec<Option<M>>> = const { RefCell::new(Vec::new()) };
    /// The methods of the open menus, kept while the menu is open; other
    /// resources keep them longer by holding their references.
    static HOLDS: RefCell<HashMap<u64, Vec<CallbackHold>>> = RefCell::new(HashMap::new());
    static NEXT_ID: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn type_fn(kind: &Value, which: &str) -> Result<FuncRef, String> {
    TYPES
        .with(|t| {
            t.borrow()
                .iter()
                .find(|(k, _)| lua_eq(k, kind))
                .and_then(|(_, m)| lua::func(if which == "open" { &m.open } else { &m.close }))
        })
        .ok_or_else(|| "attempt to index a nil value (field '?')".to_string())
}

fn same(m: &Menu, kind: &Value, namespace: &Value, name: &Value) -> bool {
    lua_eq(&m.kind, kind) && lua_eq(&m.namespace, namespace) && lua_eq(&m.name, name)
}

fn opened() -> Vec<Option<M>> {
    OPENED.with(|o| o.borrow().clone())
}

fn clear_slot(i: usize) {
    let removed = OPENED.with(|o| o.borrow_mut().get_mut(i).and_then(Option::take));
    if let Some(menu) = removed {
        let still_open = OPENED.with(|o| o.borrow().iter().flatten().any(|m| m.id == menu.id));
        if !still_open {
            HOLDS.with(|h| h.borrow_mut().remove(&menu.id));
        }
    }
}

/// The menu as other resources receive it: its fields and its methods.
pub fn menu_value(menu: &Menu) -> Value {
    let mut pairs = vec![
        (s("type"), menu.kind.clone()),
        (s("namespace"), menu.namespace.clone()),
        (s("resourceName"), s(menu.resource_name.as_str())),
        (s("name"), menu.name.clone()),
        (s("data"), menu.data.borrow().clone()),
        (s("submit"), menu.submit.clone()),
        (s("cancel"), menu.cancel.clone()),
        (s("change"), menu.change.clone()),
    ];
    for (name, ref_string) in menu.methods.borrow().iter() {
        pairs.push((s(*name), lua::func_value(ref_string)));
    }
    Value::Map(pairs.into_iter().filter(|(_, v)| !v.is_nil()).collect())
}

/// `menu.close()`.
fn close_menu(menu: &M) -> Result<(), String> {
    let close = type_fn(&menu.kind, "close")?;
    call_all(&close, &(menu.namespace.clone(), menu.name.clone()))?;
    for (i, slot) in opened().iter().enumerate() {
        if slot
            .as_ref()
            .is_some_and(|m| same(m, &menu.kind, &menu.namespace, &menu.name))
        {
            clear_slot(i);
        }
    }
    if let Some(f) = lua::func(&menu.on_close) {
        call_all(&f, &())?;
    }
    Ok(())
}

fn elements_mut<T>(menu: &Menu, f: impl FnOnce(&mut Vec<Value>) -> T) -> Option<T> {
    let mut data = menu.data.borrow_mut();
    match lua::get_mut(&mut data, "elements") {
        Some(Value::Array(items)) => Some(f(items)),
        _ => None,
    }
}

fn method(menu: &M, name: &'static str) -> Callback {
    let menu = menu.clone();
    match name {
        "close" => Callback::raw(move |_| {
            close_menu(&menu)?;
            Ok(vec![0x90])
        }),
        "update" => Callback::new(move |query: Value, new_data: Value| {
            elements_mut(&menu, |items| {
                for element in items.iter_mut() {
                    let matched = lua::pairs(&query)
                        .into_iter()
                        .all(|(k, v)| lua::get_key(element, &k).is_some_and(|e| lua_eq(e, v)));
                    if matched {
                        for (k, v) in lua::pairs(&new_data) {
                            lua::set(element, &tostring(&k), v.clone());
                        }
                    }
                }
            });
        }),
        "refresh" => Callback::raw(move |_| {
            let open = type_fn(&menu.kind, "open")?;
            let data = menu.data.borrow().clone();
            call_all(&open, &(menu.namespace.clone(), menu.name.clone(), data))?;
            Ok(vec![0x90])
        }),
        "setElement" => Callback::new(move |i: Value, key: Value, val: Value| {
            let index = lua::Num::of(&i).map(|n| n.f() as usize).unwrap_or(0);
            elements_mut(&menu, |items| {
                if let Some(element) = index.checked_sub(1).and_then(|i| items.get_mut(i)) {
                    lua::set(element, &tostring(&key), val);
                }
            });
        }),
        "setElements" => Callback::new(move |elements: Value| {
            lua::set(&mut menu.data.borrow_mut(), "elements", elements);
        }),
        "setTitle" => Callback::new(move |title: Value| {
            lua::set(&mut menu.data.borrow_mut(), "title", title);
        }),
        _ => Callback::new(move |query: Value| {
            // removeElement: the bound of the loop is taken once, and the
            // element after a removed one is skipped, as in the original.
            elements_mut(&menu, |items| {
                let count = items.len();
                let mut i = 0;
                while i < count {
                    for (k, v) in lua::pairs(&query) {
                        if let Some(element) = items.get(i) {
                            if lua::get_key(element, &k).is_some_and(|e| lua_eq(e, v)) {
                                items.remove(i);
                                break;
                            }
                        }
                    }
                    i += 1;
                }
            });
        }),
    }
}

/// `ESX.UI.Menu.Open(type, namespace, name, data, submit, cancel, change, close)`.
pub fn open(args: &[Value]) -> R {
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let id = NEXT_ID.with(|n| {
        n.set(n.get() + 1);
        n.get()
    });
    let menu = Rc::new(Menu {
        id,
        kind: arg(0),
        namespace: arg(1),
        resource_name: natives::get_invoking_resource().unwrap_or_else(|| "Unknown".to_string()),
        name: arg(2),
        data: RefCell::new(arg(3)),
        submit: arg(4),
        cancel: arg(5),
        change: arg(6),
        on_close: arg(7),
        methods: RefCell::new(Vec::new()),
    });
    let mut holds = Vec::new();
    for name in [
        "close",
        "update",
        "refresh",
        "setElement",
        "setElements",
        "setTitle",
        "removeElement",
    ] {
        let cb = method(&menu, name);
        menu.methods
            .borrow_mut()
            .push((name, cb.ref_string().to_string()));
        holds.push(cb.hold());
    }
    HOLDS.with(|h| h.borrow_mut().insert(id, holds));
    OPENED.with(|o| {
        let mut o = o.borrow_mut();
        while o.last().is_some_and(Option::is_none) {
            o.pop();
        }
        o.push(Some(menu.clone()));
    });
    let open = type_fn(&menu.kind, "open")?;
    call_all(&open, &(arg(1), arg(2), arg(3)))?;
    Ok(vec![menu_value(&menu)])
}

/// `ESX.UI.Menu.Close` and `CloseAll`: `filter` None closes every menu.
fn close_where(filter: Option<(&Value, &Value, &Value)>, cancel: bool) -> R {
    for (i, slot) in opened().iter().enumerate() {
        let Some(menu) = slot else {
            continue;
        };
        if let Some((kind, namespace, name)) = filter {
            if !same(menu, kind, namespace, name) {
                continue;
            }
        }
        if !cancel {
            close_menu(menu)?;
        } else {
            let close = type_fn(&menu.kind, "close")?;
            call_all(&close, &(menu.namespace.clone(), menu.name.clone()))?;
            if let Some(f) = lua::func(&menu.cancel) {
                call_all(&f, &(menu.data.borrow().clone(), menu_value(menu)))?;
            }
        }
        clear_slot(i);
    }
    Ok(vec![])
}

pub fn close(args: &[Value]) -> R {
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let (kind, namespace, name) = (arg(0), arg(1), arg(2));
    close_where(Some((&kind, &namespace, &name)), lua::truthy(&arg(3)))
}

pub fn close_all(args: &[Value]) -> R {
    close_where(None, args.first().is_some_and(lua::truthy))
}

/// `ESX.UI.Menu.GetOpened(type, namespace, name)`.
pub fn get_opened(args: &[Value]) -> R {
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let found = opened()
        .into_iter()
        .flatten()
        .find(|m| same(m, &arg(0), &arg(1), &arg(2)));
    Ok(vec![found.map(|m| menu_value(&m)).unwrap_or(Value::Nil)])
}

/// `ESX.UI.Menu.Opened`, as a Lua table with its holes.
pub fn opened_value() -> Value {
    let list = opened();
    if list.iter().all(Option::is_some) {
        if list.is_empty() {
            return lua::empty();
        }
        return Value::Array(list.iter().flatten().map(|m| menu_value(m)).collect());
    }
    let pairs: Vec<(Value, Value)> = list
        .iter()
        .enumerate()
        .filter_map(|(i, m)| {
            m.as_ref()
                .map(|m| (Value::from(i as i64 + 1), menu_value(m)))
        })
        .collect();
    if pairs.is_empty() {
        lua::empty()
    } else {
        Value::Map(pairs)
    }
}

/// `ESX.UI.Menu.RegisteredTypes`.
pub fn types_value() -> Value {
    TYPES.with(|t| {
        let t = t.borrow();
        if t.is_empty() {
            return lua::empty();
        }
        Value::Map(
            t.iter()
                .map(|(k, m)| {
                    (
                        k.clone(),
                        obj(vec![("open", m.open.clone()), ("close", m.close.clone())]),
                    )
                })
                .collect(),
        )
    })
}

/// `ESX.UI.Menu.RegisterType(type, open, close)`.
pub fn register_type(args: &[Value]) -> R {
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let kind = arg(0);
    let entry = MenuType {
        open: arg(1),
        close: arg(2),
    };
    TYPES.with(|t| {
        let mut t = t.borrow_mut();
        match t.iter_mut().find(|(k, _)| lua_eq(k, &kind)) {
            Some(slot) => slot.1 = entry,
            None => t.push((kind, entry)),
        }
    });
    Ok(vec![])
}

pub fn register() {
    events::on("onResourceStop", |resource: String| {
        for (i, slot) in opened().iter().enumerate() {
            let Some(menu) = slot else {
                continue;
            };
            if menu.resource_name == resource
                || lua::str_of(&menu.namespace) == Some(resource.as_str())
            {
                if let Err(e) = close_menu(menu) {
                    script_error(FILE, &e);
                }
                clear_slot(i);
            }
        }
    });
}
