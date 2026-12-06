---
title: Vehicles
---

# Vehicles

The natives of `fivers::natives::server` for vehicles. See [Natives](index.md) for how their parameters and results map to Rust.

## CreatePedInsideVehicle {#create_ped_inside_vehicle}

```rust
fn create_ped_inside_vehicle(vehicle: impl EntityArg, ped_type: i32, model_hash: impl HashArg, seat: i32, is_network: bool, b_script_host_ped: bool) -> i32
fn try_create_ped_inside_vehicle(vehicle: impl EntityArg, ped_type: i32, model_hash: impl HashArg, seat: i32, is_network: bool, b_script_host_ped: bool) -> Result<i32>
```

Lua: `CreatePedInsideVehicle` · Hash: `0x3000F092` · [Documentation](https://docs.fivem.net/natives/?_0x3000F092)

## CreateVehicle {#create_vehicle}

```rust
fn create_vehicle(model_hash: impl HashArg, x: f32, y: f32, z: f32, heading: f32, is_network: bool, net_mission_entity: bool) -> i32
fn try_create_vehicle(model_hash: impl HashArg, x: f32, y: f32, z: f32, heading: f32, is_network: bool, net_mission_entity: bool) -> Result<i32>
```

Lua: `CreateVehicle` · Hash: `0xDD75460A` · [Documentation](https://docs.fivem.net/natives/?_0xDD75460A)

## CreateVehicleServerSetter {#create_vehicle_server_setter}

```rust
fn create_vehicle_server_setter(model_hash: impl HashArg, type_: impl StrArg, x: f32, y: f32, z: f32, heading: f32) -> i32
fn try_create_vehicle_server_setter(model_hash: impl HashArg, type_: impl StrArg, x: f32, y: f32, z: f32, heading: f32) -> Result<i32>
```

Lua: `CreateVehicleServerSetter` · Hash: `0x6AE51D4B` · [Documentation](https://docs.fivem.net/natives/?_0x6AE51D4B)

## DeleteTrain {#delete_train}

```rust
fn delete_train(entity: impl EntityArg)
fn try_delete_train(entity: impl EntityArg) -> Result<()>
```

Lua: `DeleteTrain` · Hash: `0x523BA3DA` · [Documentation](https://docs.fivem.net/natives/?_0x523BA3DA)

## DoesBoatSinkWhenWrecked {#does_boat_sink_when_wrecked}

```rust
fn does_boat_sink_when_wrecked(vehicle: impl EntityArg) -> bool
fn try_does_boat_sink_when_wrecked(vehicle: impl EntityArg) -> Result<bool>
```

Lua: `DoesBoatSinkWhenWrecked` · Hash: `0x43F15989` · [Documentation](https://docs.fivem.net/natives/?_0x43F15989)

## DoesTrainStopAtStations {#does_train_stop_at_stations}

```rust
fn does_train_stop_at_stations(train: impl EntityArg) -> bool
fn try_does_train_stop_at_stations(train: impl EntityArg) -> Result<bool>
```

Lua: `DoesTrainStopAtStations` · Hash: `0x77CC80DC` · [Documentation](https://docs.fivem.net/natives/?_0x77CC80DC)

## GetAllVehicles {#get_all_vehicles}

```rust
fn get_all_vehicles<T: DeserializeOwned>() -> T
fn try_get_all_vehicles<T: DeserializeOwned>() -> Result<T>
```

Lua: `GetAllVehicles` · Hash: `0x332169F5` · [Documentation](https://docs.fivem.net/natives/?_0x332169F5)

## GetHeliBodyHealth {#get_heli_body_health}

```rust
fn get_heli_body_health(heli: impl EntityArg) -> i32
fn try_get_heli_body_health(heli: impl EntityArg) -> Result<i32>
```

Lua: `GetHeliBodyHealth` · Hash: `0xA886495D` · [Documentation](https://docs.fivem.net/natives/?_0xA886495D)

## GetHeliDisableExplodeFromBodyDamage {#get_heli_disable_explode_from_body_damage}

```rust
fn get_heli_disable_explode_from_body_damage(heli: impl EntityArg) -> bool
fn try_get_heli_disable_explode_from_body_damage(heli: impl EntityArg) -> Result<bool>
```

Lua: `GetHeliDisableExplodeFromBodyDamage` · Hash: `0x82AFC0A3` · [Documentation](https://docs.fivem.net/natives/?_0x82AFC0A3)

## GetHeliEngineHealth {#get_heli_engine_health}

```rust
fn get_heli_engine_health(heli: impl EntityArg) -> i32
fn try_get_heli_engine_health(heli: impl EntityArg) -> Result<i32>
```

Lua: `GetHeliEngineHealth` · Hash: `0xA0FA0354` · [Documentation](https://docs.fivem.net/natives/?_0xA0FA0354)

## GetHeliGasTankHealth {#get_heli_gas_tank_health}

```rust
fn get_heli_gas_tank_health(heli: impl EntityArg) -> i32
fn try_get_heli_gas_tank_health(heli: impl EntityArg) -> Result<i32>
```

Lua: `GetHeliGasTankHealth` · Hash: `0xD4EC7858` · [Documentation](https://docs.fivem.net/natives/?_0xD4EC7858)

## GetHeliMainRotorDamageScale {#get_heli_main_rotor_damage_scale}

```rust
fn get_heli_main_rotor_damage_scale(heli: impl EntityArg) -> f32
fn try_get_heli_main_rotor_damage_scale(heli: impl EntityArg) -> Result<f32>
```

Lua: `GetHeliMainRotorDamageScale` · Hash: `0xC37D668` · [Documentation](https://docs.fivem.net/natives/?_0xC37D668)

## GetHeliMainRotorHealth {#get_heli_main_rotor_health}

```rust
fn get_heli_main_rotor_health(vehicle: impl EntityArg) -> f32
fn try_get_heli_main_rotor_health(vehicle: impl EntityArg) -> Result<f32>
```

Lua: `GetHeliMainRotorHealth` · Hash: `0xF01E2AAB` · [Documentation](https://docs.fivem.net/natives/?_0xF01E2AAB)

## GetHeliPitchControl {#get_heli_pitch_control}

```rust
fn get_heli_pitch_control(heli: impl EntityArg) -> f32
fn try_get_heli_pitch_control(heli: impl EntityArg) -> Result<f32>
```

Lua: `GetHeliPitchControl` · Hash: `0x1944AC95` · [Documentation](https://docs.fivem.net/natives/?_0x1944AC95)

## GetHeliRearRotorDamageScale {#get_heli_rear_rotor_damage_scale}

```rust
fn get_heli_rear_rotor_damage_scale(heli: impl EntityArg) -> f32
fn try_get_heli_rear_rotor_damage_scale(heli: impl EntityArg) -> Result<f32>
```

Lua: `GetHeliRearRotorDamageScale` · Hash: `0xC40161E2` · [Documentation](https://docs.fivem.net/natives/?_0xC40161E2)

## GetHeliRearRotorHealth {#get_heli_rear_rotor_health}

```rust
fn get_heli_rear_rotor_health(vehicle: impl EntityArg) -> f32
fn try_get_heli_rear_rotor_health(vehicle: impl EntityArg) -> Result<f32>
```

Lua: `GetHeliRearRotorHealth` · Hash: `0x33EE6E2B` · [Documentation](https://docs.fivem.net/natives/?_0x33EE6E2B)

## GetHeliRollControl {#get_heli_roll_control}

```rust
fn get_heli_roll_control(heli: impl EntityArg) -> f32
fn try_get_heli_roll_control(heli: impl EntityArg) -> Result<f32>
```

Lua: `GetHeliRollControl` · Hash: `0x12948DE9` · [Documentation](https://docs.fivem.net/natives/?_0x12948DE9)

## GetHeliTailRotorDamageScale {#get_heli_tail_rotor_damage_scale}

```rust
fn get_heli_tail_rotor_damage_scale(heli: impl EntityArg) -> f32
fn try_get_heli_tail_rotor_damage_scale(heli: impl EntityArg) -> Result<f32>
```

Lua: `GetHeliTailRotorDamageScale` · Hash: `0x22239130` · [Documentation](https://docs.fivem.net/natives/?_0x22239130)

## GetHeliTailRotorHealth {#get_heli_tail_rotor_health}

```rust
fn get_heli_tail_rotor_health(vehicle: impl EntityArg) -> f32
fn try_get_heli_tail_rotor_health(vehicle: impl EntityArg) -> Result<f32>
```

Lua: `GetHeliTailRotorHealth` · Hash: `0xA41BC13D` · [Documentation](https://docs.fivem.net/natives/?_0xA41BC13D)

## GetHeliThrottleControl {#get_heli_throttle_control}

```rust
fn get_heli_throttle_control(heli: impl EntityArg) -> f32
fn try_get_heli_throttle_control(heli: impl EntityArg) -> Result<f32>
```

Lua: `GetHeliThrottleControl` · Hash: `0x8E86238D` · [Documentation](https://docs.fivem.net/natives/?_0x8E86238D)

## GetHeliYawControl {#get_heli_yaw_control}

```rust
fn get_heli_yaw_control(heli: impl EntityArg) -> f32
fn try_get_heli_yaw_control(heli: impl EntityArg) -> Result<f32>
```

Lua: `GetHeliYawControl` · Hash: `0x8FDC0768` · [Documentation](https://docs.fivem.net/natives/?_0x8FDC0768)

## GetIsHeliEngineRunning {#get_is_heli_engine_running}

```rust
fn get_is_heli_engine_running(heli: impl EntityArg) -> bool
fn try_get_is_heli_engine_running(heli: impl EntityArg) -> Result<bool>
```

Lua: `GetIsHeliEngineRunning` · Hash: `0x3EFE38D1` · [Documentation](https://docs.fivem.net/natives/?_0x3EFE38D1)

## GetIsVehicleEngineRunning {#get_is_vehicle_engine_running}

```rust
fn get_is_vehicle_engine_running(vehicle: impl EntityArg) -> bool
fn try_get_is_vehicle_engine_running(vehicle: impl EntityArg) -> Result<bool>
```

Lua: `GetIsVehicleEngineRunning` · Hash: `0x7DC6D022` · [Documentation](https://docs.fivem.net/natives/?_0x7DC6D022)

## GetIsVehiclePrimaryColourCustom {#get_is_vehicle_primary_colour_custom}

```rust
fn get_is_vehicle_primary_colour_custom(vehicle: impl EntityArg) -> bool
fn try_get_is_vehicle_primary_colour_custom(vehicle: impl EntityArg) -> Result<bool>
```

Lua: `GetIsVehiclePrimaryColourCustom` · Hash: `0xD7EC8760` · [Documentation](https://docs.fivem.net/natives/?_0xD7EC8760)

## GetIsVehicleSecondaryColourCustom {#get_is_vehicle_secondary_colour_custom}

```rust
fn get_is_vehicle_secondary_colour_custom(vehicle: impl EntityArg) -> bool
fn try_get_is_vehicle_secondary_colour_custom(vehicle: impl EntityArg) -> Result<bool>
```

Lua: `GetIsVehicleSecondaryColourCustom` · Hash: `0x288AD228` · [Documentation](https://docs.fivem.net/natives/?_0x288AD228)

## GetLastPedInVehicleSeat {#get_last_ped_in_vehicle_seat}

```rust
fn get_last_ped_in_vehicle_seat(vehicle: impl EntityArg, seat_index: i32) -> i32
fn try_get_last_ped_in_vehicle_seat(vehicle: impl EntityArg, seat_index: i32) -> Result<i32>
```

Lua: `GetLastPedInVehicleSeat` · Hash: `0xF7C6792D` · [Documentation](https://docs.fivem.net/natives/?_0xF7C6792D)

## GetPedInVehicleSeat {#get_ped_in_vehicle_seat}

```rust
fn get_ped_in_vehicle_seat(vehicle: impl EntityArg, seat_index: i32) -> i32
fn try_get_ped_in_vehicle_seat(vehicle: impl EntityArg, seat_index: i32) -> Result<i32>
```

Lua: `GetPedInVehicleSeat` · Hash: `0x388FDE9A` · [Documentation](https://docs.fivem.net/natives/?_0x388FDE9A)

## GetTrainBackwardCarriage {#get_train_backward_carriage}

```rust
fn get_train_backward_carriage(train: impl EntityArg) -> i32
fn try_get_train_backward_carriage(train: impl EntityArg) -> Result<i32>
```

Lua: `GetTrainBackwardCarriage` · Hash: `0x456E34A` · [Documentation](https://docs.fivem.net/natives/?_0x456E34A)

## GetTrainCarriageEngine {#get_train_carriage_engine}

```rust
fn get_train_carriage_engine(train: impl EntityArg) -> i32
fn try_get_train_carriage_engine(train: impl EntityArg) -> Result<i32>
```

Lua: `GetTrainCarriageEngine` · Hash: `0x95070FA` · [Documentation](https://docs.fivem.net/natives/?_0x95070FA)

## GetTrainCarriageIndex {#get_train_carriage_index}

```rust
fn get_train_carriage_index(train: impl EntityArg) -> i32
fn try_get_train_carriage_index(train: impl EntityArg) -> Result<i32>
```

Lua: `GetTrainCarriageIndex` · Hash: `0x4B8285CF` · [Documentation](https://docs.fivem.net/natives/?_0x4B8285CF)

## GetTrainCruiseSpeed {#get_train_cruise_speed}

```rust
fn get_train_cruise_speed(train: impl EntityArg) -> f32
fn try_get_train_cruise_speed(train: impl EntityArg) -> Result<f32>
```

Lua: `GetTrainCruiseSpeed` · Hash: `0xA4921EF5` · [Documentation](https://docs.fivem.net/natives/?_0xA4921EF5)

## GetTrainDirection {#get_train_direction}

```rust
fn get_train_direction(train: impl EntityArg) -> bool
fn try_get_train_direction(train: impl EntityArg) -> Result<bool>
```

Lua: `GetTrainDirection` · Hash: `0x8DAF79B6` · [Documentation](https://docs.fivem.net/natives/?_0x8DAF79B6)

## GetTrainForwardCarriage {#get_train_forward_carriage}

```rust
fn get_train_forward_carriage(train: impl EntityArg) -> i32
fn try_get_train_forward_carriage(train: impl EntityArg) -> Result<i32>
```

Lua: `GetTrainForwardCarriage` · Hash: `0x24DC88D9` · [Documentation](https://docs.fivem.net/natives/?_0x24DC88D9)

## GetTrainState {#get_train_state}

```rust
fn get_train_state(train: impl EntityArg) -> i32
fn try_get_train_state(train: impl EntityArg) -> Result<i32>
```

Lua: `GetTrainState` · Hash: `0x81B50033` · [Documentation](https://docs.fivem.net/natives/?_0x81B50033)

## GetTrainTrackIndex {#get_train_track_index}

```rust
fn get_train_track_index(train: impl EntityArg) -> i32
fn try_get_train_track_index(train: impl EntityArg) -> Result<i32>
```

Lua: `GetTrainTrackIndex` · Hash: `0x9AA339D` · [Documentation](https://docs.fivem.net/natives/?_0x9AA339D)

## GetVehicleBodyHealth {#get_vehicle_body_health}

```rust
fn get_vehicle_body_health(vehicle: impl EntityArg) -> f32
fn try_get_vehicle_body_health(vehicle: impl EntityArg) -> Result<f32>
```

Lua: `GetVehicleBodyHealth` · Hash: `0x2B2FCC28` · [Documentation](https://docs.fivem.net/natives/?_0x2B2FCC28)

## GetVehicleColours {#get_vehicle_colours}

```rust
fn get_vehicle_colours(vehicle: impl EntityArg) -> (i32, i32)
fn try_get_vehicle_colours(vehicle: impl EntityArg) -> Result<(i32, i32)>
```

Lua: `GetVehicleColours` · Hash: `0x40D82D88` · [Documentation](https://docs.fivem.net/natives/?_0x40D82D88)

## GetVehicleCustomPrimaryColour {#get_vehicle_custom_primary_colour}

```rust
fn get_vehicle_custom_primary_colour(vehicle: impl EntityArg) -> (i32, i32, i32)
fn try_get_vehicle_custom_primary_colour(vehicle: impl EntityArg) -> Result<(i32, i32, i32)>
```

Lua: `GetVehicleCustomPrimaryColour` · Hash: `0x1C2B9FEF` · [Documentation](https://docs.fivem.net/natives/?_0x1C2B9FEF)

## GetVehicleCustomSecondaryColour {#get_vehicle_custom_secondary_colour}

```rust
fn get_vehicle_custom_secondary_colour(vehicle: impl EntityArg) -> (i32, i32, i32)
fn try_get_vehicle_custom_secondary_colour(vehicle: impl EntityArg) -> Result<(i32, i32, i32)>
```

Lua: `GetVehicleCustomSecondaryColour` · Hash: `0x3FF247A2` · [Documentation](https://docs.fivem.net/natives/?_0x3FF247A2)

## GetVehicleDashboardColour {#get_vehicle_dashboard_colour}

```rust
fn get_vehicle_dashboard_colour(vehicle: impl EntityArg, color: i32) -> i32
fn try_get_vehicle_dashboard_colour(vehicle: impl EntityArg, color: i32) -> Result<i32>
```

Lua: `GetVehicleDashboardColour` · Hash: `0xA0DBD08D` · [Documentation](https://docs.fivem.net/natives/?_0xA0DBD08D)

## GetVehicleDirtLevel {#get_vehicle_dirt_level}

```rust
fn get_vehicle_dirt_level(vehicle: impl EntityArg) -> f32
fn try_get_vehicle_dirt_level(vehicle: impl EntityArg) -> Result<f32>
```

Lua: `GetVehicleDirtLevel` · Hash: `0xFD15C065` · [Documentation](https://docs.fivem.net/natives/?_0xFD15C065)

## GetVehicleDoorLockStatus {#get_vehicle_door_lock_status}

```rust
fn get_vehicle_door_lock_status(vehicle: impl EntityArg) -> i32
fn try_get_vehicle_door_lock_status(vehicle: impl EntityArg) -> Result<i32>
```

Lua: `GetVehicleDoorLockStatus` · Hash: `0xD72CEF2` · [Documentation](https://docs.fivem.net/natives/?_0xD72CEF2)

## GetVehicleDoorStatus {#get_vehicle_door_status}

```rust
fn get_vehicle_door_status(vehicle: impl EntityArg, door_index: i32) -> i32
fn try_get_vehicle_door_status(vehicle: impl EntityArg, door_index: i32) -> Result<i32>
```

Lua: `GetVehicleDoorStatus` · Hash: `0x6E35C49C` · [Documentation](https://docs.fivem.net/natives/?_0x6E35C49C)

## GetVehicleEngineHealth {#get_vehicle_engine_health}

```rust
fn get_vehicle_engine_health(vehicle: impl EntityArg) -> f32
fn try_get_vehicle_engine_health(vehicle: impl EntityArg) -> Result<f32>
```

Lua: `GetVehicleEngineHealth` · Hash: `0x8880038A` · [Documentation](https://docs.fivem.net/natives/?_0x8880038A)

## GetVehicleExtraColours {#get_vehicle_extra_colours}

```rust
fn get_vehicle_extra_colours(vehicle: impl EntityArg) -> (i32, i32)
fn try_get_vehicle_extra_colours(vehicle: impl EntityArg) -> Result<(i32, i32)>
```

Lua: `GetVehicleExtraColours` · Hash: `0x80E4659B` · [Documentation](https://docs.fivem.net/natives/?_0x80E4659B)

## GetVehicleFlightNozzlePosition {#get_vehicle_flight_nozzle_position}

```rust
fn get_vehicle_flight_nozzle_position(vehicle: impl EntityArg) -> f32
fn try_get_vehicle_flight_nozzle_position(vehicle: impl EntityArg) -> Result<f32>
```

Lua: `GetVehicleFlightNozzlePosition` · Hash: `0xAD40AD55` · [Documentation](https://docs.fivem.net/natives/?_0xAD40AD55)

## GetVehicleHandbrake {#get_vehicle_handbrake}

```rust
fn get_vehicle_handbrake(vehicle: impl EntityArg) -> bool
fn try_get_vehicle_handbrake(vehicle: impl EntityArg) -> Result<bool>
```

Lua: `GetVehicleHandbrake` · Hash: `0x483B013C` · [Documentation](https://docs.fivem.net/natives/?_0x483B013C)

## GetVehicleHeadlightsColour {#get_vehicle_headlights_colour}

```rust
fn get_vehicle_headlights_colour(vehicle: impl EntityArg) -> i32
fn try_get_vehicle_headlights_colour(vehicle: impl EntityArg) -> Result<i32>
```

Lua: `GetVehicleHeadlightsColour` · Hash: `0xD7147656` · [Documentation](https://docs.fivem.net/natives/?_0xD7147656)

## GetVehicleHomingLockonState {#get_vehicle_homing_lockon_state}

```rust
fn get_vehicle_homing_lockon_state(vehicle: impl EntityArg) -> i32
fn try_get_vehicle_homing_lockon_state(vehicle: impl EntityArg) -> Result<i32>
```

Lua: `GetVehicleHomingLockonState` · Hash: `0xFBDE9FD8` · [Documentation](https://docs.fivem.net/natives/?_0xFBDE9FD8)

## GetVehicleHornType {#get_vehicle_horn_type}

```rust
fn get_vehicle_horn_type(vehicle: impl EntityArg) -> u32
fn try_get_vehicle_horn_type(vehicle: impl EntityArg) -> Result<u32>
```

Lua: `GetVehicleHornType` · Hash: `0xDEA49773` · [Documentation](https://docs.fivem.net/natives/?_0xDEA49773)

## GetVehicleInteriorColour {#get_vehicle_interior_colour}

```rust
fn get_vehicle_interior_colour(vehicle: impl EntityArg, color: i32) -> i32
fn try_get_vehicle_interior_colour(vehicle: impl EntityArg, color: i32) -> Result<i32>
```

Lua: `GetVehicleInteriorColour` · Hash: `0xCCFF3B6E` · [Documentation](https://docs.fivem.net/natives/?_0xCCFF3B6E)

## GetVehicleLightsState {#get_vehicle_lights_state}

```rust
fn get_vehicle_lights_state(vehicle: impl EntityArg) -> (bool, bool, bool)
fn try_get_vehicle_lights_state(vehicle: impl EntityArg) -> Result<(bool, bool, bool)>
```

Lua: `GetVehicleLightsState` · Hash: `0x7C278621` · [Documentation](https://docs.fivem.net/natives/?_0x7C278621)

## GetVehicleLivery {#get_vehicle_livery}

```rust
fn get_vehicle_livery(vehicle: impl EntityArg) -> i32
fn try_get_vehicle_livery(vehicle: impl EntityArg) -> Result<i32>
```

Lua: `GetVehicleLivery` · Hash: `0xEC82A51D` · [Documentation](https://docs.fivem.net/natives/?_0xEC82A51D)

## GetVehicleLockOnTarget {#get_vehicle_lock_on_target}

```rust
fn get_vehicle_lock_on_target(vehicle: impl EntityArg) -> i32
fn try_get_vehicle_lock_on_target(vehicle: impl EntityArg) -> Result<i32>
```

Lua: `GetVehicleLockOnTarget` · Hash: `0x4A557117` · [Documentation](https://docs.fivem.net/natives/?_0x4A557117)

## GetVehicleNeonColour {#get_vehicle_neon_colour}

```rust
fn get_vehicle_neon_colour(vehicle: impl EntityArg) -> (i32, i32, i32)
fn try_get_vehicle_neon_colour(vehicle: impl EntityArg) -> Result<(i32, i32, i32)>
```

Lua: `GetVehicleNeonColour` · Hash: `0xD9319DCB` · [Documentation](https://docs.fivem.net/natives/?_0xD9319DCB)

## GetVehicleNeonEnabled {#get_vehicle_neon_enabled}

```rust
fn get_vehicle_neon_enabled(vehicle: impl EntityArg, neon_index: i32) -> bool
fn try_get_vehicle_neon_enabled(vehicle: impl EntityArg, neon_index: i32) -> Result<bool>
```

Lua: `GetVehicleNeonEnabled` · Hash: `0x684BDBF2` · [Documentation](https://docs.fivem.net/natives/?_0x684BDBF2)

## GetVehicleNumberPlateText {#get_vehicle_number_plate_text}

```rust
fn get_vehicle_number_plate_text(vehicle: impl EntityArg) -> Option<String>
fn try_get_vehicle_number_plate_text(vehicle: impl EntityArg) -> Result<Option<String>>
```

Lua: `GetVehicleNumberPlateText` · Hash: `0xE8522D58` · [Documentation](https://docs.fivem.net/natives/?_0xE8522D58)

## GetVehicleNumberPlateTextIndex {#get_vehicle_number_plate_text_index}

```rust
fn get_vehicle_number_plate_text_index(vehicle: impl EntityArg) -> i32
fn try_get_vehicle_number_plate_text_index(vehicle: impl EntityArg) -> Result<i32>
```

Lua: `GetVehicleNumberPlateTextIndex` · Hash: `0x499747B6` · [Documentation](https://docs.fivem.net/natives/?_0x499747B6)

## GetVehiclePedIsIn {#get_vehicle_ped_is_in}

```rust
fn get_vehicle_ped_is_in(ped: impl EntityArg, last_vehicle: bool) -> i32
fn try_get_vehicle_ped_is_in(ped: impl EntityArg, last_vehicle: bool) -> Result<i32>
```

Lua: `GetVehiclePedIsIn` · Hash: `0xAFE92319` · [Documentation](https://docs.fivem.net/natives/?_0xAFE92319)

## GetVehiclePetrolTankHealth {#get_vehicle_petrol_tank_health}

```rust
fn get_vehicle_petrol_tank_health(vehicle: impl EntityArg) -> f32
fn try_get_vehicle_petrol_tank_health(vehicle: impl EntityArg) -> Result<f32>
```

Lua: `GetVehiclePetrolTankHealth` · Hash: `0xE41595CE` · [Documentation](https://docs.fivem.net/natives/?_0xE41595CE)

## GetVehicleRadioStationIndex {#get_vehicle_radio_station_index}

```rust
fn get_vehicle_radio_station_index(vehicle: impl EntityArg) -> i32
fn try_get_vehicle_radio_station_index(vehicle: impl EntityArg) -> Result<i32>
```

Lua: `GetVehicleRadioStationIndex` · Hash: `0x57037960` · [Documentation](https://docs.fivem.net/natives/?_0x57037960)

## GetVehicleRoofLivery {#get_vehicle_roof_livery}

```rust
fn get_vehicle_roof_livery(vehicle: impl EntityArg) -> i32
fn try_get_vehicle_roof_livery(vehicle: impl EntityArg) -> Result<i32>
```

Lua: `GetVehicleRoofLivery` · Hash: `0x872CF42` · [Documentation](https://docs.fivem.net/natives/?_0x872CF42)

## GetVehicleSteeringAngle {#get_vehicle_steering_angle}

```rust
fn get_vehicle_steering_angle(vehicle: impl EntityArg) -> f32
fn try_get_vehicle_steering_angle(vehicle: impl EntityArg) -> Result<f32>
```

Lua: `GetVehicleSteeringAngle` · Hash: `0x1382FCEA` · [Documentation](https://docs.fivem.net/natives/?_0x1382FCEA)

## GetVehicleTotalRepairs {#get_vehicle_total_repairs}

```rust
fn get_vehicle_total_repairs(vehicle: impl EntityArg) -> i32
fn try_get_vehicle_total_repairs(vehicle: impl EntityArg) -> Result<i32>
```

Lua: `GetVehicleTotalRepairs` · Hash: `0x9963D5F9` · [Documentation](https://docs.fivem.net/natives/?_0x9963D5F9)

## GetVehicleType {#get_vehicle_type}

```rust
fn get_vehicle_type(vehicle: impl EntityArg) -> Option<String>
fn try_get_vehicle_type(vehicle: impl EntityArg) -> Result<Option<String>>
```

Lua: `GetVehicleType` · Hash: `0xA273060E` · [Documentation](https://docs.fivem.net/natives/?_0xA273060E)

## GetVehicleTyreSmokeColor {#get_vehicle_tyre_smoke_color}

```rust
fn get_vehicle_tyre_smoke_color(vehicle: impl EntityArg) -> (i32, i32, i32)
fn try_get_vehicle_tyre_smoke_color(vehicle: impl EntityArg) -> Result<(i32, i32, i32)>
```

Lua: `GetVehicleTyreSmokeColor` · Hash: `0x75280015` · [Documentation](https://docs.fivem.net/natives/?_0x75280015)

## GetVehicleWheelType {#get_vehicle_wheel_type}

```rust
fn get_vehicle_wheel_type(vehicle: impl EntityArg) -> i32
fn try_get_vehicle_wheel_type(vehicle: impl EntityArg) -> Result<i32>
```

Lua: `GetVehicleWheelType` · Hash: `0xDA58D7AE` · [Documentation](https://docs.fivem.net/natives/?_0xDA58D7AE)

## GetVehicleWindowTint {#get_vehicle_window_tint}

```rust
fn get_vehicle_window_tint(vehicle: impl EntityArg) -> i32
fn try_get_vehicle_window_tint(vehicle: impl EntityArg) -> Result<i32>
```

Lua: `GetVehicleWindowTint` · Hash: `0x13D53892` · [Documentation](https://docs.fivem.net/natives/?_0x13D53892)

## HasVehicleBeenDamagedByBullets {#has_vehicle_been_damaged_by_bullets}

```rust
fn has_vehicle_been_damaged_by_bullets(vehicle: impl EntityArg) -> bool
fn try_has_vehicle_been_damaged_by_bullets(vehicle: impl EntityArg) -> Result<bool>
```

Lua: `HasVehicleBeenDamagedByBullets` · Hash: `0xB8AF3137` · [Documentation](https://docs.fivem.net/natives/?_0xB8AF3137)

## IsBoatAnchoredAndFrozen {#is_boat_anchored_and_frozen}

```rust
fn is_boat_anchored_and_frozen(vehicle: impl EntityArg) -> bool
fn try_is_boat_anchored_and_frozen(vehicle: impl EntityArg) -> Result<bool>
```

Lua: `IsBoatAnchoredAndFrozen` · Hash: `0xD5C39EE6` · [Documentation](https://docs.fivem.net/natives/?_0xD5C39EE6)

## IsBoatWrecked {#is_boat_wrecked}

```rust
fn is_boat_wrecked(vehicle: impl EntityArg) -> bool
fn try_is_boat_wrecked(vehicle: impl EntityArg) -> Result<bool>
```

Lua: `IsBoatWrecked` · Hash: `0x9049DB44` · [Documentation](https://docs.fivem.net/natives/?_0x9049DB44)

## IsHeliTailBoomBreakable {#is_heli_tail_boom_breakable}

```rust
fn is_heli_tail_boom_breakable(heli: impl EntityArg) -> bool
fn try_is_heli_tail_boom_breakable(heli: impl EntityArg) -> Result<bool>
```

Lua: `IsHeliTailBoomBreakable` · Hash: `0x23E46BD7` · [Documentation](https://docs.fivem.net/natives/?_0x23E46BD7)

## IsHeliTailBoomBroken {#is_heli_tail_boom_broken}

```rust
fn is_heli_tail_boom_broken(heli: impl EntityArg) -> bool
fn try_is_heli_tail_boom_broken(heli: impl EntityArg) -> Result<bool>
```

Lua: `IsHeliTailBoomBroken` · Hash: `0x2C59F987` · [Documentation](https://docs.fivem.net/natives/?_0x2C59F987)

## IsPedInAnyVehicle {#is_ped_in_any_vehicle}

```rust
fn is_ped_in_any_vehicle(ped: impl EntityArg) -> bool
fn try_is_ped_in_any_vehicle(ped: impl EntityArg) -> Result<bool>
```

Lua: `IsPedInAnyVehicle` · Hash: `0x3B0171EE` · [Documentation](https://docs.fivem.net/natives/?_0x3B0171EE)

## IsPedInVehicle {#is_ped_in_vehicle}

```rust
fn is_ped_in_vehicle(ped: impl EntityArg, vehicle: impl EntityArg) -> bool
fn try_is_ped_in_vehicle(ped: impl EntityArg, vehicle: impl EntityArg) -> Result<bool>
```

Lua: `IsPedInVehicle` · Hash: `0x7DA6BC83` · [Documentation](https://docs.fivem.net/natives/?_0x7DA6BC83)

## IsTrainCaboose {#is_train_caboose}

```rust
fn is_train_caboose(train: impl EntityArg) -> bool
fn try_is_train_caboose(train: impl EntityArg) -> Result<bool>
```

Lua: `IsTrainCaboose` · Hash: `0xFA9336E5` · [Documentation](https://docs.fivem.net/natives/?_0xFA9336E5)

## IsVehicleEngineStarting {#is_vehicle_engine_starting}

```rust
fn is_vehicle_engine_starting(vehicle: impl EntityArg) -> bool
fn try_is_vehicle_engine_starting(vehicle: impl EntityArg) -> Result<bool>
```

Lua: `IsVehicleEngineStarting` · Hash: `0xBB340D04` · [Documentation](https://docs.fivem.net/natives/?_0xBB340D04)

## IsVehicleExtraTurnedOn {#is_vehicle_extra_turned_on}

```rust
fn is_vehicle_extra_turned_on(vehicle: impl EntityArg, extra_id: i32) -> bool
fn try_is_vehicle_extra_turned_on(vehicle: impl EntityArg, extra_id: i32) -> Result<bool>
```

Lua: `IsVehicleExtraTurnedOn` · Hash: `0x42098B5` · [Documentation](https://docs.fivem.net/natives/?_0x42098B5)

## IsVehicleSirenOn {#is_vehicle_siren_on}

```rust
fn is_vehicle_siren_on(vehicle: impl EntityArg) -> bool
fn try_is_vehicle_siren_on(vehicle: impl EntityArg) -> Result<bool>
```

Lua: `IsVehicleSirenOn` · Hash: `0x25EB5873` · [Documentation](https://docs.fivem.net/natives/?_0x25EB5873)

## IsVehicleTyreBurst {#is_vehicle_tyre_burst}

```rust
fn is_vehicle_tyre_burst(vehicle: impl EntityArg, wheel_id: i32, completely: bool) -> bool
fn try_is_vehicle_tyre_burst(vehicle: impl EntityArg, wheel_id: i32, completely: bool) -> Result<bool>
```

Lua: `IsVehicleTyreBurst` · Hash: `0x48C80210` · [Documentation](https://docs.fivem.net/natives/?_0x48C80210)

## IsVehicleWindowIntact {#is_vehicle_window_intact}

```rust
fn is_vehicle_window_intact(vehicle: impl EntityArg, window_index: i32) -> bool
fn try_is_vehicle_window_intact(vehicle: impl EntityArg, window_index: i32) -> Result<bool>
```

Lua: `IsVehicleWindowIntact` · Hash: `0xAC4EF23D` · [Documentation](https://docs.fivem.net/natives/?_0xAC4EF23D)

## SetPedIntoVehicle {#set_ped_into_vehicle}

```rust
fn set_ped_into_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, seat_index: i32)
fn try_set_ped_into_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, seat_index: i32) -> Result<()>
```

Lua: `SetPedIntoVehicle` · Hash: `0x7500C79` · [Documentation](https://docs.fivem.net/natives/?_0x7500C79)

## SetVehicleAlarm {#set_vehicle_alarm}

```rust
fn set_vehicle_alarm(vehicle: impl EntityArg, state: bool)
fn try_set_vehicle_alarm(vehicle: impl EntityArg, state: bool) -> Result<()>
```

Lua: `SetVehicleAlarm` · Hash: `0x24877D84` · [Documentation](https://docs.fivem.net/natives/?_0x24877D84)

## SetVehicleBodyHealth {#set_vehicle_body_health}

```rust
fn set_vehicle_body_health(vehicle: impl EntityArg, value: f32)
fn try_set_vehicle_body_health(vehicle: impl EntityArg, value: f32) -> Result<()>
```

Lua: `SetVehicleBodyHealth` · Hash: `0x920C2517` · [Documentation](https://docs.fivem.net/natives/?_0x920C2517)

## SetVehicleColourCombination {#set_vehicle_colour_combination}

```rust
fn set_vehicle_colour_combination(vehicle: impl EntityArg, color_combination: i32)
fn try_set_vehicle_colour_combination(vehicle: impl EntityArg, color_combination: i32) -> Result<()>
```

Lua: `SetVehicleColourCombination` · Hash: `0xA557AEAD` · [Documentation](https://docs.fivem.net/natives/?_0xA557AEAD)

## SetVehicleColours {#set_vehicle_colours}

```rust
fn set_vehicle_colours(vehicle: impl EntityArg, color_primary: i32, color_secondary: i32)
fn try_set_vehicle_colours(vehicle: impl EntityArg, color_primary: i32, color_secondary: i32) -> Result<()>
```

Lua: `SetVehicleColours` · Hash: `0x57F24253` · [Documentation](https://docs.fivem.net/natives/?_0x57F24253)

## SetVehicleCustomPrimaryColour {#set_vehicle_custom_primary_colour}

```rust
fn set_vehicle_custom_primary_colour(vehicle: impl EntityArg, r: i32, g: i32, b: i32)
fn try_set_vehicle_custom_primary_colour(vehicle: impl EntityArg, r: i32, g: i32, b: i32) -> Result<()>
```

Lua: `SetVehicleCustomPrimaryColour` · Hash: `0x8DF9F9BC` · [Documentation](https://docs.fivem.net/natives/?_0x8DF9F9BC)

## SetVehicleCustomSecondaryColour {#set_vehicle_custom_secondary_colour}

```rust
fn set_vehicle_custom_secondary_colour(vehicle: impl EntityArg, r: i32, g: i32, b: i32)
fn try_set_vehicle_custom_secondary_colour(vehicle: impl EntityArg, r: i32, g: i32, b: i32) -> Result<()>
```

Lua: `SetVehicleCustomSecondaryColour` · Hash: `0x9D77259E` · [Documentation](https://docs.fivem.net/natives/?_0x9D77259E)

## SetVehicleDirtLevel {#set_vehicle_dirt_level}

```rust
fn set_vehicle_dirt_level(vehicle: impl EntityArg, dirt_level: f32)
fn try_set_vehicle_dirt_level(vehicle: impl EntityArg, dirt_level: f32) -> Result<()>
```

Lua: `SetVehicleDirtLevel` · Hash: `0x2B39128B` · [Documentation](https://docs.fivem.net/natives/?_0x2B39128B)

## SetVehicleDoorBroken {#set_vehicle_door_broken}

```rust
fn set_vehicle_door_broken(vehicle: impl EntityArg, door_index: i32, delete_door: bool)
fn try_set_vehicle_door_broken(vehicle: impl EntityArg, door_index: i32, delete_door: bool) -> Result<()>
```

Lua: `SetVehicleDoorBroken` · Hash: `0x8147FEA7` · [Documentation](https://docs.fivem.net/natives/?_0x8147FEA7)

## SetVehicleDoorsLocked {#set_vehicle_doors_locked}

```rust
fn set_vehicle_doors_locked(vehicle: impl EntityArg, door_lock_status: i32)
fn try_set_vehicle_doors_locked(vehicle: impl EntityArg, door_lock_status: i32) -> Result<()>
```

Lua: `SetVehicleDoorsLocked` · Hash: `0x4CDD35D0` · [Documentation](https://docs.fivem.net/natives/?_0x4CDD35D0)

## SetVehicleNumberPlateText {#set_vehicle_number_plate_text}

```rust
fn set_vehicle_number_plate_text(vehicle: impl EntityArg, plate_text: impl StrArg)
fn try_set_vehicle_number_plate_text(vehicle: impl EntityArg, plate_text: impl StrArg) -> Result<()>
```

Lua: `SetVehicleNumberPlateText` · Hash: `0x400F9556` · [Documentation](https://docs.fivem.net/natives/?_0x400F9556)

## TaskEnterVehicle {#task_enter_vehicle}

```rust
fn task_enter_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, timeout: i32, seat_index: i32, speed: f32, flag: i32, p6: i32)
fn try_task_enter_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, timeout: i32, seat_index: i32, speed: f32, flag: i32, p6: i32) -> Result<()>
```

Lua: `TaskEnterVehicle` · Hash: `0xB8689B4E` · [Documentation](https://docs.fivem.net/natives/?_0xB8689B4E)

## TaskEveryoneLeaveVehicle {#task_everyone_leave_vehicle}

```rust
fn task_everyone_leave_vehicle(vehicle: impl EntityArg)
fn try_task_everyone_leave_vehicle(vehicle: impl EntityArg) -> Result<()>
```

Lua: `TaskEveryoneLeaveVehicle` · Hash: `0xC1971F30` · [Documentation](https://docs.fivem.net/natives/?_0xC1971F30)

## TaskLeaveAnyVehicle {#task_leave_any_vehicle}

```rust
fn task_leave_any_vehicle(ped: impl EntityArg, p1: i32, flags: i32)
fn try_task_leave_any_vehicle(ped: impl EntityArg, p1: i32, flags: i32) -> Result<()>
```

Lua: `TaskLeaveAnyVehicle` · Hash: `0xDBDD79FA` · [Documentation](https://docs.fivem.net/natives/?_0xDBDD79FA)

## TaskLeaveVehicle {#task_leave_vehicle}

```rust
fn task_leave_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, flags: i32)
fn try_task_leave_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, flags: i32) -> Result<()>
```

Lua: `TaskLeaveVehicle` · Hash: `0x7B1141C6` · [Documentation](https://docs.fivem.net/natives/?_0x7B1141C6)

## TaskWarpPedIntoVehicle {#task_warp_ped_into_vehicle}

```rust
fn task_warp_ped_into_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, seat_index: i32)
fn try_task_warp_ped_into_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, seat_index: i32) -> Result<()>
```

Lua: `TaskWarpPedIntoVehicle` · Hash: `0x65D4A35D` · [Documentation](https://docs.fivem.net/natives/?_0x65D4A35D)
