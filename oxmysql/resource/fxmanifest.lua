fx_version 'cerulean'
game 'common'
lua54 'yes'

name 'oxmysql'
author 'Cs1pippo06'
description 'MySQL and MariaDB for FXServer, written in Rust with FiveRS: a drop-in replacement of oxmysql'
version '0.1.1'

server_script 'oxmysql.wasm'

files {
    'lib/MySQL.lua',
}

provide 'mysql-async'
provide 'ghmattimysql'

convar_category 'OxMySQL' {
    'Configuration',
    {
        { 'Connection string', 'mysql_connection_string', 'CV_STRING', 'mysql://user:password@localhost/database' },
        { 'Debug', 'mysql_debug', 'CV_BOOL', 'false' }
    }
}
