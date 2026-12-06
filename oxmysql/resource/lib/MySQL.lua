-- The MySQL table for Lua resources: `shared_script '@oxmysql/lib/MySQL.lua'`.
--
-- Every method calls the export of the same name with this resource as the
-- invoking resource. `MySQL.query(sql, params, cb)` answers through `cb`;
-- `MySQL.query.await(sql, params)` waits in the current thread and returns
-- the result, or raises the error.

local thisResource = GetCurrentResourceName()
local db = exports.oxmysql

-- `mysql_option 'return_callback_errors'` in the manifest: callbacks also
-- receive the error, as a second argument, instead of it being printed.
local callbackErrors = false
for i = 0, GetNumResourceMetadata(thisResource, 'mysql_option') - 1 do
    if GetResourceMetadata(thisResource, 'mysql_option', i) == 'return_callback_errors' then
        callbackErrors = true
    end
end

-- Queries saved with MySQL.Async.store / MySQL.Sync.store, by number.
local stored = {}

local function isFunction(value)
    local t = type(value)
    return t == 'function' or (t == 'table' and value.__cfx_functionReference ~= nil)
end

-- Checks the arguments and moves a callback given in place of the
-- parameters to its own slot.
local function checkArgs(query, params, cb, isTransaction)
    local queryType = type(query)
    if queryType == 'number' then
        query = stored[query]
        assert(query, 'First argument received invalid query store reference')
    elseif isTransaction then
        if queryType ~= 'table' then
            error(("First argument expected table, received '%s'"):format(query))
        end
    elseif queryType ~= 'string' then
        error(("First argument expected string, received '%s'"):format(query))
    end

    if params ~= nil then
        if type(params) ~= 'table' and type(params) ~= 'function' then
            error(("Second argument expected table or function, received '%s'"):format(params))
        end
        if isFunction(params) then
            params, cb = nil, params
        end
    end

    if cb ~= nil and params ~= nil and type(cb) == 'table' and not cb.__cfx_functionReference then
        error(("Third argument expected function, received '%s'"):format(cb))
    end

    return query, params, cb
end

-- Calls an export and waits for its callback.
local function callAndWait(name, query, params)
    local p = promise.new()
    db[name](nil, query, params, function(result, err)
        if err then
            p:reject(err)
        else
            p:resolve(result)
        end
    end, thisResource, true)
    return Citizen.Await(p)
end

local MySQL = MySQL or {}

-- Methods without a wrapper go straight to the export of that name.
setmetatable(MySQL, {
    __index = function(_, name)
        return function(...)
            return db[name](nil, ...)
        end
    end,
})

local function method(name)
    local isTransaction = name == 'transaction'
    return setmetatable({
        await = function(query, params)
            query, params = checkArgs(query, params, nil, isTransaction)
            return callAndWait(name, query, params)
        end,
    }, {
        __call = function(_, query, params, cb)
            query, params, cb = checkArgs(query, params, cb, isTransaction)
            return db[name](nil, query, params, cb, thisResource, callbackErrors)
        end,
    })
end

for _, name in ipairs({ 'scalar', 'single', 'query', 'insert', 'update', 'prepare', 'transaction', 'rawExecute' }) do
    MySQL[name] = method(name)
end

local function store(query, cb)
    assert(type(query) == 'string', 'The SQL Query must be a string')
    local id = #stored + 1
    stored[id] = query
    if cb then
        return cb(id)
    end
    return id
end

-- The names of mysql-async: MySQL.Async.fetchAll(sql, params, cb) and
-- MySQL.Sync.fetchAll(sql, params).
local legacyNames = {
    fetchAll = 'query',
    fetchScalar = 'scalar',
    fetchSingle = 'single',
    insert = 'insert',
    execute = 'update',
    transaction = 'transaction',
    prepare = 'prepare',
}

MySQL.Async = { store = store }
MySQL.Sync = { store = store }
for legacy, name in pairs(legacyNames) do
    MySQL.Async[legacy] = MySQL[name]
    MySQL.Sync[legacy] = MySQL[name].await
end

local function whenReady(cb)
    while GetResourceState('oxmysql') ~= 'started' do
        Wait(50)
    end
    db.awaitConnection()
    if cb then
        return cb()
    end
    return true
end

-- MySQL.ready(cb) runs cb in a new thread once the database is connected;
-- MySQL.ready.await() waits for it in the current one.
MySQL.ready = setmetatable({ await = whenReady }, {
    __call = function(_, cb)
        Citizen.CreateThreadNow(function()
            whenReady(cb)
        end)
    end,
})

-- Runs several queries on one connection: cb receives a query function,
-- `query(sql, params)`, and returning false rolls everything back.
function MySQL.startTransaction(cb)
    return db:startTransaction(cb, thisResource)
end

_ENV.MySQL = MySQL
