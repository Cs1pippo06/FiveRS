-- The Lua side of the client benchmarks: `/bench_client_lua` in the F8
-- console prints one line, the same operations as `/bench_client_js` and
-- `/bench_client_rust`.

-- Nanoseconds per call of f, over about 250 ms of real time. The game timer
-- stands still within a frame and the client has no os library, so the time
-- comes from the clock of bench-client-js, read once per batch.
local function now()
    return exports['bench-client-js']:now()
end

local function measure(f)
    local batch, ops = 1, 0
    local start = now()
    while true do
        for _ = 1, batch do f() end
        ops = ops + batch
        local elapsed = now() - start
        if elapsed >= 250 then return elapsed * 1e6 / ops end
        if elapsed < 25 then batch = batch * 2 end
    end
end

RegisterCommand('bench_client_lua', function()
    local seed = 42
    local function next_number()
        seed = (seed * 16807) % 2147483647
        return seed
    end
    local numbers = {}
    for i = 1, 1000 do numbers[i] = next_number() % 100000 end
    local ped = PlayerPedId()
    -- The 50 points of the script row: a grid of 10 by 5, 8 m apart,
    -- around the spawn point of the benchmark server.
    local points = {}
    for i = 0, 49 do
        points[#points + 1] = vector3(-1037.0 + (i % 10) * 8.0 - 36.0, -2737.0 + (i // 10) * 8.0 - 16.0, 20.0)
    end
    local sink
    local r = {
        { 'timer', measure(function() sink = GetGameTimer() end) },
        { 'hash', measure(function() sink = GetHashKey('adder') end) },
        { 'void', measure(function() sink = DisableControlAction(0, 1, true) end) },
        { 'coords', measure(function() sink = GetEntityCoords(ped, true) end) },
        { 'ground', measure(function() sink = GetGroundZFor_3dCoord(-1037.0, -2737.0, 20.0, false) end) },
        { 'name', measure(function() sink = GetCurrentResourceName() end) },
        { 'distance', measure(function() sink = GetDistanceBetweenCoords(-1037.0, -2737.0, 20.0, -1000.5, -2700.25, 25.0, true) end) },
        -- An interaction loop, as scripts run it every frame: the player's
        -- position, its distance to each point, and the key for the near ones.
        { 'script', measure(function()
            local pos = GetEntityCoords(PlayerPedId(), true)
            local pressed = false
            for i = 1, #points do
                if #(pos - points[i]) < 10.0 then
                    pressed = IsControlJustPressed(0, 38) or pressed
                end
            end
            sink = pressed
        end) },
        { 'sort', measure(function()
            local copy = {}
            for i = 1, #numbers do copy[i] = numbers[i] end
            table.sort(copy)
            sink = copy
        end) },
        { 'string', measure(function()
            local parts = {}
            for i = 0, 99 do parts[#parts + 1] = tostring(i) end
            sink = table.concat(parts, ',')
        end) },
    }
    local out = {}
    for _, entry in ipairs(r) do out[#out + 1] = string.format('%s %.0f', entry[1], entry[2]) end
    print('bench-client lua: ' .. table.concat(out, ' ') .. ' ns')
end, false)
