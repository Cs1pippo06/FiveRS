---
title: Convars
---

# Convars

The natives of `fivers::natives::server` for convars. See [Natives](index.md) for how their parameters and results map to Rust.

## AddConvarChangeListener {#add_convar_change_listener}

```rust
fn add_convar_change_listener(con_var_filter: impl StrArg, handler: impl FuncArg) -> i32
fn try_add_convar_change_listener(con_var_filter: impl StrArg, handler: impl FuncArg) -> Result<i32>
```

Lua: `AddConvarChangeListener` · Hash: `0xAB7F7241` · [Documentation](https://docs.fivem.net/natives/?_0xAB7F7241)

## GetConvar {#get_convar}

```rust
fn get_convar(var_name: impl StrArg, default_: impl StrArg) -> Option<String>
fn try_get_convar(var_name: impl StrArg, default_: impl StrArg) -> Result<Option<String>>
```

Lua: `GetConvar` · Hash: `0x6CCD2564` · [Documentation](https://docs.fivem.net/natives/?_0x6CCD2564)

## GetConvarBool {#get_convar_bool}

```rust
fn get_convar_bool(var_name: impl StrArg, default_value: bool) -> bool
fn try_get_convar_bool(var_name: impl StrArg, default_value: bool) -> Result<bool>
```

Lua: `GetConvarBool` · Hash: `0x7E8EBFE5` · [Documentation](https://docs.fivem.net/natives/?_0x7E8EBFE5)

## GetConvarFloat {#get_convar_float}

```rust
fn get_convar_float(var_name: impl StrArg, default_value: f32) -> f32
fn try_get_convar_float(var_name: impl StrArg, default_value: f32) -> Result<f32>
```

Lua: `GetConvarFloat` · Hash: `0x9E666D` · [Documentation](https://docs.fivem.net/natives/?_0x9E666D)

## GetConvarInt {#get_convar_int}

```rust
fn get_convar_int(var_name: impl StrArg, default_: i32) -> i32
fn try_get_convar_int(var_name: impl StrArg, default_: i32) -> Result<i32>
```

Lua: `GetConvarInt` · Hash: `0x935C0AB2` · [Documentation](https://docs.fivem.net/natives/?_0x935C0AB2)

## RemoveConvarChangeListener {#remove_convar_change_listener}

```rust
fn remove_convar_change_listener(cookie: i32)
fn try_remove_convar_change_listener(cookie: i32) -> Result<()>
```

Lua: `RemoveConvarChangeListener` · Hash: `0xEAC49841` · [Documentation](https://docs.fivem.net/natives/?_0xEAC49841)

## SetConvar {#set_convar}

```rust
fn set_convar(var_name: impl StrArg, value: impl StrArg)
fn try_set_convar(var_name: impl StrArg, value: impl StrArg) -> Result<()>
```

Lua: `SetConvar` · Hash: `0x341B16D2` · [Documentation](https://docs.fivem.net/natives/?_0x341B16D2)

## SetConvarReplicated {#set_convar_replicated}

```rust
fn set_convar_replicated(var_name: impl StrArg, value: impl StrArg)
fn try_set_convar_replicated(var_name: impl StrArg, value: impl StrArg) -> Result<()>
```

Lua: `SetConvarReplicated` · Hash: `0xF292858C` · [Documentation](https://docs.fivem.net/natives/?_0xF292858C)

## SetConvarServerInfo {#set_convar_server_info}

```rust
fn set_convar_server_info(var_name: impl StrArg, value: impl StrArg)
fn try_set_convar_server_info(var_name: impl StrArg, value: impl StrArg) -> Result<()>
```

Lua: `SetConvarServerInfo` · Hash: `0x9338D547` · [Documentation](https://docs.fivem.net/natives/?_0x9338D547)
