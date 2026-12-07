-- SPDX-License-Identifier: GPL-3.0-only
-- What the Rust client module of es_extended takes from Lua: the
-- configuration and the locales, the ESX functions of the shared modules and
-- of esx_lib (client/compat.lua), and the parts of esx_lib that the client
-- modules use. The module runs everything else.

exports("fiversBridge", function()
    return {
        config = Config,
        esx = ESX,
        translate = function(...)
            return TranslateCap(...)
        end,
        translateLower = function(...)
            return Translate(...)
        end,
        callback = {
            trigger = function(name, cb, ...)
                return xLib.callback(name, false, cb, ...)
            end,
            await = function(name, ...)
                return xLib.callback.await(name, false, ...)
            end,
            registerCompat = function(name, cb, owner)
                return xLib.callback.registerCompat(name, cb, owner)
            end,
            isValid = function(name)
                return xLib.isCallbackValid(name)
            end,
        },
        lib = {
            requestModel = function(model)
                return xLib.streaming.requestModel(model)
            end,
            requestAnimDict = function(dict)
                return xLib.streaming.requestAnimDict(dict)
            end,
            requestWeaponAsset = function(hash)
                return xLib.streaming.requestWeaponAsset(hash)
            end,
            nuiSend = function(data)
                return xLib.nui.send(data)
            end,
            deleteObject = function(object)
                return xLib.game.deleteObject(object)
            end,
            spawnLocalObject = function(model, coords, cb)
                return xLib.game.spawnLocalObject(model, coords, cb)
            end,
            getClosestPlayer = function(coords)
                return xLib.game.getClosestPlayer(coords)
            end,
            setVehicleProperties = function(vehicle, properties)
                return xLib.game.setVehicleProperties(vehicle, properties)
            end,
            startPointsLoop = function()
                return xLib.points.startLoop()
            end,
            -- Reading xLib.cache starts its loop, as actions.lua does when
            -- it loads.
            cache = function()
                return xLib.cache.ped, xLib.cache.weapon
            end,
            getAllVehicleModels = function()
                if type(GetAllVehicleModels) ~= "function" then
                    return false
                end
                return GetAllVehicleModels()
            end,
        },
    }
end)
