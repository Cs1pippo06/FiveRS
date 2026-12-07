-- Test players for the benchmark, loaded without a client: ids from 10000,
-- with a name and an identifier. Only in the benchmark copy of es_extended.
local FIRST <const> = 10000
local realName, realIdentifier = GetPlayerName, GetPlayerIdentifierByType

local function isBench(id)
    id = tonumber(id)
    return id ~= nil and id >= FIRST and id < FIRST + 100000
end

function GetPlayerName(id)
    if isBench(id) then return ('bench%d'):format(id) end
    return realName(id)
end

function GetPlayerIdentifierByType(id, kind)
    if isBench(id) then return ('%s:bench%d'):format(kind, tonumber(id)) end
    return realIdentifier(id, kind)
end

exports('BenchJoin', function(id)
    Core.PlayerSession.OnPlayerJoined(id)
    local xPlayer = ESX.Players[id]
    if xPlayer then xPlayer.spawned = true end
    return xPlayer ~= nil
end)

exports('BenchDrop', function(id)
    Core.PlayerSession.OnPlayerDropped(id, 'bench')
    return ESX.Players[id] == nil
end)

exports('BenchSaveAll', function()
    local p = promise.new()
    Core.SavePlayers(function(ok) p:resolve(ok) end)
    return Citizen.Await(p)
end)
