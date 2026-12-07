// SPDX-License-Identifier: GPL-3.0-only
//! Test players without a client, for the benchmark (feature `bench`): ids
//! from 10000 have a name and an identifier, and three exports let a
//! benchmark resource make them join, save and leave. The same shim is in
//! the Lua es_extended that the benchmark measures against.

use fivers::prelude::*;
use fivers::Value;

use crate::{player, session};

const FIRST: i64 = 10000;

fn is_bench(id: i64) -> bool {
    (FIRST..FIRST + 100000).contains(&id)
}

pub fn player_name(id: i64) -> Option<String> {
    is_bench(id).then(|| format!("bench{id}"))
}

pub fn identifier(id: i64, kind: &str) -> Option<String> {
    is_bench(id).then(|| format!("{kind}:bench{id}"))
}

fn id_of(value: &Value) -> i64 {
    crate::lua::Num::parse(value)
        .map(|n| n.f() as i64)
        .unwrap_or(-1)
}

pub fn register() {
    exports::export_async("BenchJoin", |id: Value| async move {
        let id = id_of(&id);
        session::on_player_joined(id, None).await?;
        match player::get_player(id) {
            Some(p) => {
                p.borrow_mut().spawned = true;
                Ok(true)
            }
            None => Ok::<_, String>(false),
        }
    });
    exports::export_async("BenchDrop", |id: Value| async move {
        let id = id_of(&id);
        session::on_player_dropped(id, crate::lua::s("bench"), None).await;
        player::get_player(id).is_none()
    });
    exports::export_async("BenchSaveAll", || async {
        let (signal, slot) = crate::db::pending();
        session::save_players(Some(Box::new(move |ok| {
            crate::db::resolve(&slot, Ok(Value::Boolean(ok)));
        })));
        signal
            .await
            .map(|v| v == Value::Boolean(true))
            .unwrap_or(false)
    });
}
