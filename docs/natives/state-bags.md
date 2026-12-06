---
title: State bags
---

# State bags

The natives of `fivers::natives::server` for state bags. See [Natives](index.md) for how their parameters and results map to Rust.

## AddStateBagChangeHandler {#add_state_bag_change_handler}

```rust
fn add_state_bag_change_handler(key_filter: impl StrArg, bag_filter: impl StrArg, handler: impl FuncArg) -> i32
fn try_add_state_bag_change_handler(key_filter: impl StrArg, bag_filter: impl StrArg, handler: impl FuncArg) -> Result<i32>
```

Lua: `AddStateBagChangeHandler` · Hash: `0x5BA35AAF` · [Documentation](https://docs.fivem.net/natives/?_0x5BA35AAF)

## EnsureEntityStateBag {#ensure_entity_state_bag}

```rust
fn ensure_entity_state_bag(entity: impl EntityArg)
fn try_ensure_entity_state_bag(entity: impl EntityArg) -> Result<()>
```

Lua: `EnsureEntityStateBag` · Hash: `0x3BB78F05` · [Documentation](https://docs.fivem.net/natives/?_0x3BB78F05)

## GetEntityFromStateBagName {#get_entity_from_state_bag_name}

```rust
fn get_entity_from_state_bag_name(bag_name: impl StrArg) -> i32
fn try_get_entity_from_state_bag_name(bag_name: impl StrArg) -> Result<i32>
```

Lua: `GetEntityFromStateBagName` · Hash: `0x4BDF1867` · [Documentation](https://docs.fivem.net/natives/?_0x4BDF1867)

## GetPlayerFromStateBagName {#get_player_from_state_bag_name}

```rust
fn get_player_from_state_bag_name(bag_name: impl StrArg) -> i32
fn try_get_player_from_state_bag_name(bag_name: impl StrArg) -> Result<i32>
```

Lua: `GetPlayerFromStateBagName` · Hash: `0xA56135E0` · [Documentation](https://docs.fivem.net/natives/?_0xA56135E0)

## GetStateBagKeys {#get_state_bag_keys}

```rust
fn get_state_bag_keys<T: DeserializeOwned>(bag_name: impl StrArg) -> T
fn try_get_state_bag_keys<T: DeserializeOwned>(bag_name: impl StrArg) -> Result<T>
```

Lua: `GetStateBagKeys` · Hash: `0x78D864C7` · [Documentation](https://docs.fivem.net/natives/?_0x78D864C7)

## GetStateBagValue {#get_state_bag_value}

```rust
fn get_state_bag_value<T: DeserializeOwned>(bag_name: impl StrArg, key: impl StrArg) -> T
fn try_get_state_bag_value<T: DeserializeOwned>(bag_name: impl StrArg, key: impl StrArg) -> Result<T>
```

Lua: `GetStateBagValue` · Hash: `0x637F4C75` · [Documentation](https://docs.fivem.net/natives/?_0x637F4C75)

## RemoveStateBagChangeHandler {#remove_state_bag_change_handler}

```rust
fn remove_state_bag_change_handler(cookie: i32)
fn try_remove_state_bag_change_handler(cookie: i32) -> Result<()>
```

Lua: `RemoveStateBagChangeHandler` · Hash: `0xD36BE661` · [Documentation](https://docs.fivem.net/natives/?_0xD36BE661)

## SetStateBagValue {#set_state_bag_value}

```rust
fn set_state_bag_value(bag_name: impl StrArg, key_name: impl StrArg, value_data: impl AsRef<[u8]>, replicated: bool)
fn try_set_state_bag_value(bag_name: impl StrArg, key_name: impl StrArg, value_data: impl AsRef<[u8]>, replicated: bool) -> Result<()>
```

Lua: `SetStateBagValue` · Hash: `0x8D50E33A` · [Documentation](https://docs.fivem.net/natives/?_0x8D50E33A)

## StateBagHasKey {#state_bag_has_key}

```rust
fn state_bag_has_key(bag_name: impl StrArg, key: impl StrArg) -> bool
fn try_state_bag_has_key(bag_name: impl StrArg, key: impl StrArg) -> Result<bool>
```

Lua: `StateBagHasKey` · Hash: `0x12A330` · [Documentation](https://docs.fivem.net/natives/?_0x12A330)
