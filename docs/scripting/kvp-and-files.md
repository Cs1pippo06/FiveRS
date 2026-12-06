---
title: KVP, files and convars
---

# KVP, files and convars

## KVP

The resource KVP keeps values on the server's disk, per resource, across restarts. The natives are in `fivers::natives::server`, as in Lua:

```rust
use fivers::natives::server as natives;

natives::set_resource_kvp("motd", "Welcome!");
natives::set_resource_kvp_int("visits", 42);

let motd = natives::get_resource_kvp_string("motd");   // Option<String>
let visits = natives::get_resource_kvp_int("visits");  // i32

natives::delete_resource_kvp("motd");
```

`fivers::kvp::keys(prefix)` lists the keys that start with a prefix, in place of the `StartFindKvp` / `FindKvp` / `EndFindKvp` loop:

```rust
for key in fivers::kvp::keys("note:")? {
    println!("{key}");
}
```

To store a struct, encode it as JSON with `serde_json`, as the [notes example](../examples.md) does.

## Resource files

A script has no direct access to the disk. It reads and writes the files of its resource with the natives, as Lua does:

```rust
use fivers::natives::server as natives;

let resource = natives::get_current_resource_name().unwrap_or_default();

let config = natives::load_resource_file(&resource, "config.json");  // Option<String>
natives::save_resource_file(&resource, "backup.json", "{}");
```

When a file name comes from players or other resources, check it before using it: keep to letters, digits, `-` and `_`.

## Convars

```rust
use fivers::natives::server as natives;

let name = natives::get_convar("sv_hostname", "unnamed");     // Option<String>
let slots = natives::get_convar_int("sv_maxclients", 32);
natives::set_convar("shop_open", "true");
```

To react when a convar changes, the [hello example](../examples.md) uses `AddConvarChangeListener` with a `Callback`.
