fx_version 'cerulean'
game 'common'
lua54 'yes'
description 'Heavy load benchmark of the oxmysql variants'
dependency 'oxmysql'
server_scripts { '@oxmysql/lib/MySQL.lua', 'bench.lua' }
