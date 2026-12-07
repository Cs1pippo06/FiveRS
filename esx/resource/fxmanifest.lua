-- SPDX-License-Identifier: GPL-3.0-only
-- Copyright (C) 2022-2026 ESX Framework

-- es_extended in Rust (FiveRS). The Lua scripts keep the configuration, the
-- locales, the shared modules and esx_lib. On the server, es_extended.wasm
-- runs the players, the jobs, the items and saving; on the game client,
-- client.wasm runs the player data, spawning, the inventory, the vehicle
-- and weapon tracking, the menus and the rest of the client modules.

fx_version 'cerulean'

game 'gta5'
author 'ESX-Framework'
description 'The Core resource that provides the functionalities for all other resources.'
lua54 'yes'
version '1.16.3'

shared_scripts {
    '@esx_lib/imports.lua',
    'locale.lua',

    'shared/config/main.lua',
    'shared/config/weapons.lua',
    'shared/config/adjustments.lua',

    'shared/fivers_main.lua',
    'shared/functions.lua',
    'shared/modules/*.lua',
    'shared/compat.lua',
}

server_scripts {
    '@oxmysql/lib/MySQL.lua',
    '@esx_lib/imports/catalog/bootstrap.lua',
    'shared/config/logs.lua',

    'server/fivers_bridge.lua',
    'server/compat.lua',

    'es_extended.wasm',
}

client_scripts {
    'client/main.lua',
    'client/compat.lua',
    'client/fivers_bridge.lua',

    -- Last: the bridge loads client.wasm, which asks the Lua part above for
    -- the configuration and esx_lib.
    'fivers-client.js',
}

fivers_client_script 'client.wasm'

ui_page {
    'html/ui.html',
}

files {
    'imports.lua',
    'locales/*.lua',
    'locale.js',
    'html/ui.html',

    'html/css/app.css',

    'html/js/mustache.min.js',
    'html/js/wrapper.js',
    'html/js/app.js',

    'html/fonts/pdown.ttf',
    'html/fonts/bankgothic.ttf',
    'client/imports/*.lua',
    'client.wasm',
}

dependencies {
    'esx_lib',
    '/native:0x6AE51D4B',
    '/native:0xA61C8FC6',
    'oxmysql',
}
