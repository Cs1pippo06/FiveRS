-- Heavy load benchmark of oxmysql: the same workloads through MySQL.*,
-- whichever variant is installed. Writes bench-<variant>-<run>.json.

local variant = GetConvar('bench_variant', 'unknown')
local run = GetConvar('bench_run', '1')

local clock = os.nanotime and function() return os.nanotime() / 1e6 end or GetGameTimer

-- Measures how long the server's main thread goes between two ticks of
-- this resource while a workload runs: database work done on the main
-- thread shows up as long gaps (hitches).
local monitor = { active = false }
local function startMonitor()
    monitor.active, monitor.max, monitor.total, monitor.frames, monitor.over60, monitor.late = true, 0, 0, 0, 0, 0
    CreateThread(function()
        monitor.last = clock()
        while monitor.active do
            Wait(0)
            local now = clock()
            local gap = now - monitor.last
            monitor.last = now
            monitor.frames = monitor.frames + 1
            monitor.total = monitor.total + gap
            if gap > monitor.max then monitor.max = gap end
            -- The server ticks every 50 ms: time beyond that is a hitch.
            if gap > 60 then monitor.over60 = monitor.over60 + 1 end
            if gap > 50 then monitor.late = monitor.late + (gap - 50) end
        end
    end)
end
local function stopMonitor()
    monitor.active = false
    -- The gap still open when the workload ends: a block of the main
    -- thread that lasted until now.
    local gap = clock() - monitor.last
    if gap > monitor.max then monitor.max = gap end
    if gap > 60 then monitor.over60 = monitor.over60 + 1 end
    if gap > 50 then monitor.late = monitor.late + (gap - 50) end
    return { maxGapMs = monitor.max, avgGapMs = monitor.total / math.max(monitor.frames, 1), ticksOver60ms = monitor.over60, lateMs = monitor.late, frames = monitor.frames }
end

-- Starts `count` calls of fn(i, done) at once and waits until all called done.
local function concurrent(count, fn)
    local p = promise.new()
    local left = count
    local function done()
        left = left - 1
        if left == 0 then p:resolve(true) end
    end
    for i = 1, count do fn(i, done) end
    Citizen.Await(p)
end

local results = {}
local function measure(name, ops, fn)
    collectgarbage('collect')
    startMonitor()
    Wait(0)
    local t0 = clock()
    local extra = fn()
    local ms = clock() - t0
    local frames = stopMonitor()
    Wait(50)
    local r = { name = name, ops = ops, ms = ms, opsPerSec = ops / (ms / 1000), main = frames, extra = extra }
    results[#results + 1] = r
    print(('%-24s %8d ops %10.1f ms %10.0f ops/s  max tick %6.1f ms  ticks>60ms %d  late %.0f ms'):format(name, ops, ms, r.opsPerSec, frames.maxGapMs, frames.ticksOver60ms, frames.lateMs))
end

local ROWS = 10000

local function randomUser(i)
    return {
        ('license:%040x'):format(i * 2654435761 % 2 ^ 52),
        'Player ' .. i,
        (i * 37) % 100000,
        (i * 1013) % 10000000,
        ({ 'police', 'ambulance', 'mechanic', 'unemployed' })[i % 4 + 1],
        ('{"x":%.2f,"y":%.2f,"z":%.2f,"heading":%.1f}'):format(i * 1.5, -i * 0.75, 30.25, i % 360),
        ('2024-%02d-%02d %02d:%02d:00'):format(i % 12 + 1, i % 28 + 1, i % 24, i % 60),
        i % 50 == 0,
    }
end

CreateThread(function()
    MySQL.ready.await()
    local q = MySQL.query.await

    q('DROP TABLE IF EXISTS bench_users')
    q('DROP TABLE IF EXISTS bench_log')
    q([[CREATE TABLE bench_users (
        id INT AUTO_INCREMENT PRIMARY KEY,
        identifier VARCHAR(64) NOT NULL,
        name VARCHAR(64), money INT, bank BIGINT, job VARCHAR(32),
        position TEXT, last_seen DATETIME, is_admin TINYINT(1),
        created TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
        KEY (identifier)
    )]])
    q([[CREATE TABLE bench_log (
        id INT AUTO_INCREMENT PRIMARY KEY, user_id INT, action VARCHAR(32), amount INT,
        at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
    )]])

    -- Seed: multi-row inserts of 500 rows.
    for base = 0, ROWS - 1, 500 do
        local rows = {}
        for i = 1, 500 do rows[i] = randomUser(base + i) end
        q('INSERT INTO bench_users (identifier, name, money, bank, job, position, last_seen, is_admin) VALUES ?', { rows })
    end

    -- Warm-up, so the JS engine has compiled its hot paths.
    concurrent(3000, function(i, done) MySQL.single('SELECT * FROM bench_users WHERE id = ?', { i % ROWS + 1 }, function() done() end) end)
    concurrent(1000, function(i, done) MySQL.prepare('SELECT * FROM bench_users WHERE id = ?', { i % ROWS + 1 }, function() done() end) end)
    Wait(500)

    print(('==== oxmysql %s, run %s ===='):format(variant, run))

    measure('insert concurrent', 10000, function()
        concurrent(10000, function(i, done)
            MySQL.insert('INSERT INTO bench_log (user_id, action, amount) VALUES (?, ?, ?)', { i % ROWS + 1, 'deposit', i }, function() done() end)
        end)
    end)

    measure('select by id', 20000, function()
        concurrent(20000, function(i, done)
            MySQL.single('SELECT * FROM bench_users WHERE id = ?', { (i * 7919) % ROWS + 1 }, function() done() end)
        end)
    end)

    measure('select by identifier', 10000, function()
        concurrent(10000, function(i, done)
            MySQL.single('SELECT * FROM bench_users WHERE identifier = ?', { ('license:%040x'):format(((i * 31) % ROWS + 1) * 2654435761 % 2 ^ 52) }, function() done() end)
        end)
    end)

    measure('prepare by id', 20000, function()
        concurrent(20000, function(i, done)
            MySQL.prepare('SELECT * FROM bench_users WHERE id = ?', { (i * 7919) % ROWS + 1 }, function() done() end)
        end)
    end)

    measure('scalar', 20000, function()
        concurrent(20000, function(i, done)
            MySQL.scalar('SELECT money FROM bench_users WHERE id = ?', { (i * 104729) % ROWS + 1 }, function() done() end)
        end)
    end)

    measure('update', 5000, function()
        concurrent(5000, function(i, done)
            MySQL.update('UPDATE bench_users SET money = money + ? WHERE id = ?', { 10, (i * 13) % ROWS + 1 }, function() done() end)
        end)
    end)

    measure('named placeholders', 10000, function()
        concurrent(10000, function(i, done)
            MySQL.single('SELECT name, money FROM bench_users WHERE id = :id AND job <> :job', { id = i % ROWS + 1, job = 'none' }, function() done() end)
        end)
    end)

    local rowsRead = 0
    measure('large result 5000 rows', 20 * 5000, function()
        for _ = 1, 20 do
            rowsRead = rowsRead + #q('SELECT * FROM bench_users LIMIT 5000')
        end
        return { rows = rowsRead }
    end)

    measure('large result prepare', 20 * 5000, function()
        for _ = 1, 20 do
            MySQL.prepare.await('SELECT * FROM bench_users WHERE id <= ?', { 5000 })
        end
    end)

    measure('full table 10000 rows', 10 * ROWS, function()
        concurrent(10, function(_, done)
            MySQL.query('SELECT * FROM bench_users', {}, function() done() end)
        end)
    end)

    measure('transactions x5', 1000, function()
        concurrent(1000, function(i, done)
            local id = i % ROWS + 1
            MySQL.transaction({
                { query = 'UPDATE bench_users SET money = money - ? WHERE id = ?', values = { 5, id } },
                { query = 'UPDATE bench_users SET bank = bank + ? WHERE id = ?', values = { 5, id } },
                { query = 'INSERT INTO bench_log (user_id, action, amount) VALUES (?, ?, ?)', values = { id, 'transfer', 5 } },
                { query = 'INSERT INTO bench_log (user_id, action, amount) VALUES (?, ?, ?)', values = { id, 'fee', 1 } },
                { query = 'SELECT money, bank FROM bench_users WHERE id = ?', values = { id } },
            }, function() done() end)
        end)
    end)

    measure('batch prepare insert', 5000, function()
        local sets = {}
        for i = 1, 5000 do sets[i] = { i % ROWS + 1, 'batch', i } end
        MySQL.prepare.await('INSERT INTO bench_log (user_id, action, amount) VALUES (?, ?, ?)', sets)
    end)

    -- One query at a time: the round trip of a single call.
    local lat = {}
    measure('sequential await', 3000, function()
        for i = 1, 3000 do
            local t = clock()
            MySQL.single.await('SELECT * FROM bench_users WHERE id = ?', { i % ROWS + 1 })
            lat[i] = clock() - t
        end
        table.sort(lat)
        return { p50 = lat[1500], p90 = lat[2700], p99 = lat[2970], max = lat[3000] }
    end)

    -- A full server: 128 players each loading, saving and logging.
    measure('mixed 128 players', 128 * 60, function()
        concurrent(128, function(player, done)
            CreateThread(function()
                for step = 1, 20 do
                    local id = (player * 97 + step) % ROWS + 1
                    local user = MySQL.single.await('SELECT * FROM bench_users WHERE id = ?', { id })
                    MySQL.update.await('UPDATE bench_users SET money = ?, position = ?, last_seen = NOW() WHERE id = ?', { (user and user.money or 0) + 1, '{"x":1.0,"y":2.0,"z":3.0}', id })
                    MySQL.insert.await('INSERT INTO bench_log (user_id, action, amount) VALUES (?, ?, ?)', { id, 'save', step })
                end
                done()
            end)
        end)
    end)

    local out = { variant = variant, run = tonumber(run), results = results }
    SaveResourceFile(GetCurrentResourceName(), ('bench-%s-%s.json'):format(variant, run), json.encode(out), -1)
    print('BENCH DONE ' .. variant .. ' ' .. run)
end)
