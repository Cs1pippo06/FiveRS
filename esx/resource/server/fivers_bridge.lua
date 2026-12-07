-- SPDX-License-Identifier: GPL-3.0-only
-- What the Rust module of es_extended takes from Lua: the configuration and
-- the locales, the ESX functions of the shared modules and of esx_lib, and
-- the callback system of esx_lib. The module runs everything else.

ESX.OneSync = ESX.OneSync or {}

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
        schema = function(name, ...)
            return xLib.schema[name](...)
        end,
        normalizePlate = function(plate)
            return xLib.vehiclePlate.normalize(plate)
        end,
        callback = {
            registerCompat = function(name, cb, owner)
                return xLib.callback.registerCompat(name, cb, owner)
            end,
            trigger = function(name, player, cb, ...)
                return xLib.callback(name, player, cb, ...)
            end,
            await = function(name, player, ...)
                return xLib.callback.await(name, player, ...)
            end,
            isValid = function(name)
                return xLib.isCallbackValid(name)
            end,
        },
        catalogReady = function()
            return ESXCatalog.awaitReady()
        end,
        isEnhanced = xLib.isEnhanced(),
        version = GetResourceMetadata(GetCurrentResourceName(), "version", 0),
    }
end)
