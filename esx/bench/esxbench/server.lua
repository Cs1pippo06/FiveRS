-- Measures es_extended as other resources use it: players that join and
-- leave, the shared object, xPlayer and its methods, saving.
-- Usage, in the server console: esxbench [players]

local FIRST <const> = 10000
local TARGET_MS <const> = 1000

-- Nanoseconds per call of f, in batches that grow until they take TARGET_MS.
local function measure(f)
    local batch, ops = 1, 0
    local start = GetGameTimer()
    local elapsed = 0
    while true do
        for _ = 1, batch do f() end
        ops = ops + batch
        elapsed = GetGameTimer() - start
        if elapsed >= TARGET_MS then break end
        if elapsed < TARGET_MS / 10 then batch = batch * 2 end
    end
    return math.floor(elapsed * 1e6 / ops + 0.5)
end

-- Runs f(id) for every player at once, and returns the milliseconds until all end.
local function together(ids, f)
    local pending, failed = #ids, 0
    local start = GetGameTimer()
    for _, id in ipairs(ids) do
        CreateThread(function()
            local ok, result = pcall(f, id)
            if not ok or not result then failed = failed + 1 end
            pending = pending - 1
        end)
    end
    while pending > 0 do Wait(0) end
    return GetGameTimer() - start, failed
end

local running = false

local function run(count, quit)
    running = true
    CreateThread(function()
        local ids = {}
        for i = 1, count do ids[i] = FIRST + i end
        local es = exports.es_extended
        local results = { players = count }

        local joinMs, joinFailed = together(ids, function(id) return es:BenchJoin(id) end)
        results.join_ms = joinMs
        print(('esxbench: %d players joined in %d ms (%d failed)'):format(count, joinMs, joinFailed))

        local ESX = es:getSharedObject()
        local first = ESX.GetPlayerFromId(ids[1])
        local n = 0
        local function nextId()
            n = n % count + 1
            return ids[n]
        end
        local grade = 0

        local tests = {
            { 'shared_object', function() es:getSharedObject() end },
            { 'get_player', function() ESX.GetPlayerFromId(nextId()) end },
            { 'get_money', function() first.getMoney() end },
            { 'add_remove_money', function() first.addMoney(1); first.removeMoney(1) end },
            { 'get_account', function() first.getAccount('bank') end },
            { 'get_item', function() first.getInventoryItem('bread') end },
            { 'add_remove_item', function() first.addInventoryItem('bread', 1); first.removeInventoryItem('bread', 1) end },
            { 'set_job', function() grade = 1 - grade; first.setJob('police', grade) end },
            { 'set_get_meta', function() first.setMeta('bench', 1); first.getMeta('bench') end },
            { 'static_money', function() es:RunStaticPlayerMethod(nextId(), 'getMoney') end },
            { 'players_by_job', function() ESX.GetExtendedPlayers('job', 'police') end },
        }
        for _, test in ipairs(tests) do
            results[test[1]] = measure(test[2])
            print(('esxbench: %-18s %10d ns'):format(test[1], results[test[1]]))
        end

        local start = GetGameTimer()
        local saved = es:BenchSaveAll()
        results.save_all_ms = GetGameTimer() - start
        print(('esxbench: saved all in %d ms (%s)'):format(results.save_all_ms, tostring(saved)))

        local dropMs, dropFailed = together(ids, function(id) return es:BenchDrop(id) end)
        results.drop_ms = dropMs
        print(('esxbench: %d players left in %d ms (%d failed)'):format(count, dropMs, dropFailed))

        print('esxbench-json: ' .. json.encode(results))
        running = false
        if quit then ExecuteCommand('quit') end
    end)
end

RegisterCommand('esxbench', function(source, args)
    if source ~= 0 or running then return end
    run(tonumber(args[1]) or 100, false)
end, true)

-- With `set esxbench_auto <players>`, runs once ESX has its jobs, then quits.
CreateThread(function()
    local count = GetConvarInt('esxbench_auto', 0)
    if count <= 0 then return end
    while GetResourceState('es_extended') ~= 'started' do Wait(100) end
    exports.es_extended:getSharedObject().DoesJobExist('unemployed', 0)
    Wait(3000)
    run(count, true)
end)
