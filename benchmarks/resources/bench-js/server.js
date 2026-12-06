// The FiveRS benchmarks, JS side: the same operations as bench-lua and
// bench-rust, timed the same way, when bench-lua gives it the turn.

const RT = 'js';
const SELF = 'bench-js';
const START_TARGET = 'bench-start-js';
const TARGET_MS = 250;
const RESTARTS = 20;

// The same data in every runtime: a Park-Miller generator from seed 42.
let seed = 42;
function random() {
    seed = (seed * 16807) % 2147483647;
    return seed;
}

const NUMBERS = [];
for (let i = 0; i < 1000; i++) {
    NUMBERS.push(random() % 100000);
}

const POINTS = [];
for (let i = 0; i < 500; i++) {
    POINTS.push({ x: (random() % 10000) / 10, y: (random() % 10000) / 10, z: (random() % 1000) / 10 });
}

const PAYLOAD = {
    name: 'bench',
    list: [1, 2, 3],
    nested: { flag: true, text: 'x' },
    float: 1.5,
    int: -7,
};

const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

function measure(f) {
    let batch = 1;
    let ops = 0;
    const start = GetGameTimer();
    let elapsed = 0;
    for (;;) {
        for (let i = 0; i < batch; i++) {
            f();
        }
        ops += batch;
        elapsed = GetGameTimer() - start;
        if (elapsed >= TARGET_MS) {
            break;
        }
        if (elapsed < TARGET_MS / 10) {
            batch *= 2;
        }
    }
    return Math.round((elapsed * 1e6) / ops);
}

function measureRestart(name, count) {
    const start = GetGameTimer();
    for (let i = 0; i < count; i++) {
        StopResource(name);
        StartResource(name);
    }
    return Math.round(((GetGameTimer() - start) * 1000) / count);
}

function nearest() {
    let best = 0;
    let bestD = Infinity;
    for (let i = 0; i < POINTS.length; i++) {
        const p = POINTS[i];
        const dx = p.x - 500.0;
        const dy = p.y - 500.0;
        const dz = p.z - 50.0;
        const d = dx * dx + dy * dy + dz * dz;
        if (d < bestD) {
            best = i;
            bestD = d;
        }
    }
    return best;
}

function sortNumbers() {
    return NUMBERS.slice().sort((a, b) => a - b);
}

function buildString() {
    const parts = [];
    for (let i = 0; i < 100; i++) {
        parts.push(String(i));
    }
    return parts.join(',');
}

on(`bench:empty:${RT}`, () => {});
on(`bench:payload:${RT}`, (payload) => {});
exports('echo', (payload) => payload);

function result(step, value) {
    emit('bench:result', RT, step, value);
}

async function run() {
    const target = exports[SELF];
    const steps = [
        ['native_timer', () => GetGameTimer()],
        ['native_hash', () => GetHashKey('adder')],
        ['event_empty', () => emit(`bench:empty:${RT}`)],
        ['event_payload', () => emit(`bench:payload:${RT}`, PAYLOAD)],
        ['export_echo', () => target.echo(PAYLOAD)],
        ['msgpack', () => msgpack_unpack(msgpack_pack(PAYLOAD))],
        ['json', () => JSON.parse(JSON.stringify(PAYLOAD))],
        ['sort', sortNumbers],
        ['nearest', nearest],
        ['string', buildString],
    ];
    for (const [step, f] of steps) {
        result(step, measure(f));
        await delay(0);
    }
    result('restart', measureRestart(START_TARGET, RESTARTS));
    emit('bench:turn', 'rust');
}

on('bench:turn', (runtime) => {
    if (runtime === RT) {
        // Not inside the event of the runtime before.
        setTimeout(run, 0);
    }
});
