-- SPDX-License-Identifier: GPL-3.0-only
-- In place of shared/main.lua: the Rust modules give the shared object, on
-- the server and on the client, so this table stays inside the resource.

ESX = {}

-- backwards compatibility (DO NOT TOUCH !)
Config.OxInventory = Config.CustomInventory == "ox"
