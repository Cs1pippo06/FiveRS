-- The FiveRS benchmarks, Lua side. It times the operations, then lets JS and
-- Rust time the same ones: the runtimes take turns, so they do not slow each
-- other down. When all three are done it prints the results as a table.
--
-- The benchmarks start a few seconds after the server starts; `fivers_bench`
-- in the server console runs them again.

local RT = 'lua'
local SELF = 'bench-lua'
local START_TARGET = 'bench-start-lua'
local RESOURCES = { 'bench-lua', 'bench-js', 'bench-rust', 'bench-start-lua', 'bench-start-js', 'bench-start-rust' }
-- Each operation runs for at least this long.
local TARGET_MS = 250
-- Stops and starts of the restart target.
local RESTARTS = 20

-- The same data in every runtime: a Park-Miller generator from seed 42.
local seed = 42
local function random()
    seed = (seed * 16807) % 2147483647
    return seed
end

local NUMBERS = {}
for i = 1, 1000 do
    NUMBERS[i] = random() % 100000
end

local POINTS = {}
for i = 1, 500 do
    POINTS[i] = { x = (random() % 10000) / 10, y = (random() % 10000) / 10, z = (random() % 1000) / 10 }
end

local PAYLOAD = {
    name = 'bench',
    list = { 1, 2, 3 },
    nested = { flag = true, text = 'x' },
    float = 1.5,
    int = -7,
}

-- Nanoseconds per call of f: f runs in batches that grow until the batches
-- together take TARGET_MS.
local function measure(f)
    local batch, ops = 1, 0
    local start = GetGameTimer()
    local elapsed = 0
    while true do
        for _ = 1, batch do
            f()
        end
        ops = ops + batch
        elapsed = GetGameTimer() - start
        if elapsed >= TARGET_MS then
            break
        end
        if elapsed < TARGET_MS / 10 then
            batch = batch * 2
        end
    end
    return math.floor(elapsed * 1e6 / ops + 0.5)
end

-- Microseconds per stop and start of a resource.
local function measure_restart(name, count)
    local start = GetGameTimer()
    for _ = 1, count do
        StopResource(name)
        StartResource(name)
    end
    return math.floor((GetGameTimer() - start) * 1000 / count + 0.5)
end

local function nearest()
    local best, best_d = 0, math.huge
    for i = 1, #POINTS do
        local p = POINTS[i]
        local dx, dy, dz = p.x - 500.0, p.y - 500.0, p.z - 50.0
        local d = dx * dx + dy * dy + dz * dz
        if d < best_d then
            best, best_d = i, d
        end
    end
    return best
end

local function sort_numbers()
    local copy = table.move(NUMBERS, 1, #NUMBERS, 1, {})
    table.sort(copy)
    return copy
end

local function build_string()
    local parts = {}
    for i = 0, 99 do
        parts[#parts + 1] = tostring(i)
    end
    return table.concat(parts, ',')
end

AddEventHandler('bench:empty:' .. RT, function() end)
AddEventHandler('bench:payload:' .. RT, function(payload) end)
exports('echo', function(payload) return payload end)

local function result(step, value)
    TriggerEvent('bench:result', RT, step, value)
end

local function run()
    local echo = exports[SELF]
    local steps = {
        { 'native_timer', function() GetGameTimer() end },
        { 'native_hash', function() GetHashKey('adder') end },
        { 'event_empty', function() TriggerEvent('bench:empty:' .. RT) end },
        { 'event_payload', function() TriggerEvent('bench:payload:' .. RT, PAYLOAD) end },
        { 'export_echo', function() echo:echo(PAYLOAD) end },
        { 'msgpack', function() msgpack.unpack(msgpack.pack(PAYLOAD)) end },
        { 'json', function() json.decode(json.encode(PAYLOAD)) end },
        { 'sort', sort_numbers },
        { 'nearest', nearest },
        { 'string', build_string },
    }
    for _, step in ipairs(steps) do
        result(step[1], measure(step[2]))
        Wait(0)
    end
    result('restart', measure_restart(START_TARGET, RESTARTS))
    TriggerEvent('bench:turn', 'js')
end

-- The table at the end.

local ROWS = {
    { 'native_timer', 'Native call (GetGameTimer)', 'ns' },
    { 'native_hash', 'Native call (GetHashKey)', 'ns' },
    { 'event_empty', 'Event, no arguments', 'ns' },
    { 'event_payload', 'Event with a table', 'ns' },
    { 'export_echo', 'Export call with a table', 'ns' },
    { 'msgpack', 'msgpack encode + decode', 'ns' },
    { 'json', 'JSON encode + decode', 'ns' },
    { 'sort', 'Sort 1000 numbers', 'ns' },
    { 'nearest', 'Nearest of 500 points', 'ns' },
    { 'string', 'Build a string of 100 numbers', 'ns' },
    { 'restart', 'Restart a resource', 'us' },
}

local results = {}

AddEventHandler('bench:result', function(rt, step, value)
    results[step] = results[step] or {}
    results[step][rt] = value
end)

local function cell(value)
    return value and tostring(value) or '-'
end

local function compare(lua, rust)
    if not lua or not rust or rust == 0 then
        return '-'
    end
    local ratio = lua / rust
    if ratio >= 1 then
        return string.format('%.1fx faster', ratio)
    end
    return string.format('%.1fx slower', 1 / ratio)
end

local function print_table()
    local line = string.rep('-', 92)
    print(line)
    print(string.format('%-32s %4s %10s %10s %10s   %s', 'FiveRS benchmarks', 'unit', 'Lua', 'JS', 'Rust', 'Rust vs Lua'))
    print(line)
    for _, row in ipairs(ROWS) do
        local r = results[row[1]] or {}
        print(string.format('%-32s %4s %10s %10s %10s   %s', row[2], row[3], cell(r.lua), cell(r.js), cell(r.rust), compare(r.lua, r.rust)))
    end
    print(line)
    print('Time per operation: lower is better.')
end

AddEventHandler('bench:turn', function(runtime)
    if runtime == RT then
        CreateThread(run)
    elseif runtime == 'done' then
        print_table()
    end
end)

local function all_started()
    for _, name in ipairs(RESOURCES) do
        if GetResourceState(name) ~= 'started' then
            return false
        end
    end
    return true
end

local function start()
    results = {}
    CreateThread(function()
        while not all_started() do
            Wait(100)
        end
        Wait(3000)
        print('FiveRS benchmarks: running, this takes about half a minute...')
        TriggerEvent('bench:turn', RT)
    end)
end

RegisterCommand('fivers_bench', function(source)
    if source == 0 then
        start()
    end
end, true)

start()
