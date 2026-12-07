// SPDX-License-Identifier: GPL-3.0-only
//! Helpers shared by the client modules: arguments as Lua sees them,
//! function results, coordinates, and the values of Lua comparisons.

use fivers::handler::IntoReturn;
use fivers::refs::CallbackHold;
use fivers::{msgpack, Callback, FuncRef, Value};

use crate::lua::{self, get, Num};

/// Several results of a function, as Lua returns them.
pub struct Multi(pub Vec<Value>);

impl IntoReturn for Multi {
    fn into_return(self) -> Result<Vec<u8>, String> {
        msgpack::pack(&self.0).map_err(|e| e.to_string())
    }
}

pub type R = Result<Vec<Value>, String>;

pub fn arg(args: &[Value], i: usize) -> &Value {
    args.get(i).unwrap_or(&Value::Nil)
}

pub fn one(v: Value) -> R {
    Ok(vec![v])
}

/// Calls a function and gives all of its results.
pub fn call_all<A: serde::Serialize + ?Sized>(f: &FuncRef, args: &A) -> R {
    let packed = msgpack::pack_args(args).map_err(|e| e.to_string())?;
    let result = f.call_raw(&packed).map_err(|e| e.to_string())?;
    if result.is_empty() || result == [0xC0] {
        return Ok(vec![]);
    }
    msgpack::unpack(&result).map_err(|e| e.to_string())
}

/// Calls a function for its effect, and prints its error as Lua prints the
/// error of a thread.
pub fn call_logged<A: serde::Serialize + ?Sized>(f: &FuncRef, args: &A, what: &str) {
    if let Err(e) = call_all(f, args) {
        script_error(what, &e);
    }
}

/// Calls a function that may wait (a Lua function that yields), and gives
/// all of its results once it returns.
pub async fn call_wait<A: serde::Serialize + ?Sized>(f: &FuncRef, args: &A) -> R {
    f.call_async_all(args).await.map_err(|e| e.to_string())
}

pub fn script_error(what: &str, message: &str) {
    println!("^1SCRIPT ERROR: @es_extended/{what}: {message}^7");
}

/// A function of the shared object, from a function of the arguments.
pub type Sync = fn(&[Value]) -> R;

pub fn sync_callback(f: Sync) -> CallbackHold {
    Callback::raw(move |args| {
        let values: Vec<Value> = msgpack::unpack(args).map_err(|e| e.to_string())?;
        msgpack::pack(&f(&values)?).map_err(|e| e.to_string())
    })
    .hold()
}

/// A number of a value, as Lua passes it to a native: nil and others are 0.
pub fn f32_of(value: &Value) -> f32 {
    Num::of(value).map(|n| n.f() as f32).unwrap_or(0.0)
}

pub fn i32_of(value: &Value) -> i32 {
    Num::of(value).map(|n| n.f() as i32).unwrap_or(0)
}

/// `t.x, t.y, t.z` of a table or a vector.
pub fn xyz(value: &Value) -> (f32, f32, f32) {
    if let Some(v) = lua::vector(value) {
        return (
            v.first().copied().unwrap_or(0.0),
            v.get(1).copied().unwrap_or(0.0),
            v.get(2).copied().unwrap_or(0.0),
        );
    }
    let c = |k| get(value, k).map(f32_of).unwrap_or(0.0);
    (c("x"), c("y"), c("z"))
}

/// `t.heading` of a table (a vector has none: 0, as nil to a native).
pub fn heading_of(value: &Value) -> f32 {
    get(value, "heading").map(f32_of).unwrap_or(0.0)
}

/// Whether two values are equal for `==` of Lua. Tables and functions are
/// equal only to themselves, which a copy never is.
pub fn lua_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Nil, Value::Nil) => true,
        (Value::Boolean(x), Value::Boolean(y)) => x == y,
        (Value::String(x), Value::String(y)) => x.as_bytes() == y.as_bytes(),
        (Value::Ext(t, x), Value::Ext(u, y)) => t == u && x == y && !matches!(t, 10 | 11),
        _ => match (Num::of(a), Num::of(b)) {
            (Some(x), Some(y)) => x.eq(y),
            _ => false,
        },
    }
}

/// `type(v) == "table"`.
pub fn is_table(value: &Value) -> bool {
    matches!(value, Value::Map(_) | Value::Array(_))
}

/// `ESX.Math.Round(value, decimals)` of the shared functions.
pub fn round_to(value: f64, decimals: i32) -> Value {
    let power = 10f64.powi(decimals);
    Value::F64((value * power + 0.5).floor() / power)
}
