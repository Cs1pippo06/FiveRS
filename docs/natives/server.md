---
title: Server
---

# Server

The natives of `fivers::natives::server` for the server, and those that fit no other page. See [Natives](index.md) for how their parameters and results map to Rust.

## CreateColshapeCircle {#create_colshape_circle}

```rust
fn create_colshape_circle(x: f32, y: f32, radius: f32) -> i32
fn try_create_colshape_circle(x: f32, y: f32, radius: f32) -> Result<i32>
```

Lua: `CreateColshapeCircle` · Hash: `0xB9C5AC6D` · [Documentation](https://docs.fivem.net/natives/?_0xB9C5AC6D)

## CreateColshapeCuboid {#create_colshape_cuboid}

```rust
fn create_colshape_cuboid(x: f32, y: f32, z: f32, width: f32, depth: f32, height: f32) -> i32
fn try_create_colshape_cuboid(x: f32, y: f32, z: f32, width: f32, depth: f32, height: f32) -> Result<i32>
```

Lua: `CreateColshapeCuboid` · Hash: `0x79AE8777` · [Documentation](https://docs.fivem.net/natives/?_0x79AE8777)

## CreateColshapeCylinder {#create_colshape_cylinder}

```rust
fn create_colshape_cylinder(x: f32, y: f32, z: f32, radius: f32, height: f32) -> i32
fn try_create_colshape_cylinder(x: f32, y: f32, z: f32, radius: f32, height: f32) -> Result<i32>
```

Lua: `CreateColshapeCylinder` · Hash: `0x59AD59AC` · [Documentation](https://docs.fivem.net/natives/?_0x59AD59AC)

## CreateColshapePolygon {#create_colshape_polygon}

```rust
fn create_colshape_polygon(min_z: f32, max_z: f32, points: &(impl Serialize + ?Sized)) -> i32
fn try_create_colshape_polygon(min_z: f32, max_z: f32, points: &(impl Serialize + ?Sized)) -> Result<i32>
```

Lua: `CreateColshapePolygon` · Hash: `0x1B055F04` · [Documentation](https://docs.fivem.net/natives/?_0x1B055F04)

## CreateColshapeRectangle {#create_colshape_rectangle}

```rust
fn create_colshape_rectangle(x: f32, y: f32, z: f32, width: f32, depth: f32, heading: f32) -> i32
fn try_create_colshape_rectangle(x: f32, y: f32, z: f32, width: f32, depth: f32, heading: f32) -> Result<i32>
```

Lua: `CreateColshapeRectangle` · Hash: `0x58C3F669` · [Documentation](https://docs.fivem.net/natives/?_0x58C3F669)

## CreateColshapeSphere {#create_colshape_sphere}

```rust
fn create_colshape_sphere(x: f32, y: f32, z: f32, radius: f32) -> i32
fn try_create_colshape_sphere(x: f32, y: f32, z: f32, radius: f32) -> Result<i32>
```

Lua: `CreateColshapeSphere` · Hash: `0xB6710ACB` · [Documentation](https://docs.fivem.net/natives/?_0xB6710ACB)

## DeleteColshape {#delete_colshape}

```rust
fn delete_colshape(col_shape_id: i32)
fn try_delete_colshape(col_shape_id: i32) -> Result<()>
```

Lua: `DeleteColshape` · Hash: `0x16B9F12B` · [Documentation](https://docs.fivem.net/natives/?_0x16B9F12B)

## DeleteFunctionReference {#delete_function_reference}

```rust
fn delete_function_reference(reference_identity: impl StrArg)
fn try_delete_function_reference(reference_identity: impl StrArg) -> Result<()>
```

Lua: `DeleteFunctionReference` · Hash: `0x1E86F206` · [Documentation](https://docs.fivem.net/natives/?_0x1E86F206)

## DoesColshapeExist {#does_colshape_exist}

```rust
fn does_colshape_exist(col_shape_id: i32) -> bool
fn try_does_colshape_exist(col_shape_id: i32) -> Result<bool>
```

Lua: `DoesColshapeExist` · Hash: `0x9A2EC46D` · [Documentation](https://docs.fivem.net/natives/?_0x9A2EC46D)

## DuplicateFunctionReference {#duplicate_function_reference}

```rust
fn duplicate_function_reference(reference_identity: impl StrArg) -> Option<String>
fn try_duplicate_function_reference(reference_identity: impl StrArg) -> Result<Option<String>>
```

Lua: `DuplicateFunctionReference` · Hash: `0xF4E2079D` · [Documentation](https://docs.fivem.net/natives/?_0xF4E2079D)

## EnableEnhancedHostSupport {#enable_enhanced_host_support}

```rust
fn enable_enhanced_host_support(enabled: bool)
fn try_enable_enhanced_host_support(enabled: bool) -> Result<()>
```

Lua: `EnableEnhancedHostSupport` · Hash: `0xF97B1C93` · [Documentation](https://docs.fivem.net/natives/?_0xF97B1C93)

## ExecuteCommand {#execute_command}

```rust
fn execute_command(command_string: impl StrArg)
fn try_execute_command(command_string: impl StrArg) -> Result<()>
```

Lua: `ExecuteCommand` · Hash: `0x561C060B` · [Documentation](https://docs.fivem.net/natives/?_0x561C060B)

## FlagServerAsPrivate {#flag_server_as_private}

```rust
fn flag_server_as_private(private_: bool)
fn try_flag_server_as_private(private_: bool) -> Result<()>
```

Lua: `FlagServerAsPrivate` · Hash: `0x13B6855D` · [Documentation](https://docs.fivem.net/natives/?_0x13B6855D)

## FormatStackTrace {#format_stack_trace}

```rust
fn format_stack_trace(trace_data: &(impl Serialize + ?Sized)) -> Option<String>
fn try_format_stack_trace(trace_data: &(impl Serialize + ?Sized)) -> Result<Option<String>>
```

Lua: `FormatStackTrace` · Hash: `0xD70C3BCA` · [Documentation](https://docs.fivem.net/natives/?_0xD70C3BCA)

## GetColshapeCircleData {#get_colshape_circle_data}

```rust
fn get_colshape_circle_data(col_shape_id: i32) -> (bool, f32, f32, f32)
fn try_get_colshape_circle_data(col_shape_id: i32) -> Result<(bool, f32, f32, f32)>
```

Lua: `GetColshapeCircleData` · Hash: `0x1DC0D547` · [Documentation](https://docs.fivem.net/natives/?_0x1DC0D547)

## GetColshapeCuboidData {#get_colshape_cuboid_data}

```rust
fn get_colshape_cuboid_data(col_shape_id: i32) -> (bool, f32, f32, f32, f32, f32, f32)
fn try_get_colshape_cuboid_data(col_shape_id: i32) -> Result<(bool, f32, f32, f32, f32, f32, f32)>
```

Lua: `GetColshapeCuboidData` · Hash: `0x9D0BC07C` · [Documentation](https://docs.fivem.net/natives/?_0x9D0BC07C)

## GetColshapeCylinderData {#get_colshape_cylinder_data}

```rust
fn get_colshape_cylinder_data(col_shape_id: i32) -> (bool, f32, f32, f32, f32, f32)
fn try_get_colshape_cylinder_data(col_shape_id: i32) -> Result<(bool, f32, f32, f32, f32, f32)>
```

Lua: `GetColshapeCylinderData` · Hash: `0x83B79CDA` · [Documentation](https://docs.fivem.net/natives/?_0x83B79CDA)

## GetColshapePolygonData {#get_colshape_polygon_data}

```rust
fn get_colshape_polygon_data(col_shape_id: i32) -> (bool, f32, f32)
fn try_get_colshape_polygon_data(col_shape_id: i32) -> Result<(bool, f32, f32)>
```

Lua: `GetColshapePolygonData` · Hash: `0xCD8BFE8D` · [Documentation](https://docs.fivem.net/natives/?_0xCD8BFE8D)

## GetColshapeRectangleData {#get_colshape_rectangle_data}

```rust
fn get_colshape_rectangle_data(col_shape_id: i32) -> (bool, f32, f32, f32, f32, f32, f32)
fn try_get_colshape_rectangle_data(col_shape_id: i32) -> Result<(bool, f32, f32, f32, f32, f32, f32)>
```

Lua: `GetColshapeRectangleData` · Hash: `0xED8B05DF` · [Documentation](https://docs.fivem.net/natives/?_0xED8B05DF)

## GetColshapeSphereData {#get_colshape_sphere_data}

```rust
fn get_colshape_sphere_data(col_shape_id: i32) -> (bool, f32, f32, f32, f32)
fn try_get_colshape_sphere_data(col_shape_id: i32) -> Result<(bool, f32, f32, f32, f32)>
```

Lua: `GetColshapeSphereData` · Hash: `0xFF94C6DB` · [Documentation](https://docs.fivem.net/natives/?_0xFF94C6DB)

## GetConsoleBuffer {#get_console_buffer}

```rust
fn get_console_buffer() -> Option<String>
fn try_get_console_buffer() -> Result<Option<String>>
```

Lua: `GetConsoleBuffer` · Hash: `0xE57429FA` · [Documentation](https://docs.fivem.net/natives/?_0xE57429FA)

## GetGameBuildNumber {#get_game_build_number}

```rust
fn get_game_build_number() -> i32
fn try_get_game_build_number() -> Result<i32>
```

Lua: `GetGameBuildNumber` · Hash: `0x804B9F7B` · [Documentation](https://docs.fivem.net/natives/?_0x804B9F7B)

## GetGameName {#get_game_name}

```rust
fn get_game_name() -> Option<String>
fn try_get_game_name() -> Result<Option<String>>
```

Lua: `GetGameName` · Hash: `0xE8EAA18B` · [Documentation](https://docs.fivem.net/natives/?_0xE8EAA18B)

## GetGamePool {#get_game_pool}

```rust
fn get_game_pool<T: DeserializeOwned>(pool_name: impl StrArg) -> T
fn try_get_game_pool<T: DeserializeOwned>(pool_name: impl StrArg) -> Result<T>
```

Lua: `GetGamePool` · Hash: `0x2B9D4F50` · [Documentation](https://docs.fivem.net/natives/?_0x2B9D4F50)

## GetGameTimer {#get_game_timer}

```rust
fn get_game_timer() -> i64
fn try_get_game_timer() -> Result<i64>
```

Lua: `GetGameTimer` · Hash: `0xA4EA0691` · [Documentation](https://docs.fivem.net/natives/?_0xA4EA0691)

## GetHashKey {#get_hash_key}

```rust
fn get_hash_key(model: impl StrArg) -> u32
fn try_get_hash_key(model: impl StrArg) -> Result<u32>
```

Lua: `GetHashKey` · Hash: `0x98EFF6F1` · [Documentation](https://docs.fivem.net/natives/?_0x98EFF6F1)

## GetHostId {#get_host_id}

```rust
fn get_host_id() -> Option<String>
fn try_get_host_id() -> Result<Option<String>>
```

Lua: `GetHostId` · Hash: `0x5F70F5A3` · [Documentation](https://docs.fivem.net/natives/?_0x5F70F5A3)

## GetInstanceId {#get_instance_id}

```rust
fn get_instance_id() -> i32
fn try_get_instance_id() -> Result<i32>
```

Lua: `GetInstanceId` · Hash: `0x9F1C4383` · [Documentation](https://docs.fivem.net/natives/?_0x9F1C4383)

## GetLandingGearState {#get_landing_gear_state}

```rust
fn get_landing_gear_state(vehicle: impl EntityArg) -> i32
fn try_get_landing_gear_state(vehicle: impl EntityArg) -> Result<i32>
```

Lua: `GetLandingGearState` · Hash: `0xA6F02670` · [Documentation](https://docs.fivem.net/natives/?_0xA6F02670)

## GetMount {#get_mount}

```rust
fn get_mount(ped: impl EntityArg) -> i32
fn try_get_mount(ped: impl EntityArg) -> Result<i32>
```

Lua: `GetMount` · Hash: `0xDD31EC4E` · [Documentation](https://docs.fivem.net/natives/?_0xDD31EC4E)

## GetPasswordHash {#get_password_hash}

```rust
fn get_password_hash(password: impl StrArg) -> Option<String>
fn try_get_password_hash(password: impl StrArg) -> Result<Option<String>>
```

Lua: `GetPasswordHash` · Hash: `0x23473EA4` · [Documentation](https://docs.fivem.net/natives/?_0x23473EA4)

## GetRegisteredCommands {#get_registered_commands}

```rust
fn get_registered_commands<T: DeserializeOwned>() -> T
fn try_get_registered_commands<T: DeserializeOwned>() -> Result<T>
```

Lua: `GetRegisteredCommands` · Hash: `0xD4BEF069` · [Documentation](https://docs.fivem.net/natives/?_0xD4BEF069)

## GetThrusterSideRcsThrottle {#get_thruster_side_rcs_throttle}

```rust
fn get_thruster_side_rcs_throttle(jetpack: impl EntityArg) -> f32
fn try_get_thruster_side_rcs_throttle(jetpack: impl EntityArg) -> Result<f32>
```

Lua: `GetThrusterSideRcsThrottle` · Hash: `0x1C939E87` · [Documentation](https://docs.fivem.net/natives/?_0x1C939E87)

## GetThrusterThrottle {#get_thruster_throttle}

```rust
fn get_thruster_throttle(jetpack: impl EntityArg) -> f32
fn try_get_thruster_throttle(jetpack: impl EntityArg) -> Result<f32>
```

Lua: `GetThrusterThrottle` · Hash: `0x94E24C96` · [Documentation](https://docs.fivem.net/natives/?_0x94E24C96)

## IsAceAllowed {#is_ace_allowed}

```rust
fn is_ace_allowed(object: impl StrArg) -> bool
fn try_is_ace_allowed(object: impl StrArg) -> Result<bool>
```

Lua: `IsAceAllowed` · Hash: `0x7EBB9929` · [Documentation](https://docs.fivem.net/natives/?_0x7EBB9929)

## IsColshapeCircle {#is_colshape_circle}

```rust
fn is_colshape_circle(col_shape_id: i32) -> bool
fn try_is_colshape_circle(col_shape_id: i32) -> Result<bool>
```

Lua: `IsColshapeCircle` · Hash: `0xAAEB581A` · [Documentation](https://docs.fivem.net/natives/?_0xAAEB581A)

## IsColshapeCuboid {#is_colshape_cuboid}

```rust
fn is_colshape_cuboid(col_shape_id: i32) -> bool
fn try_is_colshape_cuboid(col_shape_id: i32) -> Result<bool>
```

Lua: `IsColshapeCuboid` · Hash: `0x80A7B8DF` · [Documentation](https://docs.fivem.net/natives/?_0x80A7B8DF)

## IsColshapeCylinder {#is_colshape_cylinder}

```rust
fn is_colshape_cylinder(col_shape_id: i32) -> bool
fn try_is_colshape_cylinder(col_shape_id: i32) -> Result<bool>
```

Lua: `IsColshapeCylinder` · Hash: `0xA9CC9F3D` · [Documentation](https://docs.fivem.net/natives/?_0xA9CC9F3D)

## IsColshapePolygon {#is_colshape_polygon}

```rust
fn is_colshape_polygon(col_shape_id: i32) -> bool
fn try_is_colshape_polygon(col_shape_id: i32) -> Result<bool>
```

Lua: `IsColshapePolygon` · Hash: `0x91E01B1E` · [Documentation](https://docs.fivem.net/natives/?_0x91E01B1E)

## IsColshapeRectangle {#is_colshape_rectangle}

```rust
fn is_colshape_rectangle(col_shape_id: i32) -> bool
fn try_is_colshape_rectangle(col_shape_id: i32) -> Result<bool>
```

Lua: `IsColshapeRectangle` · Hash: `0xAE0F25EA` · [Documentation](https://docs.fivem.net/natives/?_0xAE0F25EA)

## IsColshapeSphere {#is_colshape_sphere}

```rust
fn is_colshape_sphere(col_shape_id: i32) -> bool
fn try_is_colshape_sphere(col_shape_id: i32) -> Result<bool>
```

Lua: `IsColshapeSphere` · Hash: `0xC53E0758` · [Documentation](https://docs.fivem.net/natives/?_0xC53E0758)

## IsDuplicityVersion {#is_duplicity_version}

```rust
fn is_duplicity_version() -> bool
fn try_is_duplicity_version() -> Result<bool>
```

Lua: `IsDuplicityVersion` · Hash: `0xCF24C52E` · [Documentation](https://docs.fivem.net/natives/?_0xCF24C52E)

## IsFlashLightOn {#is_flash_light_on}

```rust
fn is_flash_light_on(ped: impl EntityArg) -> bool
fn try_is_flash_light_on(ped: impl EntityArg) -> Result<bool>
```

Lua: `IsFlashLightOn` · Hash: `0x76876154` · [Documentation](https://docs.fivem.net/natives/?_0x76876154)

## IsPointInsideColshape {#is_point_inside_colshape}

```rust
fn is_point_inside_colshape(col_shape_id: i32, x: f32, y: f32, z: f32) -> bool
fn try_is_point_inside_colshape(col_shape_id: i32, x: f32, y: f32, z: f32) -> Result<bool>
```

Lua: `IsPointInsideColshape` · Hash: `0x324DCFA6` · [Documentation](https://docs.fivem.net/natives/?_0x324DCFA6)

## IsPrincipalAceAllowed {#is_principal_ace_allowed}

```rust
fn is_principal_ace_allowed(principal: impl StrArg, object: impl StrArg) -> bool
fn try_is_principal_ace_allowed(principal: impl StrArg, object: impl StrArg) -> Result<bool>
```

Lua: `IsPrincipalAceAllowed` · Hash: `0x37CF52CE` · [Documentation](https://docs.fivem.net/natives/?_0x37CF52CE)

## MumbleCreateChannel {#mumble_create_channel}

```rust
fn mumble_create_channel(id: i32)
fn try_mumble_create_channel(id: i32) -> Result<()>
```

Lua: `MumbleCreateChannel` · Hash: `0x262663C5` · [Documentation](https://docs.fivem.net/natives/?_0x262663C5)

## PerformHttpRequestInternal {#perform_http_request_internal}

```rust
fn perform_http_request_internal(request_data: impl AsRef<[u8]>) -> i32
fn try_perform_http_request_internal(request_data: impl AsRef<[u8]>) -> Result<i32>
```

Lua: `PerformHttpRequestInternal` · Hash: `0x8E8CC653` · [Documentation](https://docs.fivem.net/natives/?_0x8E8CC653)

## PerformHttpRequestInternalEx {#perform_http_request_internal_ex}

```rust
fn perform_http_request_internal_ex(request_data: &(impl Serialize + ?Sized)) -> i32
fn try_perform_http_request_internal_ex(request_data: &(impl Serialize + ?Sized)) -> Result<i32>
```

Lua: `PerformHttpRequestInternalEx` · Hash: `0x6B171E87` · [Documentation](https://docs.fivem.net/natives/?_0x6B171E87)

## PrintStructuredTrace {#print_structured_trace}

```rust
fn print_structured_trace(json_string: impl StrArg)
fn try_print_structured_trace(json_string: impl StrArg) -> Result<()>
```

Lua: `PrintStructuredTrace` · Hash: `0x90892DED` · [Documentation](https://docs.fivem.net/natives/?_0x90892DED)

## ProfilerEnterScope {#profiler_enter_scope}

```rust
fn profiler_enter_scope(scope_name: impl StrArg)
fn try_profiler_enter_scope(scope_name: impl StrArg) -> Result<()>
```

Lua: `ProfilerEnterScope` · Hash: `0xC795A4A9` · [Documentation](https://docs.fivem.net/natives/?_0xC795A4A9)

## ProfilerExitScope {#profiler_exit_scope}

```rust
fn profiler_exit_scope()
fn try_profiler_exit_scope() -> Result<()>
```

Lua: `ProfilerExitScope` · Hash: `0xB39CA35C` · [Documentation](https://docs.fivem.net/natives/?_0xB39CA35C)

## ProfilerIsRecording {#profiler_is_recording}

```rust
fn profiler_is_recording() -> bool
fn try_profiler_is_recording() -> Result<bool>
```

Lua: `ProfilerIsRecording` · Hash: `0xF8B7D7BB` · [Documentation](https://docs.fivem.net/natives/?_0xF8B7D7BB)

## RegisterCommand {#register_command}

```rust
fn register_command(command_name: impl StrArg, handler: impl FuncArg, restricted: bool)
fn try_register_command(command_name: impl StrArg, handler: impl FuncArg, restricted: bool) -> Result<()>
```

Lua: `RegisterCommand` · Hash: `0x5FA79B0F` · [Documentation](https://docs.fivem.net/natives/?_0x5FA79B0F)

## RegisterConsoleListener {#register_console_listener}

```rust
fn register_console_listener(listener: impl FuncArg)
fn try_register_console_listener(listener: impl FuncArg) -> Result<()>
```

Lua: `RegisterConsoleListener` · Hash: `0x281B5448` · [Documentation](https://docs.fivem.net/natives/?_0x281B5448)

## SetGameType {#set_game_type}

```rust
fn set_game_type(gametype_name: impl StrArg)
fn try_set_game_type(gametype_name: impl StrArg) -> Result<()>
```

Lua: `SetGameType` · Hash: `0xF90B7469` · [Documentation](https://docs.fivem.net/natives/?_0xF90B7469)

## SetHttpHandler {#set_http_handler}

```rust
fn set_http_handler(handler: impl FuncArg)
fn try_set_http_handler(handler: impl FuncArg) -> Result<()>
```

Lua: `SetHttpHandler` · Hash: `0xF5C6330C` · [Documentation](https://docs.fivem.net/natives/?_0xF5C6330C)

## SetMapName {#set_map_name}

```rust
fn set_map_name(map_name: impl StrArg)
fn try_set_map_name(map_name: impl StrArg) -> Result<()>
```

Lua: `SetMapName` · Hash: `0xB7BA82DC` · [Documentation](https://docs.fivem.net/natives/?_0xB7BA82DC)

## SetRoutingBucketPopulationEnabled {#set_routing_bucket_population_enabled}

```rust
fn set_routing_bucket_population_enabled(bucket_id: i32, mode: bool)
fn try_set_routing_bucket_population_enabled(bucket_id: i32, mode: bool) -> Result<()>
```

Lua: `SetRoutingBucketPopulationEnabled` · Hash: `0xCE51AC2C` · [Documentation](https://docs.fivem.net/natives/?_0xCE51AC2C)

## TaskDriveBy {#task_drive_by}

```rust
fn task_drive_by(driver_ped: impl EntityArg, target_ped: impl EntityArg, target_vehicle: impl EntityArg, target_x: f32, target_y: f32, target_z: f32, distance_to_shoot: f32, ped_accuracy: i32, p8: bool, firing_pattern: impl HashArg)
fn try_task_drive_by(driver_ped: impl EntityArg, target_ped: impl EntityArg, target_vehicle: impl EntityArg, target_x: f32, target_y: f32, target_z: f32, distance_to_shoot: f32, ped_accuracy: i32, p8: bool, firing_pattern: impl HashArg) -> Result<()>
```

Lua: `TaskDriveBy` · Hash: `0x2B84D1C4` · [Documentation](https://docs.fivem.net/natives/?_0x2B84D1C4)

## TaskGoStraightToCoord {#task_go_straight_to_coord}

```rust
fn task_go_straight_to_coord(ped: impl EntityArg, x: f32, y: f32, z: f32, speed: f32, timeout: i32, target_heading: f32, distance_to_slide: f32)
fn try_task_go_straight_to_coord(ped: impl EntityArg, x: f32, y: f32, z: f32, speed: f32, timeout: i32, target_heading: f32, distance_to_slide: f32) -> Result<()>
```

Lua: `TaskGoStraightToCoord` · Hash: `0x80A9E7A7` · [Documentation](https://docs.fivem.net/natives/?_0x80A9E7A7)

## TaskGoToCoordAnyMeans {#task_go_to_coord_any_means}

```rust
fn task_go_to_coord_any_means(ped: impl EntityArg, x: f32, y: f32, z: f32, f_move_blend_ratio: f32, vehicle: impl EntityArg, b_use_long_range_vehicle_pathing: bool, driving_flags: i32, f_max_range_to_shoot_targets: f32)
fn try_task_go_to_coord_any_means(ped: impl EntityArg, x: f32, y: f32, z: f32, f_move_blend_ratio: f32, vehicle: impl EntityArg, b_use_long_range_vehicle_pathing: bool, driving_flags: i32, f_max_range_to_shoot_targets: f32) -> Result<()>
```

Lua: `TaskGoToCoordAnyMeans` · Hash: `0xF91DF93B` · [Documentation](https://docs.fivem.net/natives/?_0xF91DF93B)

## TaskHandsUp {#task_hands_up}

```rust
fn task_hands_up(ped: impl EntityArg, duration: i32, facing_ped: impl EntityArg, p3: i32, p4: bool)
fn try_task_hands_up(ped: impl EntityArg, duration: i32, facing_ped: impl EntityArg, p3: i32, p4: bool) -> Result<()>
```

Lua: `TaskHandsUp` · Hash: `0x8DCC19C5` · [Documentation](https://docs.fivem.net/natives/?_0x8DCC19C5)

## TaskPlayAnim {#task_play_anim}

```rust
fn task_play_anim(ped: impl EntityArg, anim_dictionary: impl StrArg, animation_name: impl StrArg, blend_in_speed: f32, blend_out_speed: f32, duration: i32, flag: i32, playback_rate: f32, lock_x: bool, lock_y: bool, lock_z: bool)
fn try_task_play_anim(ped: impl EntityArg, anim_dictionary: impl StrArg, animation_name: impl StrArg, blend_in_speed: f32, blend_out_speed: f32, duration: i32, flag: i32, playback_rate: f32, lock_x: bool, lock_y: bool, lock_z: bool) -> Result<()>
```

Lua: `TaskPlayAnim` · Hash: `0x5AB552C6` · [Documentation](https://docs.fivem.net/natives/?_0x5AB552C6)

## TaskPlayAnimAdvanced {#task_play_anim_advanced}

```rust
fn task_play_anim_advanced(ped: impl EntityArg, anim_dictionary: impl StrArg, animation_name: impl StrArg, pos_x: f32, pos_y: f32, pos_z: f32, rot_x: f32, rot_y: f32, rot_z: f32, blend_in_speed: f32, blend_out_speed: f32, duration: i32, flag: i32, anim_time: f32, p14: i32, p15: i32)
fn try_task_play_anim_advanced(ped: impl EntityArg, anim_dictionary: impl StrArg, animation_name: impl StrArg, pos_x: f32, pos_y: f32, pos_z: f32, rot_x: f32, rot_y: f32, rot_z: f32, blend_in_speed: f32, blend_out_speed: f32, duration: i32, flag: i32, anim_time: f32, p14: i32, p15: i32) -> Result<()>
```

Lua: `TaskPlayAnimAdvanced` · Hash: `0x3DDEB0E6` · [Documentation](https://docs.fivem.net/natives/?_0x3DDEB0E6)

## TaskShootAtCoord {#task_shoot_at_coord}

```rust
fn task_shoot_at_coord(ped: impl EntityArg, x: f32, y: f32, z: f32, duration: i32, firing_pattern: impl HashArg)
fn try_task_shoot_at_coord(ped: impl EntityArg, x: f32, y: f32, z: f32, duration: i32, firing_pattern: impl HashArg) -> Result<()>
```

Lua: `TaskShootAtCoord` · Hash: `0x601C22E3` · [Documentation](https://docs.fivem.net/natives/?_0x601C22E3)

## VerifyPasswordHash {#verify_password_hash}

```rust
fn verify_password_hash(password: impl StrArg, hash: impl StrArg) -> bool
fn try_verify_password_hash(password: impl StrArg, hash: impl StrArg) -> Result<bool>
```

Lua: `VerifyPasswordHash` · Hash: `0x2E310ACD` · [Documentation](https://docs.fivem.net/natives/?_0x2E310ACD)
