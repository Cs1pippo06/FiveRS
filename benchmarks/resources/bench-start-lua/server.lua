-- What a small script does when it starts: an event handler and an export.
AddEventHandler('bench:start:lua', function(value) end)

exports('ping', function()
    return 'pong'
end)
