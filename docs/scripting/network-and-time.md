---
title: TCP and local time
---

# TCP and local time

## TCP connections

A script can open TCP connections, for a database, a cache or another service, to the addresses that the server owner allows. The list is the convar `wasm_allowConnect`, empty by default, so a script connects nowhere until the owner adds its address ([Configuration](../server/configuration.md)):

```cfg
set wasm_allowConnect "127.0.0.1:3306"
```

`fivers::net::TcpStream` connects, reads and writes without ever blocking the server:

```rust
use fivers::net::TcpStream;

async fn ping() -> fivers::Result<String> {
    let mut stream = TcpStream::connect("127.0.0.1:6379")?;   // returns at once
    stream.write_all(b"PING\r\n").await?;
    let mut reply = [0u8; 64];
    let count = stream.read(&mut reply).await?;               // 0: the server closed it
    Ok(String::from_utf8_lossy(&reply[..count]).into_owned())
}
```

- `connect` returns at once. Resolving the name and connecting go on in the background; data written meanwhile is sent once the connection is made, and a failure is the error of the next read or write.
- `read` waits for data and `write_all` waits while 16 MiB are queued already. `try_read` and `try_write` never wait.
- Dropping the stream closes the connection; so does stopping the resource.
- The connections run on the event loop of the server's main thread, and the runtime ticks the resource as soon as data arrives: a reply is handled in the same iteration of the server loop, not at the next 50 ms tick.

An address that is not in the list fails with `connecting to <address> is not allowed: add it to the convar wasm_allowConnect`. The limits are in the [ABI reference](../reference/abi.md#tcp): 64 connections per resource, and at most 16 MiB buffered each way on each.

[FiveRS oxmysql](https://github.com/Cs1pippo06/FiveRS/tree/main/oxmysql), a complete MySQL and MariaDB driver that replaces oxmysql, is built on these connections: see its numbers in [Performance](../performance.md#oxmysql).

## Local time

The clocks of a script are in UTC. Lua's `os.date` and JS's `Date` use the local time of the server, and so does MySQL for `DATETIME` values. `fivers::time` converts as they do:

```rust
use fivers::time;

let now = std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .unwrap()
    .as_secs() as i64;
let offset = time::local_offset(now);           // seconds east of UTC, summer time included
let local = now + i64::from(offset);            // the local wall clock, in seconds
assert_eq!(time::local_to_unix(local), now);    // and back
```

`local_offset(unix_seconds)` gives the offset at any moment, so a date in July and one in January get their own. `local_to_unix(local_seconds)` turns a local date and time into Unix time, as `os.time` in Lua does.
