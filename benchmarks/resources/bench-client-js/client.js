// The JS side of the client benchmarks: `/bench_client_js` in the F8
// console prints one line, the same operations as `/bench_client_lua` and
// `/bench_client_rust`.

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

// The clock of the Lua side, which has no clock of real time on the client.
exports('now', () => Date.now());

RegisterCommand('bench_client_js', () => {
    let seed = 42;
    const next = () => (seed = (seed * 16807) % 2147483647);
    const numbers = [];
    for (let i = 0; i < 1000; i++) numbers.push(next() % 100000);
    const ped = PlayerPedId();
    // The 50 points of the script row: a grid of 10 by 5, 8 m apart, around
    // the spawn point of the benchmark server.
    const points = [];
    for (let i = 0; i < 50; i++) points.push([-1037.0 + (i % 10) * 8.0 - 36.0, -2737.0 + Math.floor(i / 10) * 8.0 - 16.0, 20.0]);
    let sink;
    const r = {
        timer: measure(() => { sink = GetGameTimer(); }),
        hash: measure(() => { sink = GetHashKey('adder'); }),
        void: measure(() => { sink = DisableControlAction(0, 1, true); }),
        coords: measure(() => { sink = GetEntityCoords(ped, true); }),
        ground: measure(() => { sink = GetGroundZFor_3dCoord(-1037.0, -2737.0, 20.0, false); }),
        name: measure(() => { sink = GetCurrentResourceName(); }),
        distance: measure(() => { sink = GetDistanceBetweenCoords(-1037.0, -2737.0, 20.0, -1000.5, -2700.25, 25.0, true); }),
        // An interaction loop, as scripts run it every frame: the player's
        // position, its distance to each point, and the key for the near ones.
        script: measure(() => {
            const pos = GetEntityCoords(PlayerPedId(), true);
            let pressed = false;
            for (const p of points) {
                const dx = pos[0] - p[0], dy = pos[1] - p[1], dz = pos[2] - p[2];
                if (Math.sqrt(dx * dx + dy * dy + dz * dz) < 10.0) pressed = IsControlJustPressed(0, 38) || pressed;
            }
            sink = pressed;
        }),
        sort: measure(() => { sink = numbers.slice().sort((a, b) => a - b); }),
        string: measure(() => {
            let text = '';
            for (let i = 0; i < 100; i++) { if (i > 0) text += ','; text += i; }
            sink = text;
        }),
    };
    console.log(`bench-client js: ${Object.entries(r).map(([k, v]) => `${k} ${v.toFixed(0)}`).join(' ')} ns`);
}, false);
