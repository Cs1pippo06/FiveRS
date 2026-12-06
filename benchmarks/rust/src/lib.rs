//! The FiveRS benchmarks, Rust side: the same operations as bench-lua and
//! bench-js, timed the same way, when bench-js gives it the turn.

use std::fmt::Write;
use std::hint::black_box;

use fivers::natives::server as natives;
use fivers::prelude::*;
use serde::{Deserialize, Serialize};

const RT: &str = "rust";
const SELF: &str = "bench-rust";
const START_TARGET: &str = "bench-start-rust";
/// Each operation runs for at least this long.
const TARGET_MS: i64 = 250;
/// Stops and starts of the restart target.
const RESTARTS: u32 = 20;

#[derive(Clone, Serialize, Deserialize)]
struct Nested {
    flag: bool,
    text: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Payload {
    name: String,
    list: Vec<i32>,
    nested: Nested,
    float: f64,
    int: i32,
}

fn payload() -> Payload {
    Payload {
        name: "bench".into(),
        list: vec![1, 2, 3],
        nested: Nested {
            flag: true,
            text: "x".into(),
        },
        float: 1.5,
        int: -7,
    }
}

struct Point {
    x: f64,
    y: f64,
    z: f64,
}

/// The same data in every runtime: a Park-Miller generator from seed 42.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = (self.0 * 16807) % 2_147_483_647;
        self.0
    }
}

fn data() -> (Vec<i64>, Vec<Point>) {
    let mut random = Random(42);
    let numbers = (0..1000)
        .map(|_| (random.next() % 100_000) as i64)
        .collect();
    let points = (0..500)
        .map(|_| Point {
            x: (random.next() % 10_000) as f64 / 10.0,
            y: (random.next() % 10_000) as f64 / 10.0,
            z: (random.next() % 1_000) as f64 / 10.0,
        })
        .collect();
    (numbers, points)
}

/// Nanoseconds per call of `f`: it runs in batches that grow until the
/// batches together take `TARGET_MS`.
fn measure(mut f: impl FnMut()) -> i64 {
    let (mut batch, mut ops) = (1u64, 0u64);
    let start = natives::get_game_timer();
    let elapsed = loop {
        for _ in 0..batch {
            f();
        }
        ops += batch;
        let elapsed = natives::get_game_timer() - start;
        if elapsed >= TARGET_MS {
            break elapsed;
        }
        if elapsed < TARGET_MS / 10 {
            batch *= 2;
        }
    };
    (elapsed as f64 * 1e6 / ops as f64).round() as i64
}

/// Microseconds per stop and start of a resource.
fn measure_restart(name: &str, count: u32) -> i64 {
    let start = natives::get_game_timer();
    for _ in 0..count {
        natives::stop_resource(name);
        natives::start_resource(name);
    }
    ((natives::get_game_timer() - start) as f64 * 1000.0 / f64::from(count)).round() as i64
}

fn nearest(points: &[Point]) -> usize {
    let (mut best, mut best_d) = (0, f64::INFINITY);
    for (i, p) in points.iter().enumerate() {
        let (dx, dy, dz) = (p.x - 500.0, p.y - 500.0, p.z - 50.0);
        let d = dx * dx + dy * dy + dz * dz;
        if d < best_d {
            best = i;
            best_d = d;
        }
    }
    best
}

fn build_string() -> String {
    let mut text = String::new();
    for i in 0..100 {
        if i > 0 {
            text.push(',');
        }
        let _ = write!(text, "{i}");
    }
    text
}

#[fivers::event("bench:empty:rust")]
fn empty_event() {}

#[fivers::event("bench:payload:rust")]
fn payload_event(_payload: Payload) {}

#[fivers::export]
fn echo(payload: Payload) -> Ret<Payload> {
    Ret(payload)
}

fn result(step: &str, value: i64) {
    let _ = events::trigger_event("bench:result", &(RT, step, value));
}

/// Records the time per call of `f`, then lets the server tick.
async fn step(name: &str, f: impl FnMut()) {
    result(name, measure(f));
    next_tick().await;
}

async fn run() {
    let payload = payload();
    let (numbers, points) = data();
    step("native_timer", || {
        black_box(natives::get_game_timer());
    })
    .await;
    step("native_hash", || {
        black_box(natives::get_hash_key("adder"));
    })
    .await;
    step("event_empty", || {
        let _ = events::trigger_event("bench:empty:rust", &());
    })
    .await;
    step("event_payload", || {
        let _ = events::trigger_event("bench:payload:rust", &(&payload,));
    })
    .await;
    step("export_echo", || {
        let _ = black_box(exports::call_export::<_, Payload>(
            SELF,
            "echo",
            &(&payload,),
        ));
    })
    .await;
    step("msgpack", || {
        if let Ok(bytes) = fivers::msgpack::pack(black_box(&payload)) {
            let _ = black_box(fivers::msgpack::unpack::<Payload>(&bytes));
        }
    })
    .await;
    step("json", || {
        if let Ok(text) = serde_json::to_string(black_box(&payload)) {
            let _ = black_box(serde_json::from_str::<Payload>(&text));
        }
    })
    .await;
    step("sort", || {
        let mut copy = black_box(&numbers).clone();
        copy.sort_unstable();
        black_box(copy);
    })
    .await;
    step("nearest", || {
        black_box(nearest(black_box(&points)));
    })
    .await;
    step("string", || {
        black_box(build_string());
    })
    .await;
    result("restart", measure_restart(START_TARGET, RESTARTS));
    let _ = events::trigger_event("bench:turn", &("done",));
}

#[fivers::event("bench:turn")]
fn turn(runtime: String) {
    if runtime == RT {
        // Not inside the event of the runtime before.
        spawn(run());
    }
}
