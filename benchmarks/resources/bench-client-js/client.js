// The JS side of the client benchmarks: `/bench_client_js` in the F8
// console prints one line, the same operations as `/bench_client_rust`.

// Nanoseconds per call of f, over about 250 ms of real time: the game timer
// stands still within a frame.
function measure(f) {
    let batch = 1, ops = 0;
    const start = Date.now();
    for (;;) {
        for (let i = 0; i < batch; i++) f();
        ops += batch;
        const elapsed = Date.now() - start;
        if (elapsed >= 250) return elapsed * 1e6 / ops;
        if (elapsed < 25) batch *= 2;
    }
}

RegisterCommand('bench_client_js', () => {
    let seed = 42;
    const next = () => (seed = (seed * 16807) % 2147483647);
    const numbers = [];
    for (let i = 0; i < 1000; i++) numbers.push(next() % 100000);
    const ped = PlayerPedId();
    let sink;
    const r = {
        timer: measure(() => { sink = GetGameTimer(); }),
        hash: measure(() => { sink = GetHashKey('adder'); }),
        void: measure(() => { sink = DisableControlAction(0, 1, true); }),
        coords: measure(() => { sink = GetEntityCoords(ped, true); }),
        ground: measure(() => { sink = GetGroundZFor_3dCoord(-1037.0, -2737.0, 20.0, false); }),
        name: measure(() => { sink = GetCurrentResourceName(); }),
        sort: measure(() => { sink = numbers.slice().sort((a, b) => a - b); }),
        string: measure(() => {
            let text = '';
            for (let i = 0; i < 100; i++) { if (i > 0) text += ','; text += i; }
            sink = text;
        }),
    };
    console.log(`bench-client js: ${Object.entries(r).map(([k, v]) => `${k} ${v.toFixed(0)}`).join(' ')} ns`);
}, false);
