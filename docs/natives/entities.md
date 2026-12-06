---
title: Entities
---

# Entities

The natives of `fivers::natives::server` for entities. See [Natives](index.md) for how their parameters and results map to Rust.

## ApplyForceToEntity {#apply_force_to_entity}

```rust
fn apply_force_to_entity(entity: impl EntityArg, force_type: i32, x: f32, y: f32, z: f32, off_x: f32, off_y: f32, off_z: f32, n_component: i32, b_local_force: bool, b_local_offset: bool, b_scale_by_mass: bool, b_play_audio: bool, b_scale_by_time_warp: bool)
fn try_apply_force_to_entity(entity: impl EntityArg, force_type: i32, x: f32, y: f32, z: f32, off_x: f32, off_y: f32, off_z: f32, n_component: i32, b_local_force: bool, b_local_offset: bool, b_scale_by_mass: bool, b_play_audio: bool, b_scale_by_time_warp: bool) -> Result<()>
```

Lua: `ApplyForceToEntity` · Hash: `0xC1C0855A` · [Documentation](https://docs.fivem.net/natives/?_0xC1C0855A)

## DeleteEntity {#delete_entity}

```rust
fn delete_entity(entity: impl EntityArg)
fn try_delete_entity(entity: impl EntityArg) -> Result<()>
```

Lua: `DeleteEntity` · Hash: `0xFAA3D236` · [Documentation](https://docs.fivem.net/natives/?_0xFAA3D236)

## DoesEntityExist {#does_entity_exist}

```rust
fn does_entity_exist(entity: impl EntityArg) -> bool
fn try_does_entity_exist(entity: impl EntityArg) -> Result<bool>
```

Lua: `DoesEntityExist` · Hash: `0x3AC90869` · [Documentation](https://docs.fivem.net/natives/?_0x3AC90869)

## FreezeEntityPosition {#freeze_entity_position}

```rust
fn freeze_entity_position(entity: impl EntityArg, toggle: bool)
fn try_freeze_entity_position(entity: impl EntityArg, toggle: bool) -> Result<()>
```

Lua: `FreezeEntityPosition` · Hash: `0x65C16D57` · [Documentation](https://docs.fivem.net/natives/?_0x65C16D57)

## GetEntitiesInRadius {#get_entities_in_radius}

```rust
fn get_entities_in_radius<T: DeserializeOwned>(x: f32, y: f32, z: f32, radius: f32, entity_type: i32, sort_by_distance: bool, models: &(impl Serialize + ?Sized)) -> T
fn try_get_entities_in_radius<T: DeserializeOwned>(x: f32, y: f32, z: f32, radius: f32, entity_type: i32, sort_by_distance: bool, models: &(impl Serialize + ?Sized)) -> Result<T>
```

Lua: `GetEntitiesInRadius` · Hash: `0xDFFBA12F` · [Documentation](https://docs.fivem.net/natives/?_0xDFFBA12F)

## GetEntityAttachedTo {#get_entity_attached_to}

```rust
fn get_entity_attached_to(entity: impl EntityArg) -> i32
fn try_get_entity_attached_to(entity: impl EntityArg) -> Result<i32>
```

Lua: `GetEntityAttachedTo` · Hash: `0xFE1589F9` · [Documentation](https://docs.fivem.net/natives/?_0xFE1589F9)

## GetEntityCollisionDisabled {#get_entity_collision_disabled}

```rust
fn get_entity_collision_disabled(entity: impl EntityArg) -> bool
fn try_get_entity_collision_disabled(entity: impl EntityArg) -> Result<bool>
```

Lua: `GetEntityCollisionDisabled` · Hash: `0xE8C0C629` · [Documentation](https://docs.fivem.net/natives/?_0xE8C0C629)

## GetEntityCoords {#get_entity_coords}

```rust
fn get_entity_coords(entity: impl EntityArg) -> Vector3
fn try_get_entity_coords(entity: impl EntityArg) -> Result<Vector3>
```

Lua: `GetEntityCoords` · Hash: `0x1647F1CB` · [Documentation](https://docs.fivem.net/natives/?_0x1647F1CB)

## GetEntityHeading {#get_entity_heading}

```rust
fn get_entity_heading(entity: impl EntityArg) -> f32
fn try_get_entity_heading(entity: impl EntityArg) -> Result<f32>
```

Lua: `GetEntityHeading` · Hash: `0x972CC383` · [Documentation](https://docs.fivem.net/natives/?_0x972CC383)

## GetEntityHealth {#get_entity_health}

```rust
fn get_entity_health(entity: impl EntityArg) -> i32
fn try_get_entity_health(entity: impl EntityArg) -> Result<i32>
```

Lua: `GetEntityHealth` · Hash: `0x8E3222B7` · [Documentation](https://docs.fivem.net/natives/?_0x8E3222B7)

## GetEntityMaxHealth {#get_entity_max_health}

```rust
fn get_entity_max_health(entity: impl EntityArg) -> i32
fn try_get_entity_max_health(entity: impl EntityArg) -> Result<i32>
```

Lua: `GetEntityMaxHealth` · Hash: `0xC7AE6AA1` · [Documentation](https://docs.fivem.net/natives/?_0xC7AE6AA1)

## GetEntityModel {#get_entity_model}

```rust
fn get_entity_model(entity: impl EntityArg) -> u32
fn try_get_entity_model(entity: impl EntityArg) -> Result<u32>
```

Lua: `GetEntityModel` · Hash: `0xDAFCB3EC` · [Documentation](https://docs.fivem.net/natives/?_0xDAFCB3EC)

## GetEntityOrphanMode {#get_entity_orphan_mode}

```rust
fn get_entity_orphan_mode(entity: impl EntityArg) -> i32
fn try_get_entity_orphan_mode(entity: impl EntityArg) -> Result<i32>
```

Lua: `GetEntityOrphanMode` · Hash: `0xD16EA02F` · [Documentation](https://docs.fivem.net/natives/?_0xD16EA02F)

## GetEntityPopulationType {#get_entity_population_type}

```rust
fn get_entity_population_type(entity: impl EntityArg) -> i32
fn try_get_entity_population_type(entity: impl EntityArg) -> Result<i32>
```

Lua: `GetEntityPopulationType` · Hash: `0xFC30DDFF` · [Documentation](https://docs.fivem.net/natives/?_0xFC30DDFF)

## GetEntityRemoteSyncedScenesAllowed {#get_entity_remote_synced_scenes_allowed}

```rust
fn get_entity_remote_synced_scenes_allowed(entity: impl EntityArg) -> bool
fn try_get_entity_remote_synced_scenes_allowed(entity: impl EntityArg) -> Result<bool>
```

Lua: `GetEntityRemoteSyncedScenesAllowed` · Hash: `0x91B38FB6` · [Documentation](https://docs.fivem.net/natives/?_0x91B38FB6)

## GetEntityRotation {#get_entity_rotation}

```rust
fn get_entity_rotation(entity: impl EntityArg) -> Vector3
fn try_get_entity_rotation(entity: impl EntityArg) -> Result<Vector3>
```

Lua: `GetEntityRotation` · Hash: `0x8FF45B04` · [Documentation](https://docs.fivem.net/natives/?_0x8FF45B04)

## GetEntityRotationVelocity {#get_entity_rotation_velocity}

```rust
fn get_entity_rotation_velocity(entity: impl EntityArg) -> Vector3
fn try_get_entity_rotation_velocity(entity: impl EntityArg) -> Result<Vector3>
```

Lua: `GetEntityRotationVelocity` · Hash: `0x9BF8A73F` · [Documentation](https://docs.fivem.net/natives/?_0x9BF8A73F)

## GetEntityRoutingBucket {#get_entity_routing_bucket}

```rust
fn get_entity_routing_bucket(entity: impl EntityArg) -> i32
fn try_get_entity_routing_bucket(entity: impl EntityArg) -> Result<i32>
```

Lua: `GetEntityRoutingBucket` · Hash: `0xED4B0486` · [Documentation](https://docs.fivem.net/natives/?_0xED4B0486)

## GetEntityScript {#get_entity_script}

```rust
fn get_entity_script(entity: impl EntityArg) -> Option<String>
fn try_get_entity_script(entity: impl EntityArg) -> Result<Option<String>>
```

Lua: `GetEntityScript` · Hash: `0xB7F70784` · [Documentation](https://docs.fivem.net/natives/?_0xB7F70784)

## GetEntitySpeed {#get_entity_speed}

```rust
fn get_entity_speed(entity: impl EntityArg) -> f32
fn try_get_entity_speed(entity: impl EntityArg) -> Result<f32>
```

Lua: `GetEntitySpeed` · Hash: `0x9E1E4798` · [Documentation](https://docs.fivem.net/natives/?_0x9E1E4798)

## GetEntityType {#get_entity_type}

```rust
fn get_entity_type(entity: impl EntityArg) -> i32
fn try_get_entity_type(entity: impl EntityArg) -> Result<i32>
```

Lua: `GetEntityType` · Hash: `0xB1BD08D` · [Documentation](https://docs.fivem.net/natives/?_0xB1BD08D)

## GetEntityVelocity {#get_entity_velocity}

```rust
fn get_entity_velocity(entity: impl EntityArg) -> Vector3
fn try_get_entity_velocity(entity: impl EntityArg) -> Result<Vector3>
```

Lua: `GetEntityVelocity` · Hash: `0xC14C9B6B` · [Documentation](https://docs.fivem.net/natives/?_0xC14C9B6B)

## GetNetTypeFromEntity {#get_net_type_from_entity}

```rust
fn get_net_type_from_entity(entity: impl EntityArg) -> i32
fn try_get_net_type_from_entity(entity: impl EntityArg) -> Result<i32>
```

Lua: `GetNetTypeFromEntity` · Hash: `0x23B2A641` · [Documentation](https://docs.fivem.net/natives/?_0x23B2A641)

## HasEntityBeenMarkedAsNoLongerNeeded {#has_entity_been_marked_as_no_longer_needed}

```rust
fn has_entity_been_marked_as_no_longer_needed(vehicle: impl EntityArg) -> bool
fn try_has_entity_been_marked_as_no_longer_needed(vehicle: impl EntityArg) -> Result<bool>
```

Lua: `HasEntityBeenMarkedAsNoLongerNeeded` · Hash: `0x9C9A3BE0` · [Documentation](https://docs.fivem.net/natives/?_0x9C9A3BE0)

## IsColshapeEntityTypeSet {#is_colshape_entity_type_set}

```rust
fn is_colshape_entity_type_set(col_shape_id: i32, entity_type: i32) -> bool
fn try_is_colshape_entity_type_set(col_shape_id: i32, entity_type: i32) -> Result<bool>
```

Lua: `IsColshapeEntityTypeSet` · Hash: `0xB5B22C62` · [Documentation](https://docs.fivem.net/natives/?_0xB5B22C62)

## IsEntityPositionFrozen {#is_entity_position_frozen}

```rust
fn is_entity_position_frozen(entity: impl EntityArg) -> bool
fn try_is_entity_position_frozen(entity: impl EntityArg) -> Result<bool>
```

Lua: `IsEntityPositionFrozen` · Hash: `0xEDBE6ADD` · [Documentation](https://docs.fivem.net/natives/?_0xEDBE6ADD)

## IsEntityVisible {#is_entity_visible}

```rust
fn is_entity_visible(entity: impl EntityArg) -> bool
fn try_is_entity_visible(entity: impl EntityArg) -> Result<bool>
```

Lua: `IsEntityVisible` · Hash: `0x120B4ED5` · [Documentation](https://docs.fivem.net/natives/?_0x120B4ED5)

## NetworkGetEntityFromNetworkId {#network_get_entity_from_network_id}

```rust
fn network_get_entity_from_network_id(net_id: i32) -> i32
fn try_network_get_entity_from_network_id(net_id: i32) -> Result<i32>
```

Lua: `NetworkGetEntityFromNetworkId` · Hash: `0x5B912C3F` · [Documentation](https://docs.fivem.net/natives/?_0x5B912C3F)

## NetworkGetEntityOwner {#network_get_entity_owner}

```rust
fn network_get_entity_owner(entity: impl EntityArg) -> i32
fn try_network_get_entity_owner(entity: impl EntityArg) -> Result<i32>
```

Lua: `NetworkGetEntityOwner` · Hash: `0x526FEE31` · [Documentation](https://docs.fivem.net/natives/?_0x526FEE31)

## NetworkGetFirstEntityOwner {#network_get_first_entity_owner}

```rust
fn network_get_first_entity_owner(entity: impl EntityArg) -> i32
fn try_network_get_first_entity_owner(entity: impl EntityArg) -> Result<i32>
```

Lua: `NetworkGetFirstEntityOwner` · Hash: `0x1E546224` · [Documentation](https://docs.fivem.net/natives/?_0x1E546224)

## NetworkGetNetworkIdFromEntity {#network_get_network_id_from_entity}

```rust
fn network_get_network_id_from_entity(entity: impl EntityArg) -> i32
fn try_network_get_network_id_from_entity(entity: impl EntityArg) -> Result<i32>
```

Lua: `NetworkGetNetworkIdFromEntity` · Hash: `0x9E35DAB6` · [Documentation](https://docs.fivem.net/natives/?_0x9E35DAB6)

## SetColshapeEntityType {#set_colshape_entity_type}

```rust
fn set_colshape_entity_type(col_shape_id: i32, entity_type: i32, value: bool)
fn try_set_colshape_entity_type(col_shape_id: i32, entity_type: i32, value: bool) -> Result<()>
```

Lua: `SetColshapeEntityType` · Hash: `0xB3A4D128` · [Documentation](https://docs.fivem.net/natives/?_0xB3A4D128)

## SetEntityCoords {#set_entity_coords}

```rust
fn set_entity_coords(entity: impl EntityArg, x_pos: f32, y_pos: f32, z_pos: f32, alive: bool, dead_flag: bool, ragdoll_flag: bool, clear_area: bool)
fn try_set_entity_coords(entity: impl EntityArg, x_pos: f32, y_pos: f32, z_pos: f32, alive: bool, dead_flag: bool, ragdoll_flag: bool, clear_area: bool) -> Result<()>
```

Lua: `SetEntityCoords` · Hash: `0xDF70B41B` · [Documentation](https://docs.fivem.net/natives/?_0xDF70B41B)

## SetEntityDistanceCullingRadius {#set_entity_distance_culling_radius}

```rust
fn set_entity_distance_culling_radius(entity: impl EntityArg, radius: f32)
fn try_set_entity_distance_culling_radius(entity: impl EntityArg, radius: f32) -> Result<()>
```

Lua: `SetEntityDistanceCullingRadius` · Hash: `0xD3A183A3` · [Documentation](https://docs.fivem.net/natives/?_0xD3A183A3)

## SetEntityHeading {#set_entity_heading}

```rust
fn set_entity_heading(entity: impl EntityArg, heading: f32)
fn try_set_entity_heading(entity: impl EntityArg, heading: f32) -> Result<()>
```

Lua: `SetEntityHeading` · Hash: `0xE0FF064D` · [Documentation](https://docs.fivem.net/natives/?_0xE0FF064D)

## SetEntityIgnoreRequestControlFilter {#set_entity_ignore_request_control_filter}

```rust
fn set_entity_ignore_request_control_filter(entity: impl EntityArg, ignore: bool)
fn try_set_entity_ignore_request_control_filter(entity: impl EntityArg, ignore: bool) -> Result<()>
```

Lua: `SetEntityIgnoreRequestControlFilter` · Hash: `0x9F7F8D36` · [Documentation](https://docs.fivem.net/natives/?_0x9F7F8D36)

## SetEntityOrphanMode {#set_entity_orphan_mode}

```rust
fn set_entity_orphan_mode(entity: impl EntityArg, orphan_mode: i32)
fn try_set_entity_orphan_mode(entity: impl EntityArg, orphan_mode: i32) -> Result<()>
```

Lua: `SetEntityOrphanMode` · Hash: `0x489E9162` · [Documentation](https://docs.fivem.net/natives/?_0x489E9162)

## SetEntityRemoteSyncedScenesAllowed {#set_entity_remote_synced_scenes_allowed}

```rust
fn set_entity_remote_synced_scenes_allowed(entity: impl EntityArg, allow: bool)
fn try_set_entity_remote_synced_scenes_allowed(entity: impl EntityArg, allow: bool) -> Result<()>
```

Lua: `SetEntityRemoteSyncedScenesAllowed` · Hash: `0xD3FC9D88` · [Documentation](https://docs.fivem.net/natives/?_0xD3FC9D88)

## SetEntityRotation {#set_entity_rotation}

```rust
fn set_entity_rotation(entity: impl EntityArg, pitch: f32, roll: f32, yaw: f32, rotation_order: i32, b_dead_check: bool)
fn try_set_entity_rotation(entity: impl EntityArg, pitch: f32, roll: f32, yaw: f32, rotation_order: i32, b_dead_check: bool) -> Result<()>
```

Lua: `SetEntityRotation` · Hash: `0xA345EFE` · [Documentation](https://docs.fivem.net/natives/?_0xA345EFE)

## SetEntityRoutingBucket {#set_entity_routing_bucket}

```rust
fn set_entity_routing_bucket(entity: impl EntityArg, bucket: i32)
fn try_set_entity_routing_bucket(entity: impl EntityArg, bucket: i32) -> Result<()>
```

Lua: `SetEntityRoutingBucket` · Hash: `0x635E5289` · [Documentation](https://docs.fivem.net/natives/?_0x635E5289)

## SetEntityVelocity {#set_entity_velocity}

```rust
fn set_entity_velocity(entity: impl EntityArg, x: f32, y: f32, z: f32)
fn try_set_entity_velocity(entity: impl EntityArg, x: f32, y: f32, z: f32) -> Result<()>
```

Lua: `SetEntityVelocity` · Hash: `0xFF5A1988` · [Documentation](https://docs.fivem.net/natives/?_0xFF5A1988)

## SetRoutingBucketEntityLockdownMode {#set_routing_bucket_entity_lockdown_mode}

```rust
fn set_routing_bucket_entity_lockdown_mode(bucket_id: i32, mode: impl StrArg)
fn try_set_routing_bucket_entity_lockdown_mode(bucket_id: i32, mode: impl StrArg) -> Result<()>
```

Lua: `SetRoutingBucketEntityLockdownMode` · Hash: `0xA0F2201F` · [Documentation](https://docs.fivem.net/natives/?_0xA0F2201F)

## TaskGoToEntity {#task_go_to_entity}

```rust
fn task_go_to_entity(entity: impl EntityArg, target: impl EntityArg, duration: i32, distance: f32, speed: f32, p5: f32, p6: i32)
fn try_task_go_to_entity(entity: impl EntityArg, target: impl EntityArg, duration: i32, distance: f32, speed: f32, p5: f32, p6: i32) -> Result<()>
```

Lua: `TaskGoToEntity` · Hash: `0x374827C2` · [Documentation](https://docs.fivem.net/natives/?_0x374827C2)

## TaskShootAtEntity {#task_shoot_at_entity}

```rust
fn task_shoot_at_entity(entity: impl EntityArg, target: impl EntityArg, duration: i32, firing_pattern: impl HashArg)
fn try_task_shoot_at_entity(entity: impl EntityArg, target: impl EntityArg, duration: i32, firing_pattern: impl HashArg) -> Result<()>
```

Lua: `TaskShootAtEntity` · Hash: `0xAC0631C9` · [Documentation](https://docs.fivem.net/natives/?_0xAC0631C9)
