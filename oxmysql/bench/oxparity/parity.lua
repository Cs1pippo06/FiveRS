-- Runs the same calls on whichever oxmysql is installed and writes every
-- result, serialized with its exact Lua types, to out-<variant>.txt.

local variant = GetConvar('parity_variant', 'unknown')
local lines = {}

local function dump(v, depth)
    depth = depth or 0
    if depth > 6 then return '<deep>' end
    local t = type(v)
    if t == 'nil' then return 'nil' end
    if t == 'boolean' then return tostring(v) end
    if t == 'number' then
        if math.type(v) == 'integer' then return 'i' .. v end
        if v ~= v then return 'NaN' end
        return ('f%.17g'):format(v)
    end
    if t == 'string' then return ('%q'):format(v) end
    if t == 'table' then
        local keys = {}
        for k in pairs(v) do keys[#keys + 1] = k end
        table.sort(keys, function(a, b)
            local ta, tb = type(a), type(b)
            if ta ~= tb then return ta < tb end
            return a < b
        end)
        local parts = {}
        for _, k in ipairs(keys) do
            local ks = type(k) == 'number' and ('[' .. dump(k) .. ']') or tostring(k)
            parts[#parts + 1] = ks .. '=' .. dump(v[k], depth + 1)
        end
        return '{' .. table.concat(parts, ', ') .. '}'
    end
    return '<' .. t .. '>'
end

local function record(name, ...)
    local n = select('#', ...)
    local parts = {}
    for i = 1, n do parts[i] = dump((select(i, ...))) end
    lines[#lines + 1] = name .. ' = ' .. table.concat(parts, ' | ')
end

-- Runs fn and records its results, or its error.
local function try(name, fn)
    local results = table.pack(pcall(fn))
    if results[1] then
        record(name, table.unpack(results, 2, results.n))
    else
        local err = tostring(results[2]):gsub('^.-:%d+: ', '')
        record(name .. ' ERROR', err)
    end
end

-- Calls an export with a callback and waits for it.
local function viaCallback(fn)
    local p = promise.new()
    fn(function(...) p:resolve(table.pack(...)) end)
    local r = Citizen.Await(p)
    return table.unpack(r, 1, r.n)
end

local events = {}
AddEventHandler('oxmysql:error', function(data)
    events[#events + 1] = { name = 'error', query = data.query, parameters = data.parameters, message = data.message, resource = data.resource, err = data.err }
end)
AddEventHandler('oxmysql:transaction-error', function(data)
    events[#events + 1] = { name = 'transaction-error', query = data.query, parameters = data.parameters, message = data.message, resource = data.resource, err = data.err }
end)

local schema = [[
CREATE TABLE parity (
  id INT AUTO_INCREMENT PRIMARY KEY,
  t_tiny1 TINYINT(1), t_tiny TINYINT, t_utiny TINYINT UNSIGNED, t_small SMALLINT, t_med MEDIUMINT,
  t_int INT, t_uint INT UNSIGNED, t_big BIGINT, t_ubig BIGINT UNSIGNED,
  t_float FLOAT, t_double DOUBLE, t_dec DECIMAL(10,3),
  t_char CHAR(5), t_varchar VARCHAR(100), t_text TEXT, t_blob BLOB, t_varbin VARBINARY(10), t_bin BINARY(3),
  t_date DATE, t_datetime DATETIME, t_datetime3 DATETIME(3), t_ts TIMESTAMP NULL, t_time TIME, t_year YEAR,
  t_bit1 BIT(1), t_bit8 BIT(8), t_enum ENUM('a','b'), t_set SET('x','y'), t_json JSON
)]]

local insertRow = [[INSERT INTO parity (t_tiny1, t_tiny, t_utiny, t_small, t_med, t_int, t_uint, t_big, t_ubig,
  t_float, t_double, t_dec, t_char, t_varchar, t_text, t_blob, t_varbin, t_bin, t_date, t_datetime, t_datetime3,
  t_ts, t_time, t_year, t_bit1, t_bit8, t_enum, t_set, t_json) VALUES ]]

CreateThread(function()
    MySQL.ready.await()
    local q = MySQL.query.await

    q('DROP TABLE IF EXISTS parity')
    q(schema)
    q(insertRow .. [[(1, -5, 200, -300, 70000, 2147483647, 4294967295, 9007199254740993, 18446744073709551615,
      1.1, 3.14159, 12.345, 'ab', 'h\'llo "q" \\s', 'text', X'0001FF', X'0102', X'414243', '2024-01-15',
      '2024-07-01 13:45:10', '2024-07-01 13:45:10.123', '2024-01-15 08:00:00', '-12:30:05', 2024,
      b'1', b'10100101', 'b', 'x,y', '{"a":1}')]])
    q('INSERT INTO parity (id) VALUES (2)')
    q(insertRow .. [[(0, -128, 0, 0, 0, -2147483648, 0, -5000000000, 5000000000, 0, -0.5, -0.001, '', '', '',
      X'', X'', X'000000', '1970-01-02', '1999-12-31 23:59:59', '2000-01-01 00:00:00.999', NULL, '00:00:00', 1901,
      b'0', b'0', 'a', '', '[]')]])

    -- Text protocol (query, single, scalar, insert, update).
    try('query all', function() return q('SELECT * FROM parity ORDER BY id') end)
    try('single', function() return MySQL.single.await('SELECT * FROM parity WHERE id = ?', { 1 }) end)
    try('single none', function() return MySQL.single.await('SELECT * FROM parity WHERE id = ?', { 99 }) end)
    try('scalar', function() return MySQL.scalar.await('SELECT t_int FROM parity WHERE id = ?', { 1 }) end)
    try('scalar null', function() return MySQL.scalar.await('SELECT t_int FROM parity WHERE id = 2') end)
    try('scalar none', function() return MySQL.scalar.await('SELECT t_int FROM parity WHERE id = 99') end)
    try('scalar zero', function() return MySQL.scalar.await('SELECT 0') end)
    try('insert', function() return MySQL.insert.await('INSERT INTO parity (t_int) VALUES (?)', { 7 }) end)
    try('update', function() return MySQL.update.await('UPDATE parity SET t_int = ? WHERE id >= ?', { 7, 3 }) end)
    try('update header', function() return q('UPDATE parity SET t_int = 8 WHERE id = 4') end)
    try('insert header', function() return q('INSERT INTO parity (t_small) VALUES (1)') end)
    try('expressions', function() return q("SELECT 1 AS b, 2 AS a, 3 AS `1`, 1.5 AS f, NULL AS n, 'x' AS s, 1 AS x, 2 AS x, 9007199254740993 AS big, -2.5e-7 AS tiny, 1e21 AS huge, 4294967296 AS i33") end)
    try('select no rows', function() return q('SELECT * FROM parity WHERE id = 99') end)
    try('select variables', function() return q('SELECT @@autocommit AS ac, CAST(1 AS UNSIGNED) AS u, CAST(-1 AS SIGNED) AS s') end)

    -- Parameters placed in the text.
    try('params types', function() return q('SELECT ? AS a, ? AS b, ? AS c, ? AS d, ? AS e, ? AS f, ? AS g, ? AS h', { 1, 2.5, 'it\'s "q" \\ \n', true, false, 2.0, 1e21, -0.0 }) end)
    try('params nil', function() return q('SELECT ? AS a, ? AS b', { nil, 5 }) end)
    try('params missing', function() return q('SELECT ? AS a, ? AS b', { 1 }) end)
    try('params extra', function() return q('SELECT ? AS a', { 1, 2 }) end)
    try('params list', function() return q('SELECT * FROM parity WHERE id IN (?) ORDER BY id', { { 1, 3 } }) end)
    try('params unicode', function() return q('SELECT ? AS u', { 'àèìòù ☃ 😀' }) end)
    try('params table keys', function() return q('SELECT ? AS a, ? AS b', { [2] = 'second', [1] = 'first' }) end)
    try('named', function() return q('SELECT :a AS a, @b AS b, :a AS again', { a = 1, b = 'two' }) end)
    try('named prefixed', function() return q('SELECT :a AS a', { ['@a'] = 3 }) end)
    try('named quoted', function() return q("SELECT ':a' AS lit, :a AS a", { a = 4 }) end)
    try('named missing', function() return q('SELECT :zz AS z', { a = 1 }) end)
    try('identifier', function() return q('SELECT ?? FROM parity WHERE id = 1', { 't_int' }) end)

    -- Prepared statements (binary protocol).
    local prep = MySQL.prepare.await
    try('prepare one value', function() return prep('SELECT t_int FROM parity WHERE id = ?', { 1 }) end)
    try('prepare one row', function() return prep('SELECT id, t_int FROM parity WHERE id = ?', { 1 }) end)
    try('prepare rows', function() return prep('SELECT * FROM parity WHERE id < ? ORDER BY id', { 3 }) end)
    try('prepare all types', function() return prep('SELECT * FROM parity WHERE id = ?', { 1 }) end)
    try('prepare edge types', function() return prep('SELECT * FROM parity WHERE id = ?', { 3 }) end)
    try('prepare null row', function() return prep('SELECT * FROM parity WHERE id = ?', { 2 }) end)
    try('prepare none', function() return prep('SELECT t_int FROM parity WHERE id = ?', { 99 }) end)
    try('prepare insert', function() return prep('INSERT INTO parity (t_int) VALUES (?)', { 11 }) end)
    try('prepare update', function() return prep('UPDATE parity SET t_small = ? WHERE id = ?', { 5, 1 }) end)
    try('prepare batch', function() return prep('INSERT INTO parity (t_int) VALUES (?)', { { 21 }, { 22 }, { 23 } }) end)
    try('prepare table keys', function() return prep('SELECT ? AS a, ? AS b', { [1] = 'x', [2] = 'y' }) end)
    try('prepare params', function() return prep('SELECT ? AS a, ? AS b, ? AS c, ? AS d', { 1, 'str', 1.5, true }) end)
    try('rawExecute', function() return MySQL.rawExecute.await('SELECT id, t_int FROM parity WHERE id = ?', { 1 }) end)
    try('rawExecute rows', function() return MySQL.rawExecute.await('SELECT id FROM parity WHERE id < ? ORDER BY id', { 3 }) end)
    try('rawExecute insert', function() return MySQL.rawExecute.await('INSERT INTO parity (t_int) VALUES (?)', { 31 }) end)

    -- Transactions.
    try('transaction strings', function() return MySQL.transaction.await({ 'INSERT INTO parity (t_int) VALUES (?)', 'UPDATE parity SET t_small = ? WHERE t_int = 41' }, { 41 }) end)
    try('transaction objects', function() return MySQL.transaction.await({ { query = 'INSERT INTO parity (t_int) VALUES (?)', values = { 51 } }, { query = 'INSERT INTO parity (t_int) VALUES (:v)', parameters = { v = 52 } } }) end)
    try('transaction pairs', function() return MySQL.transaction.await({ { 'INSERT INTO parity (t_int) VALUES (?)', { 61 } }, { 'INSERT INTO parity (t_int) VALUES (?)', { 62 } } }) end)
    try('transaction fail', function() return MySQL.transaction.await({ 'INSERT INTO parity (t_int) VALUES (71)', 'INSERT INTO nope VALUES (1)' }) end)
    try('transaction fail rolled back', function() return MySQL.scalar.await('SELECT COUNT(*) FROM parity WHERE t_int = 71') end)
    try('startTransaction commit', function()
        return MySQL.startTransaction(function(query)
            local id = query('INSERT INTO parity (t_int) VALUES (?)', { 81 })
            local rows = query('SELECT t_int FROM parity WHERE t_int = ?', { 81 })
            record('startTransaction inner', id, rows)
        end)
    end)
    try('startTransaction rollback', function()
        return MySQL.startTransaction(function(query)
            query('INSERT INTO parity (t_int) VALUES (?)', { 91 })
            return false
        end)
    end)
    try('startTransaction counts', function() return MySQL.scalar.await('SELECT COUNT(*) FROM parity WHERE t_int IN (81, 91)') end)

    -- Errors.
    try('syntax error', function() return q('SELEC 1') end)
    try('missing table', function() return MySQL.single.await('SELECT * FROM nope WHERE id = ?', { 1 }) end)
    try('bad query type', function() return exports.oxmysql:query_async(5) end)
    try('prepare error', function() return prep('SELECT * FROM nope WHERE id = ?', { 1 }) end)

    -- Exports, aliases and the legacy tables.
    try('isReady', function() return exports.oxmysql:isReady() end)
    try('query_async', function() return exports.oxmysql:query_async('SELECT 1 AS a') end)
    try('scalarSync', function() return exports.oxmysql:scalarSync('SELECT ? + 1', { 1 }) end)
    try('callback query', function() return viaCallback(function(cb) exports.oxmysql:query('SELECT 2 AS b', {}, cb) end) end)
    try('callback no params', function() return viaCallback(function(cb) exports.oxmysql:scalar('SELECT 3', cb) end) end)
    try('ghmattimysql execute', function() return viaCallback(function(cb) exports.ghmattimysql:execute('SELECT ? AS g', { 'h' }, cb) end) end)
    try('ghmattimysql scalarSync', function() return exports.ghmattimysql:scalarSync('SELECT 4') end)
    try('mysql-async fetch_all', function() return viaCallback(function(cb) exports['mysql-async']:mysql_fetch_all('SELECT 5 AS m', {}, cb) end) end)
    try('mysql-async insert', function() return viaCallback(function(cb) exports['mysql-async']:mysql_insert('INSERT INTO parity (t_int) VALUES (?)', { 100 }, cb) end) end)
    try('Sync.fetchAll', function() return MySQL.Sync.fetchAll('SELECT ? AS s', { 'sync' }) end)
    try('Async.fetchScalar', function() return viaCallback(function(cb) MySQL.Async.fetchScalar('SELECT 6', {}, cb) end) end)
    try('store', function()
        local id = MySQL.Async.store('SELECT ? AS stored')
        return MySQL.query.await(id, { 'yes' })
    end)
    try('store export', function() return viaCallback(function(cb) exports.oxmysql:store('SELECT 1', cb) end) end)
    try('final table', function() return q('SELECT id, t_int, t_small FROM parity ORDER BY id') end)

    Wait(200)
    for i, e in ipairs(events) do record('event ' .. i, e) end

    SaveResourceFile(GetCurrentResourceName(), 'out-' .. variant .. '.txt', table.concat(lines, '\n') .. '\n', -1)
    print('PARITY DONE ' .. variant .. ' (' .. #lines .. ' lines)')
end)
