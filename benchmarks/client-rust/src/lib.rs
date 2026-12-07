//! The Rust side of the client benchmarks: `/bench_client_rust` in the F8
//! console prints one line, the same operations as `/bench_client_lua` and
//! `/bench_client_js`, with the generated client natives.
//!
//! `/bench_client_check` compares natives that could be computed in Rust
//! with the game's own, on many inputs, and tells whether some values stand
//! still within a frame.

use std::hint::black_box;

use fivers::native::{NativeCall, ResultKind, Results};
use fivers::natives::client as n;
use fivers::prelude::*;
use fivers::types::Vector3;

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

/// The 50 points of the script row: a grid of 10 by 5, 8 m apart, around
/// the spawn point of the benchmark server.
fn points() -> Vec<Vector3> {
    (0..50)
        .map(|i| {
            Vector3::new(
                -1037.0 + (i % 10) as f32 * 8.0 - 36.0,
                -2737.0 + (i / 10) as f32 * 8.0 - 16.0,
                20.0,
            )
        })
        .collect()
}

fn bench() {
    let mut seed = 42u64;
    let numbers: Vec<i64> = (0..1000)
        .map(|_| {
            seed = (seed * 16807) % 2_147_483_647;
            (seed % 100_000) as i64
        })
        .collect();
    let points = points();
    let ped = n::player_ped_id();

    let timer = measure(|| {
        black_box(n::get_game_timer());
    });
    let hash = measure(|| {
        black_box(n::get_hash_key(black_box("adder")));
    });
    let void = measure(|| {
        n::disable_control_action(black_box(0), 1, true);
    });
    let coords = measure(|| {
        black_box(n::get_entity_coords(black_box(ped), true));
    });
    let ground = measure(|| {
        black_box(n::get_ground_z_for_3d_coord(-1037.0, -2737.0, 20.0, false));
    });
    let name = measure(|| {
        black_box(n::get_current_resource_name());
    });
    let distance = measure(|| {
        black_box(n::get_distance_between_coords(
            black_box(-1037.0),
            -2737.0,
            20.0,
            -1000.5,
            -2700.25,
            25.0,
            true,
        ));
    });
    // An interaction loop, as scripts run it every frame: the player's
    // position, its distance to each point, and the key for the near ones.
    let script = measure(|| {
        let pos = n::get_entity_coords(n::player_ped_id(), true);
        let mut pressed = false;
        for point in black_box(&points) {
            if (pos - *point).length() < 10.0 {
                pressed |= n::is_control_just_pressed(0, 38);
            }
        }
        black_box(pressed);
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
        "bench-client rust: timer {timer:.0} hash {hash:.0} void {void:.0} coords {coords:.0} ground {ground:.0} name {name:.0} distance {distance:.0} script {script:.0} sort {sort:.0} string {string:.0} ns"
    );
    let pos = n::get_entity_coords(ped, true);
    let near = points
        .iter()
        .filter(|p| (pos - **p).length() < 10.0)
        .count();
    println!(
        "bench-client rust values: hash {} coords {:?} ground {:?} name {:?} distance {} near {near}",
        n::get_hash_key("adder") as i32,
        pos,
        n::get_ground_z_for_3d_coord(-1037.0, -2737.0, 20.0, false),
        n::get_current_resource_name(),
        n::get_distance_between_coords(-1037.0, -2737.0, 20.0, -1000.5, -2700.25, 25.0, true),
    );
}

/// A generator of test inputs, the same on every run.
struct Inputs(u64);

impl Inputs {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }

    /// A float in [-range, range], a half-integer one time in four.
    fn float(&mut self, range: f32) -> f32 {
        let unit = (self.next() % 1_000_001) as f32 / 1_000_000.0;
        let value = (unit * 2.0 - 1.0) * range;
        if self.next() % 4 == 0 {
            value.trunc() + 0.5
        } else {
            value
        }
    }

    /// Any i32, negative ones included.
    fn int(&mut self) -> i32 {
        (self.next() ^ (self.next() << 31)) as u32 as i32
    }
}

/// An argument of a native called by hash.
#[derive(Clone, Copy)]
enum Arg {
    F(f32),
    I(i32),
    B(bool),
}

/// The native itself, called by hash: the generated function may be
/// computed in Rust, and this compares the two.
fn game(hash: u64, args: &[Arg], kind: ResultKind) -> Option<Results> {
    let mut call = NativeCall::new();
    for arg in args {
        match *arg {
            Arg::F(value) => call.float(value),
            Arg::I(value) => call.int(value.into()),
            Arg::B(value) => call.bool(value),
        };
    }
    call.invoke(hash, kind).ok()
}

fn game_float(hash: u64, args: &[Arg]) -> f32 {
    game(hash, args, ResultKind::Float).map_or(f32::NAN, |r| r.float(0))
}

fn game_int(hash: u64, args: &[Arg]) -> i32 {
    game(hash, args, ResultKind::Int).map_or(i32::MIN, |r| r.int(0))
}

const VDIST: u64 = 0x2A488C176D52CCA5;
const VDIST2: u64 = 0xB7A628320EFF8E47;
const GET_DISTANCE_BETWEEN_COORDS: u64 = 0xF1B760881820C952;
const VMAG: u64 = 0x652D2EEEF1D3E62C;
const VMAG2: u64 = 0xA8CEACB4F35AE058;
const ABSF: u64 = 0x73D57CFFDD12C355;
const SQRT: u64 = 0x71D93B57D07F9804;
const TO_FLOAT: u64 = 0xBBDA792448DB5A89;
const ABSI: u64 = 0xF0D31AD191A74F87;
const FLOOR: u64 = 0xF34EE736CF047844;
const CEIL: u64 = 0x11E019C8F43ACC8A;
const ROUND: u64 = 0xF2DB717A73826179;
const SHIFT_LEFT: u64 = 0xEDD95A39E5544DE8;
const SHIFT_RIGHT: u64 = 0x97EF1E5BCE9DC075;
const GET_GAME_TIMER: u64 = 0x9CD27B0045628463;
const GET_FRAME_COUNT: u64 = 0xFC8202EFC642E6F2;
const GET_FRAME_TIME: u64 = 0x15C40837039FFAF7;
const GET_NETWORK_TIME: u64 = 0x7A5487FE9FAA6B48;

/// How many of `count` inputs give a float different from the game's, and
/// the first of them.
fn compare_floats(
    name: &str,
    count: usize,
    mut case: impl FnMut(&mut Inputs) -> (f32, f32, String),
) {
    let mut inputs = Inputs(0x5eed);
    let mut differ = 0;
    let mut first = None;
    for _ in 0..count {
        let (rust, game, input) = case(&mut inputs);
        if rust.to_bits() != game.to_bits() {
            differ += 1;
            first.get_or_insert(format!(", first: {input} rust {rust:e} game {game:e}"));
        }
    }
    let first = first.unwrap_or_default();
    println!("bench-client check {name}: {differ} of {count} differ{first}");
}

/// The same for integers.
fn compare_ints(name: &str, count: usize, mut case: impl FnMut(&mut Inputs) -> (i32, i32, String)) {
    let mut inputs = Inputs(0x5eed);
    let mut differ = 0;
    let mut first = None;
    for _ in 0..count {
        let (rust, game, input) = case(&mut inputs);
        if rust != game {
            differ += 1;
            first.get_or_insert(format!(", first: {input} rust {rust} game {game}"));
        }
    }
    let first = first.unwrap_or_default();
    println!("bench-client check {name}: {differ} of {count} differ{first}");
}

/// Floats at the edges: halves, the limits of i32, infinities and NaN.
const EDGES: [f32; 17] = [
    0.0,
    -0.0,
    0.5,
    -0.5,
    1.5,
    -1.5,
    2.5,
    -2.5,
    2147483520.0,
    2147483648.0,
    -2147483648.0,
    -2147483904.0,
    1e10,
    -1e10,
    f32::INFINITY,
    f32::NEG_INFINITY,
    f32::NAN,
];

fn check() {
    const N: usize = 2000;
    let six = |i: &mut Inputs| {
        [
            i.float(5000.0),
            i.float(5000.0),
            i.float(500.0),
            i.float(5000.0),
            i.float(5000.0),
            i.float(500.0),
        ]
    };
    let args = |v: &[f32]| v.iter().map(|&x| Arg::F(x)).collect::<Vec<_>>();
    compare_floats("vdist", N, |i| {
        let v = six(i);
        (
            n::vdist(v[0], v[1], v[2], v[3], v[4], v[5]),
            game_float(VDIST, &args(&v)),
            format!("{v:?}"),
        )
    });
    compare_floats("vdist2", N, |i| {
        let v = six(i);
        (
            n::vdist2(v[0], v[1], v[2], v[3], v[4], v[5]),
            game_float(VDIST2, &args(&v)),
            format!("{v:?}"),
        )
    });
    for use_z in [true, false] {
        compare_floats(&format!("distance useZ {use_z}"), N, |i| {
            let v = six(i);
            let mut a = args(&v);
            a.push(Arg::B(use_z));
            (
                n::get_distance_between_coords(v[0], v[1], v[2], v[3], v[4], v[5], use_z),
                game_float(GET_DISTANCE_BETWEEN_COORDS, &a),
                format!("{v:?}"),
            )
        });
    }
    compare_floats("vmag", N, |i| {
        let v = [i.float(5000.0), i.float(5000.0), i.float(500.0)];
        (
            n::vmag(v[0], v[1], v[2]),
            game_float(VMAG, &args(&v)),
            format!("{v:?}"),
        )
    });
    compare_floats("vmag2", N, |i| {
        let v = [i.float(5000.0), i.float(5000.0), i.float(500.0)];
        (
            n::vmag2(v[0], v[1], v[2]),
            game_float(VMAG2, &args(&v)),
            format!("{v:?}"),
        )
    });
    compare_floats("absf", N, |i| {
        let x = i.float(1e6);
        (n::absf(x), game_float(ABSF, &[Arg::F(x)]), format!("{x}"))
    });
    compare_floats("sqrt", N, |i| {
        let x = i.float(1e6);
        (n::sqrt(x), game_float(SQRT, &[Arg::F(x)]), format!("{x}"))
    });
    let mut k = 0;
    compare_floats("sqrt at the edges", EDGES.len(), |_| {
        let x = EDGES[k];
        k += 1;
        (n::sqrt(x), game_float(SQRT, &[Arg::F(x)]), format!("{x}"))
    });
    compare_floats("to_float", N, |i| {
        let x = i.int();
        (
            n::to_float(x),
            game_float(TO_FLOAT, &[Arg::I(x)]),
            format!("{x}"),
        )
    });
    compare_ints("absi", N, |i| {
        let x = i.int();
        (n::absi(x), game_int(ABSI, &[Arg::I(x)]), format!("{x}"))
    });
    compare_ints("absi of i32::MIN", 1, |_| {
        (
            n::absi(i32::MIN),
            game_int(ABSI, &[Arg::I(i32::MIN)]),
            "i32::MIN".into(),
        )
    });
    compare_ints("floor", N, |i| {
        let x = i.float(1e6);
        (n::floor(x), game_int(FLOOR, &[Arg::F(x)]), format!("{x}"))
    });
    compare_ints("ceil", N, |i| {
        let x = i.float(1e6);
        (n::ceil(x), game_int(CEIL, &[Arg::F(x)]), format!("{x}"))
    });
    compare_ints("round", N, |i| {
        let x = i.float(1e6);
        (n::round(x), game_int(ROUND, &[Arg::F(x)]), format!("{x}"))
    });
    for (name, hash, rust) in [
        ("floor", FLOOR, n::floor as fn(f32) -> i32),
        ("ceil", CEIL, n::ceil),
        ("round", ROUND, n::round),
    ] {
        let mut k = 0;
        compare_ints(&format!("{name} at the edges"), EDGES.len(), |_| {
            let x = EDGES[k];
            k += 1;
            (rust(x), game_int(hash, &[Arg::F(x)]), format!("{x}"))
        });
    }
    compare_ints("shift_left", N, |i| {
        let (x, s) = (i.int(), (i.next() % 40) as i32);
        (
            n::shift_left(x, s),
            game_int(SHIFT_LEFT, &[Arg::I(x), Arg::I(s)]),
            format!("{x} << {s}"),
        )
    });
    compare_ints("shift_right", N, |i| {
        let (x, s) = (i.int(), (i.next() % 40) as i32);
        (
            n::shift_right(x, s),
            game_int(SHIFT_RIGHT, &[Arg::I(x), Arg::I(s)]),
            format!("{x} >> {s}"),
        )
    });

    // Values that may stand still within a frame: read, wait 5 ms in this
    // call, read again, from the game itself.
    let still = |name: &str, hash: u64, kind: ResultKind| {
        let read = || {
            game(hash, &[], kind).map_or(String::new(), |r| match kind {
                ResultKind::Float => r.float(0).to_string(),
                _ => r.int(0).to_string(),
            })
        };
        let before = read();
        let start = std::time::Instant::now();
        while start.elapsed().as_millis() < 5 {
            black_box(());
        }
        let after = read();
        let verdict = if before == after {
            "stands still"
        } else {
            "changes"
        };
        println!("bench-client check {name} within a frame: {verdict} ({before} then {after})");
    };
    still("GetGameTimer", GET_GAME_TIMER, ResultKind::Int);
    still("GetFrameCount", GET_FRAME_COUNT, ResultKind::Int);
    still("GetFrameTime", GET_FRAME_TIME, ResultKind::Float);
    still("GetNetworkTime", GET_NETWORK_TIME, ResultKind::Int);
    println!("bench-client check done");
}

#[fivers::main]
fn main() {
    commands::register_command("bench_client_rust", false, bench).expect("registering the command");
    commands::register_command("bench_client_check", false, check)
        .expect("registering the command");
}
