---
title: Objects
---

# Objects

The natives of `fivers::natives::server` for objects. See [Natives](index.md) for how their parameters and results map to Rust.

## CreateObject {#create_object}

```rust
fn create_object(model_hash: impl HashArg, x: f32, y: f32, z: f32, is_network: bool, net_mission_entity: bool, door_flag: bool) -> i32
fn try_create_object(model_hash: impl HashArg, x: f32, y: f32, z: f32, is_network: bool, net_mission_entity: bool, door_flag: bool) -> Result<i32>
```

Lua: `CreateObject` · Hash: `0x2F7AA05C` · [Documentation](https://docs.fivem.net/natives/?_0x2F7AA05C)

## CreateObjectNoOffset {#create_object_no_offset}

```rust
fn create_object_no_offset(model_hash: impl HashArg, x: f32, y: f32, z: f32, is_network: bool, net_mission_entity: bool, door_flag: bool) -> i32
fn try_create_object_no_offset(model_hash: impl HashArg, x: f32, y: f32, z: f32, is_network: bool, net_mission_entity: bool, door_flag: bool) -> Result<i32>
```

Lua: `CreateObjectNoOffset` · Hash: `0x58040420` · [Documentation](https://docs.fivem.net/natives/?_0x58040420)

## GetAllObjects {#get_all_objects}

```rust
fn get_all_objects<T: DeserializeOwned>() -> T
fn try_get_all_objects<T: DeserializeOwned>() -> Result<T>
```

Lua: `GetAllObjects` · Hash: `0x6886C3FE` · [Documentation](https://docs.fivem.net/natives/?_0x6886C3FE)
