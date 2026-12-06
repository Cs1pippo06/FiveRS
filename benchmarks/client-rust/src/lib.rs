//! The Rust side of the client benchmarks: `/bench_client_rust` in the F8
//! console prints one line, the same operations as `/bench_client_js`.

use std::hint::black_box;

use fivers::native::{NativeCall, ResultKind};
use fivers::prelude::*;

const GET_GAME_TIMER: u64 = 0x9CD27B0045628463;
const GET_HASH_KEY: u64 = 0xD24D37CC275948CC;
const DISABLE_CONTROL_ACTION: u64 = 0xFE99B66D079CF6BC;
const PLAYER_PED_ID: u64 = 0xD80958FC74E988A6;
const GET_ENTITY_COORDS: u64 = 0x3FEF770D40960D5A;
const GET_GROUND_Z_FOR_3D_COORD: u64 = 0xC906A7DAB05C8D2B;
const GET_CURRENT_RESOURCE_NAME: u64 = 0xE5E9EBBB;

/// Nanoseconds per call of f, over about 250 ms of real time: the game
/// timer stands still within a frame.
fn measure(mut f: impl FnMut()) -> f64 {
    let (mut batch, mut ops) = (1u64, 0u64);
    let start = std::time::Instant::now();
    loop {
        for _ in 0..batch {
            f();
        }
        ops += batch;
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        if elapsed >= 250.0 {
            return elapsed * 1e6 / ops as f64;
        }
        if elapsed < 25.0 {
            batch *= 2;
        }
    }
}

fn bench() {
    let mut seed = 42u64;
    let numbers: Vec<i64> = (0..1000)
        .map(|_| {
            seed = (seed * 16807) % 2_147_483_647;
            (seed % 100_000) as i64
        })
        .collect();
    let ped = NativeCall::new()
        .invoke(PLAYER_PED_ID, ResultKind::Int)
        .map_or(0, |r| r.int(0));

    let timer = measure(|| {
        black_box(
            NativeCall::new()
                .invoke(GET_GAME_TIMER, ResultKind::Int)
                .map(|r| r.int(0))
                .ok(),
        );
    });
    let hash = measure(|| {
        black_box(
            NativeCall::new()
                .str("adder")
                .invoke(GET_HASH_KEY, ResultKind::Int)
                .map(|r| r.int(0))
                .ok(),
        );
    });
    let void = measure(|| {
        black_box(
            NativeCall::new()
                .int(0)
                .int(1)
                .bool(true)
                .invoke(DISABLE_CONTROL_ACTION, ResultKind::Void)
                .ok(),
        );
    });
    let coords = measure(|| {
        black_box(
            NativeCall::new()
                .int(black_box(ped).into())
                .bool(true)
                .invoke(GET_ENTITY_COORDS, ResultKind::Vector3)
                .map(|r| r.vector3(0))
                .ok(),
        );
    });
    let ground = measure(|| {
        black_box(
            NativeCall::new()
                .float(-1037.0)
                .float(-2737.0)
                .float(20.0)
                .out_float(0.0)
                .bool(false)
                .invoke(GET_GROUND_Z_FOR_3D_COORD, ResultKind::Int)
                .map(|r| (r.bool(0), r.float(1)))
                .ok(),
        );
    });
    let name = measure(|| {
        black_box(
            NativeCall::new()
                .invoke(GET_CURRENT_RESOURCE_NAME, ResultKind::String)
                .map(|r| r.string())
                .ok(),
        );
    });
    let sort = measure(|| {
        let mut copy = black_box(&numbers).clone();
        copy.sort_unstable();
        black_box(copy);
    });
    let string = measure(|| {
        use std::fmt::Write;
        let mut text = String::new();
        for i in 0..100 {
            if i > 0 {
                text.push(',');
            }
            let _ = write!(text, "{i}");
        }
        black_box(text);
    });
    println!(
        "bench-client rust: timer {timer:.0} hash {hash:.0} void {void:.0} coords {coords:.0} ground {ground:.0} name {name:.0} sort {sort:.0} string {string:.0} ns"
    );
}

#[fivers::main]
fn main() {
    commands::register_command("bench_client_rust", false, bench).expect("registering the command");
}
