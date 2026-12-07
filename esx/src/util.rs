// SPDX-License-Identifier: GPL-3.0-only
//! Small helpers of the server modules that Lua ESX writes inline: calling
//! xPlayer methods, the functions of the Lua part, positions, players near
//! a point and rate limits.

use std::cell::RefCell;
use std::collections::HashMap;

use fivers::natives::server as natives;
use fivers::prelude::*;
use fivers::{FuncRef, Value};
use serde::Serialize;

use crate::bridge::{get_bridge, translate};
use crate::lua::{self, get, s, Num};
use crate::player::{self, P};

pub type R = Result<Vec<Value>, String>;

/// An error that Lua reports as a script error, without stopping the server.
pub fn script_error(message: &str) {
    println!("^1SCRIPT ERROR: {message}^7");
}

/// `xPlayer.<name>(...)`, with an error reported as Lua reports it.
pub fn method(player: &P, name: &str, args: &[Value]) -> Vec<Value> {
    player::call_method(player, name, args).unwrap_or_else(|e| {
        script_error(&e);
        Vec::new()
    })
}

/// The first result of `xPlayer.<name>(...)`.
pub fn method1(player: &P, name: &str, args: &[Value]) -> Value {
    method(player, name, args)
        .into_iter()
        .next()
        .unwrap_or(Value::Nil)
}

/// `xPlayer.showNotification(message)`.
pub fn notify(player: &P, message: impl Into<String>) {
    method(player, "showNotification", &[s(message.into())]);
}

/// `TranslateCap(key, ...)`.
pub fn tr(key: &str, args: &[Value]) -> String {
    translate(key, args)
}

/// A function of the ESX table of the Lua part, such as `Math.GroupDigits`.
pub fn esx_fn(path: &[&str]) -> Option<FuncRef> {
    let bridge = get_bridge();
    let mut value = &bridge.esx;
    for key in path {
        value = get(value, key)?;
    }
    lua::func(value)
}

/// Calls a function of the ESX table of the Lua part and gives its results.
pub fn call_esx<A: Serialize + ?Sized>(path: &[&str], args: &A) -> R {
    let f = esx_fn(path).ok_or_else(|| format!("ESX.{} is missing", path.join(".")))?;
    let packed = fivers::msgpack::pack_args(args).map_err(|e| e.to_string())?;
    let result = f.call_raw(&packed).map_err(|e| e.to_string())?;
    if result.is_empty() || result == [0xC0] {
        return Ok(Vec::new());
    }
    fivers::msgpack::unpack(&result).map_err(|e| e.to_string())
}

/// `ESX.Math.GroupDigits(value)`.
pub fn group_digits(value: &Value) -> Value {
    call_esx(&["Math", "GroupDigits"], &(value,))
        .ok()
        .and_then(|v| v.into_iter().next())
        .unwrap_or_else(|| s(lua::tostring(value)))
}

/// `source` as a player id, for a number with no fraction.
pub fn source_of(value: &Value) -> Option<i64> {
    Num::of(value)
        .filter(|n| n.f().fract() == 0.0)
        .map(|n| n.f() as i64)
}

/// `tonumber(value)` as an integer player id.
pub fn player_id_of(value: &Value) -> Option<i64> {
    Num::parse(value).and_then(|n| source_of(&n.value()))
}

/// x, y and z of a vector or of a table with x, y and z.
pub fn xyz(value: &Value) -> Option<[f64; 3]> {
    if let Some(v) = lua::vector(value) {
        return (v.len() >= 3).then(|| [v[0] as f64, v[1] as f64, v[2] as f64]);
    }
    let n = |k: &str| get(value, k).and_then(Num::parse).map(Num::f);
    Some([n("x")?, n("y")?, n("z")?])
}

pub fn entity_xyz(entity: i32) -> [f64; 3] {
    let c = natives::get_entity_coords(entity);
    [c.x as f64, c.y as f64, c.z as f64]
}

/// `#(a - b)`.
pub fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let (x, y, z) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    (x * x + y * y + z * z).sqrt()
}

pub fn vector3(c: [f64; 3]) -> Value {
    lua::vector3(c[0], c[1], c[2])
}

/// The ids of the players, as `GetPlayers()` gives them.
pub fn player_ids() -> Vec<i32> {
    (0..natives::get_num_player_indices())
        .filter_map(natives::get_player_from_index)
        .filter_map(|id| id.parse().ok())
        .collect()
}

/// The players within `range` of a point, in a routing bucket or in any:
/// `xLib.onesync.getPlayersInArea`.
pub fn players_in_area(center: [f64; 3], range: f64, bucket: Option<i32>) -> Vec<i32> {
    player_ids()
        .into_iter()
        .filter(|&id| {
            let ped = natives::get_player_ped(id.to_string());
            ped != 0
                && bucket.is_none_or(|b| natives::get_player_routing_bucket(id.to_string()) == b)
                && distance(center, entity_xyz(ped)) <= range
        })
        .collect()
}

/// `xLib.triggerClientEvent(name, targets, ...)`.
pub fn trigger_clients<A: Serialize + ?Sized>(name: &str, targets: &[i32], args: &A) {
    for &target in targets {
        let _ = events::trigger_client_event(name, target, args);
    }
}

/// `GetPlayerName(id)`.
pub fn player_name(id: i64) -> String {
    natives::get_player_name(id.to_string()).unwrap_or_default()
}

// --- rate limits (xLib.rateLimiter) -----------------------------------------------------

struct Bucket {
    tokens: f64,
    updated: i64,
    last_used: i64,
}

/// A token bucket per player, as `xLib.rateLimiter(options)`.
pub struct RateLimiter {
    capacity: f64,
    refill: f64,
    interval: f64,
    stale: i64,
    last_prune: i64,
    buckets: HashMap<String, Bucket>,
}

const MAX_BUCKETS: usize = 4096;

impl RateLimiter {
    pub fn new(capacity: f64, refill: f64, interval: i64) -> Self {
        let stale = 60_000.max(((capacity / refill) * interval as f64 * 4.0).ceil() as i64);
        RateLimiter {
            capacity,
            refill,
            interval: interval as f64,
            stale,
            last_prune: 0,
            buckets: HashMap::new(),
        }
    }

    fn refill_bucket(&self, bucket: &mut Bucket, now: i64) {
        let elapsed = now - bucket.updated;
        if elapsed > 0 {
            bucket.tokens = self
                .capacity
                .min(bucket.tokens + (elapsed as f64 / self.interval) * self.refill);
            bucket.updated = now;
        }
    }

    fn prune(&mut self, now: i64, force: bool) {
        if !force && now - self.last_prune < self.stale && self.buckets.len() < MAX_BUCKETS {
            return;
        }
        self.last_prune = now;
        let (capacity, refill, interval, stale) =
            (self.capacity, self.refill, self.interval, self.stale);
        self.buckets.retain(|_, b| {
            let elapsed = now - b.updated;
            if elapsed > 0 {
                b.tokens = capacity.min(b.tokens + (elapsed as f64 / interval) * refill);
                b.updated = now;
            }
            !(b.tokens >= capacity && now - b.last_used >= stale)
        });
        if self.buckets.len() >= MAX_BUCKETS {
            let mut keys: Vec<(String, i64)> = self
                .buckets
                .iter()
                .map(|(k, b)| (k.clone(), b.last_used))
                .collect();
            keys.sort_by_key(|(_, used)| *used);
            for (key, _) in keys {
                if self.buckets.len() < MAX_BUCKETS {
                    break;
                }
                self.buckets.remove(&key);
            }
        }
    }

    /// `limiter:consume(key)`.
    pub fn consume(&mut self, key: i64) -> bool {
        let now = fivers::now();
        self.prune(now, false);
        let key = key.to_string();
        if !self.buckets.contains_key(&key) {
            if self.buckets.len() >= MAX_BUCKETS {
                self.prune(now, true);
            }
            if self.buckets.len() >= MAX_BUCKETS {
                return false;
            }
            self.buckets.insert(
                key.clone(),
                Bucket {
                    tokens: self.capacity,
                    updated: now,
                    last_used: now,
                },
            );
        }
        let mut bucket = self.buckets.remove(&key).expect("bucket");
        self.refill_bucket(&mut bucket, now);
        let ok = bucket.tokens >= 1.0;
        if ok {
            bucket.tokens -= 1.0;
            bucket.updated = now;
        }
        bucket.last_used = now;
        self.buckets.insert(key, bucket);
        ok
    }

    pub fn reset(&mut self, key: i64) {
        self.buckets.remove(&key.to_string());
    }
}

thread_local! {
    static LIMITERS: RefCell<HashMap<&'static str, RateLimiter>> = RefCell::new(HashMap::new());
}

/// Adds a named limiter; each one forgets a player who leaves.
pub fn add_limiter(name: &'static str, capacity: f64, refill: f64, interval: i64) {
    LIMITERS.with(|l| {
        l.borrow_mut()
            .insert(name, RateLimiter::new(capacity, refill, interval))
    });
}

/// `limiter:consume(playerId)` of the named limiter.
pub fn consume_rate(name: &str, player: i64) -> bool {
    LIMITERS.with(|l| {
        l.borrow_mut()
            .get_mut(name)
            .is_some_and(|limiter| limiter.consume(player))
    })
}

pub fn register_limiter_reset() {
    events::on("playerDropped", || {
        if let Some(id) = events::source().player() {
            LIMITERS.with(|l| {
                for limiter in l.borrow_mut().values_mut() {
                    limiter.reset(id as i64);
                }
            });
        }
    });
}
