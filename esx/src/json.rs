// SPDX-License-Identifier: GPL-3.0-only
//! `json.encode` and `json.decode` as the Lua runtime gives them (rapidjson,
//! with empty tables written as arrays): ESX stores accounts, inventories,
//! positions and metadata in the database as JSON.

use fivers::Value;
use serde_json::{Map, Number, Value as Json};

use crate::lua::{self, Num};

/// `json.decode(text)`, or None for text that is not JSON.
pub fn decode(text: &str) -> Option<Value> {
    serde_json::from_str::<Json>(text).ok().map(from_json)
}

fn from_json(json: Json) -> Value {
    match json {
        Json::Null => Value::Nil,
        Json::Bool(b) => Value::Boolean(b),
        Json::Number(n) => match n.as_i64() {
            Some(i) => Value::from(i),
            None => Value::F64(n.as_f64().unwrap_or(0.0)),
        },
        Json::String(s) => lua::s(s),
        Json::Array(items) => Value::Array(items.into_iter().map(from_json).collect()),
        Json::Object(map) => {
            if map.is_empty() {
                return lua::empty();
            }
            Value::Map(
                map.into_iter()
                    .map(|(k, v)| (lua::s(k), from_json(v)))
                    .collect(),
            )
        }
    }
}

/// `json.encode(value)`.
pub fn encode(value: &Value) -> String {
    to_json(value).to_string()
}

fn to_json(value: &Value) -> Json {
    match value {
        Value::Nil => Json::Null,
        Value::Boolean(b) => Json::Bool(*b),
        Value::Integer(_) | Value::F32(_) | Value::F64(_) => match Num::of(value) {
            Some(Num::Int(i)) => Json::Number(i.into()),
            Some(Num::Float(f)) => Number::from_f64(f).map(Json::Number).unwrap_or(Json::Null),
            None => Json::Null,
        },
        Value::String(s) => Json::String(s.as_str().unwrap_or("").to_string()),
        Value::Binary(b) => Json::String(String::from_utf8_lossy(b).into_owned()),
        Value::Array(items) => Json::Array(items.iter().map(to_json).collect()),
        Value::Map(pairs) => {
            if pairs.is_empty() {
                return Json::Array(Vec::new());
            }
            let mut map = Map::new();
            for (k, v) in pairs {
                if v.is_nil() {
                    continue;
                }
                map.insert(lua::tostring(k), to_json(v));
            }
            Json::Object(map)
        }
        Value::Ext(20..=22, _) => {
            let parts = lua::vector(value).unwrap_or_default();
            Json::Array(
                parts
                    .into_iter()
                    .map(|c| {
                        Number::from_f64(c as f64)
                            .map(Json::Number)
                            .unwrap_or(Json::Null)
                    })
                    .collect(),
            )
        }
        Value::Ext(_, _) => Json::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let v = decode(r#"{"money":5,"bank":1.5,"list":[1,2],"empty":{}}"#).unwrap();
        assert_eq!(lua::get(&v, "money"), Some(&Value::from(5)));
        assert_eq!(lua::get(&v, "bank"), Some(&Value::F64(1.5)));
        assert_eq!(encode(&lua::empty()), "[]");
        assert_eq!(encode(&Value::F64(1.0)), "1.0");
        assert!(decode("not json").is_none());
    }
}
