---
title: Players
---

# Players

The natives of `fivers::natives::server` for players. See [Natives](index.md) for how their parameters and results map to Rust.

## CanPlayerStartCommerceSession {#can_player_start_commerce_session}

```rust
fn can_player_start_commerce_session(player_src: impl StrArg) -> bool
fn try_can_player_start_commerce_session(player_src: impl StrArg) -> Result<bool>
```

Lua: `CanPlayerStartCommerceSession` · Hash: `0x429461C3` · [Documentation](https://docs.fivem.net/natives/?_0x429461C3)

## ClearPlayerWantedLevel {#clear_player_wanted_level}

```rust
fn clear_player_wanted_level(player: impl StrArg)
fn try_clear_player_wanted_level(player: impl StrArg) -> Result<()>
```

Lua: `ClearPlayerWantedLevel` · Hash: `0x54EA5BCC` · [Documentation](https://docs.fivem.net/natives/?_0x54EA5BCC)

## DoesPlayerExist {#does_player_exist}

```rust
fn does_player_exist(player_src: impl StrArg) -> bool
fn try_does_player_exist(player_src: impl StrArg) -> Result<bool>
```

Lua: `DoesPlayerExist` · Hash: `0x12038599` · [Documentation](https://docs.fivem.net/natives/?_0x12038599)

## DoesPlayerOwnSku {#does_player_own_sku}

```rust
fn does_player_own_sku(player_src: impl StrArg, sku_id: i32) -> bool
fn try_does_player_own_sku(player_src: impl StrArg, sku_id: i32) -> Result<bool>
```

Lua: `DoesPlayerOwnSku` · Hash: `0x167ABA27` · [Documentation](https://docs.fivem.net/natives/?_0x167ABA27)

## DoesPlayerOwnSkuExt {#does_player_own_sku_ext}

```rust
fn does_player_own_sku_ext(player_src: impl StrArg, sku_id: i32) -> bool
fn try_does_player_own_sku_ext(player_src: impl StrArg, sku_id: i32) -> Result<bool>
```

Lua: `DoesPlayerOwnSkuExt` · Hash: `0xDEF0480B` · [Documentation](https://docs.fivem.net/natives/?_0xDEF0480B)

## DropPlayer {#drop_player}

```rust
fn drop_player(player_src: impl StrArg, reason: impl StrArg)
fn try_drop_player(player_src: impl StrArg, reason: impl StrArg) -> Result<()>
```

Lua: `DropPlayer` · Hash: `0xBA0613E1` · [Documentation](https://docs.fivem.net/natives/?_0xBA0613E1)

## GetAirDragMultiplierForPlayersVehicle {#get_air_drag_multiplier_for_players_vehicle}

```rust
fn get_air_drag_multiplier_for_players_vehicle(player_src: impl StrArg) -> f32
fn try_get_air_drag_multiplier_for_players_vehicle(player_src: impl StrArg) -> Result<f32>
```

Lua: `GetAirDragMultiplierForPlayersVehicle` · Hash: `0x62FC38D0` · [Documentation](https://docs.fivem.net/natives/?_0x62FC38D0)

## GetNumPlayerIdentifiers {#get_num_player_identifiers}

```rust
fn get_num_player_identifiers(player_src: impl StrArg) -> i32
fn try_get_num_player_identifiers(player_src: impl StrArg) -> Result<i32>
```

Lua: `GetNumPlayerIdentifiers` · Hash: `0xFF7F66AB` · [Documentation](https://docs.fivem.net/natives/?_0xFF7F66AB)

## GetNumPlayerIndices {#get_num_player_indices}

```rust
fn get_num_player_indices() -> i32
fn try_get_num_player_indices() -> Result<i32>
```

Lua: `GetNumPlayerIndices` · Hash: `0x63D13184` · [Documentation](https://docs.fivem.net/natives/?_0x63D13184)

## GetNumPlayerTokens {#get_num_player_tokens}

```rust
fn get_num_player_tokens(player_src: impl StrArg) -> i32
fn try_get_num_player_tokens(player_src: impl StrArg) -> Result<i32>
```

Lua: `GetNumPlayerTokens` · Hash: `0x619E4A3D` · [Documentation](https://docs.fivem.net/natives/?_0x619E4A3D)

## GetPlayerCameraRotation {#get_player_camera_rotation}

```rust
fn get_player_camera_rotation(player_src: impl StrArg) -> Vector3
fn try_get_player_camera_rotation(player_src: impl StrArg) -> Result<Vector3>
```

Lua: `GetPlayerCameraRotation` · Hash: `0x433C765D` · [Documentation](https://docs.fivem.net/natives/?_0x433C765D)

## GetPlayerEndpoint {#get_player_endpoint}

```rust
fn get_player_endpoint(player_src: impl StrArg) -> Option<String>
fn try_get_player_endpoint(player_src: impl StrArg) -> Result<Option<String>>
```

Lua: `GetPlayerEndpoint` · Hash: `0xFEE404F9` · [Documentation](https://docs.fivem.net/natives/?_0xFEE404F9)

## GetPlayerFakeWantedLevel {#get_player_fake_wanted_level}

```rust
fn get_player_fake_wanted_level(player_src: impl StrArg) -> i32
fn try_get_player_fake_wanted_level(player_src: impl StrArg) -> Result<i32>
```

Lua: `GetPlayerFakeWantedLevel` · Hash: `0x98D244` · [Documentation](https://docs.fivem.net/natives/?_0x98D244)

## GetPlayerFocusPos {#get_player_focus_pos}

```rust
fn get_player_focus_pos(player_src: impl StrArg) -> Vector3
fn try_get_player_focus_pos(player_src: impl StrArg) -> Result<Vector3>
```

Lua: `GetPlayerFocusPos` · Hash: `0x586F80FF` · [Documentation](https://docs.fivem.net/natives/?_0x586F80FF)

## GetPlayerFromIndex {#get_player_from_index}

```rust
fn get_player_from_index(index: i32) -> Option<String>
fn try_get_player_from_index(index: i32) -> Result<Option<String>>
```

Lua: `GetPlayerFromIndex` · Hash: `0xC8A9CE08` · [Documentation](https://docs.fivem.net/natives/?_0xC8A9CE08)

## GetPlayerGuid {#get_player_guid}

```rust
fn get_player_guid(player_src: impl StrArg) -> Option<String>
fn try_get_player_guid(player_src: impl StrArg) -> Result<Option<String>>
```

Lua: `GetPlayerGuid` · Hash: `0xE52D9680` · [Documentation](https://docs.fivem.net/natives/?_0xE52D9680)

## GetPlayerIdentifier {#get_player_identifier}

```rust
fn get_player_identifier(player_src: impl StrArg, identifer_index: i32) -> Option<String>
fn try_get_player_identifier(player_src: impl StrArg, identifer_index: i32) -> Result<Option<String>>
```

Lua: `GetPlayerIdentifier` · Hash: `0x7302DBCF` · [Documentation](https://docs.fivem.net/natives/?_0x7302DBCF)

## GetPlayerIdentifierByType {#get_player_identifier_by_type}

```rust
fn get_player_identifier_by_type(player_src: impl StrArg, identifier_type: impl StrArg) -> Option<String>
fn try_get_player_identifier_by_type(player_src: impl StrArg, identifier_type: impl StrArg) -> Result<Option<String>>
```

Lua: `GetPlayerIdentifierByType` · Hash: `0xA61C8FC6` · [Documentation](https://docs.fivem.net/natives/?_0xA61C8FC6)

## GetPlayerInvincible {#get_player_invincible}

```rust
fn get_player_invincible(player_src: impl StrArg) -> bool
fn try_get_player_invincible(player_src: impl StrArg) -> Result<bool>
```

Lua: `GetPlayerInvincible` · Hash: `0x680C90EE` · [Documentation](https://docs.fivem.net/natives/?_0x680C90EE)

## GetPlayerLastMsg {#get_player_last_msg}

```rust
fn get_player_last_msg(player_src: impl StrArg) -> i32
fn try_get_player_last_msg(player_src: impl StrArg) -> Result<i32>
```

Lua: `GetPlayerLastMsg` · Hash: `0x427E8E6A` · [Documentation](https://docs.fivem.net/natives/?_0x427E8E6A)

## GetPlayerMaxArmour {#get_player_max_armour}

```rust
fn get_player_max_armour(player_src: impl StrArg) -> i32
fn try_get_player_max_armour(player_src: impl StrArg) -> Result<i32>
```

Lua: `GetPlayerMaxArmour` · Hash: `0x2A50657` · [Documentation](https://docs.fivem.net/natives/?_0x2A50657)

## GetPlayerMaxHealth {#get_player_max_health}

```rust
fn get_player_max_health(player_src: impl StrArg) -> i32
fn try_get_player_max_health(player_src: impl StrArg) -> Result<i32>
```

Lua: `GetPlayerMaxHealth` · Hash: `0x8154E470` · [Documentation](https://docs.fivem.net/natives/?_0x8154E470)

## GetPlayerMeleeWeaponDamageModifier {#get_player_melee_weapon_damage_modifier}

```rust
fn get_player_melee_weapon_damage_modifier(player_id: impl StrArg) -> f32
fn try_get_player_melee_weapon_damage_modifier(player_id: impl StrArg) -> Result<f32>
```

Lua: `GetPlayerMeleeWeaponDamageModifier` · Hash: `0x8689A825` · [Documentation](https://docs.fivem.net/natives/?_0x8689A825)

## GetPlayerName {#get_player_name}

```rust
fn get_player_name(player_src: impl StrArg) -> Option<String>
fn try_get_player_name(player_src: impl StrArg) -> Result<Option<String>>
```

Lua: `GetPlayerName` · Hash: `0x406B4B20` · [Documentation](https://docs.fivem.net/natives/?_0x406B4B20)

## GetPlayerPed {#get_player_ped}

```rust
fn get_player_ped(player_src: impl StrArg) -> i32
fn try_get_player_ped(player_src: impl StrArg) -> Result<i32>
```

Lua: `GetPlayerPed` · Hash: `0x6E31E993` · [Documentation](https://docs.fivem.net/natives/?_0x6E31E993)

## GetPlayerPeerStatistics {#get_player_peer_statistics}

```rust
fn get_player_peer_statistics(player_src: impl StrArg, peer_statistic: i32) -> i32
fn try_get_player_peer_statistics(player_src: impl StrArg, peer_statistic: i32) -> Result<i32>
```

Lua: `GetPlayerPeerStatistics` · Hash: `0x9A928294` · [Documentation](https://docs.fivem.net/natives/?_0x9A928294)

## GetPlayerPing {#get_player_ping}

```rust
fn get_player_ping(player_src: impl StrArg) -> i32
fn try_get_player_ping(player_src: impl StrArg) -> Result<i32>
```

Lua: `GetPlayerPing` · Hash: `0xFF1290D4` · [Documentation](https://docs.fivem.net/natives/?_0xFF1290D4)

## GetPlayerRoutingBucket {#get_player_routing_bucket}

```rust
fn get_player_routing_bucket(player_src: impl StrArg) -> i32
fn try_get_player_routing_bucket(player_src: impl StrArg) -> Result<i32>
```

Lua: `GetPlayerRoutingBucket` · Hash: `0x52441C34` · [Documentation](https://docs.fivem.net/natives/?_0x52441C34)

## GetPlayerTeam {#get_player_team}

```rust
fn get_player_team(player_src: impl StrArg) -> i32
fn try_get_player_team(player_src: impl StrArg) -> Result<i32>
```

Lua: `GetPlayerTeam` · Hash: `0x9873E404` · [Documentation](https://docs.fivem.net/natives/?_0x9873E404)

## GetPlayerTimeInPursuit {#get_player_time_in_pursuit}

```rust
fn get_player_time_in_pursuit(player_src: impl StrArg, last_pursuit: bool) -> i32
fn try_get_player_time_in_pursuit(player_src: impl StrArg, last_pursuit: bool) -> Result<i32>
```

Lua: `GetPlayerTimeInPursuit` · Hash: `0x7ADE63E1` · [Documentation](https://docs.fivem.net/natives/?_0x7ADE63E1)

## GetPlayerTimeOnline {#get_player_time_online}

```rust
fn get_player_time_online(player_src: impl StrArg) -> i32
fn try_get_player_time_online(player_src: impl StrArg) -> Result<i32>
```

Lua: `GetPlayerTimeOnline` · Hash: `0x67D2E605` · [Documentation](https://docs.fivem.net/natives/?_0x67D2E605)

## GetPlayerToken {#get_player_token}

```rust
fn get_player_token(player_src: impl StrArg, index: i32) -> Option<String>
fn try_get_player_token(player_src: impl StrArg, index: i32) -> Result<Option<String>>
```

Lua: `GetPlayerToken` · Hash: `0x54C06897` · [Documentation](https://docs.fivem.net/natives/?_0x54C06897)

## GetPlayerWantedCentrePosition {#get_player_wanted_centre_position}

```rust
fn get_player_wanted_centre_position(player_src: impl StrArg) -> Vector3
fn try_get_player_wanted_centre_position(player_src: impl StrArg) -> Result<Vector3>
```

Lua: `GetPlayerWantedCentrePosition` · Hash: `0x821F2D2C` · [Documentation](https://docs.fivem.net/natives/?_0x821F2D2C)

## GetPlayerWantedLevel {#get_player_wanted_level}

```rust
fn get_player_wanted_level(player_src: impl StrArg) -> i32
fn try_get_player_wanted_level(player_src: impl StrArg) -> Result<i32>
```

Lua: `GetPlayerWantedLevel` · Hash: `0xBDCDD163` · [Documentation](https://docs.fivem.net/natives/?_0xBDCDD163)

## GetPlayerWeaponDamageModifier {#get_player_weapon_damage_modifier}

```rust
fn get_player_weapon_damage_modifier(player_id: impl StrArg) -> f32
fn try_get_player_weapon_damage_modifier(player_id: impl StrArg) -> Result<f32>
```

Lua: `GetPlayerWeaponDamageModifier` · Hash: `0x2A3D7CDA` · [Documentation](https://docs.fivem.net/natives/?_0x2A3D7CDA)

## GetPlayerWeaponDefenseModifier {#get_player_weapon_defense_modifier}

```rust
fn get_player_weapon_defense_modifier(player_id: impl StrArg) -> f32
fn try_get_player_weapon_defense_modifier(player_id: impl StrArg) -> Result<f32>
```

Lua: `GetPlayerWeaponDefenseModifier` · Hash: `0xF1543251` · [Documentation](https://docs.fivem.net/natives/?_0xF1543251)

## GetPlayerWeaponDefenseModifier_2 {#get_player_weapon_defense_modifier_2}

```rust
fn get_player_weapon_defense_modifier_2(player_id: impl StrArg) -> f32
fn try_get_player_weapon_defense_modifier_2(player_id: impl StrArg) -> Result<f32>
```

Lua: `GetPlayerWeaponDefenseModifier_2` · Hash: `0x986B65FF` · [Documentation](https://docs.fivem.net/natives/?_0x986B65FF)

## GetVehicleDoorsLockedForPlayer {#get_vehicle_doors_locked_for_player}

```rust
fn get_vehicle_doors_locked_for_player(vehicle: impl EntityArg) -> i32
fn try_get_vehicle_doors_locked_for_player(vehicle: impl EntityArg) -> Result<i32>
```

Lua: `GetVehicleDoorsLockedForPlayer` · Hash: `0x1DC50247` · [Documentation](https://docs.fivem.net/natives/?_0x1DC50247)

## HasVehicleBeenOwnedByPlayer {#has_vehicle_been_owned_by_player}

```rust
fn has_vehicle_been_owned_by_player(vehicle: impl EntityArg) -> bool
fn try_has_vehicle_been_owned_by_player(vehicle: impl EntityArg) -> Result<bool>
```

Lua: `HasVehicleBeenOwnedByPlayer` · Hash: `0xE4E83A5B` · [Documentation](https://docs.fivem.net/natives/?_0xE4E83A5B)

## IsPedAPlayer {#is_ped_a_player}

```rust
fn is_ped_a_player(ped: impl EntityArg) -> bool
fn try_is_ped_a_player(ped: impl EntityArg) -> Result<bool>
```

Lua: `IsPedAPlayer` · Hash: `0x404794CA` · [Documentation](https://docs.fivem.net/natives/?_0x404794CA)

## IsPlayerAceAllowed {#is_player_ace_allowed}

```rust
fn is_player_ace_allowed(player_src: impl StrArg, object: impl StrArg) -> bool
fn try_is_player_ace_allowed(player_src: impl StrArg, object: impl StrArg) -> Result<bool>
```

Lua: `IsPlayerAceAllowed` · Hash: `0xDEDAE23D` · [Documentation](https://docs.fivem.net/natives/?_0xDEDAE23D)

## IsPlayerCommerceInfoLoaded {#is_player_commerce_info_loaded}

```rust
fn is_player_commerce_info_loaded(player_src: impl StrArg) -> bool
fn try_is_player_commerce_info_loaded(player_src: impl StrArg) -> Result<bool>
```

Lua: `IsPlayerCommerceInfoLoaded` · Hash: `0xBEFE93F4` · [Documentation](https://docs.fivem.net/natives/?_0xBEFE93F4)

## IsPlayerCommerceInfoLoadedExt {#is_player_commerce_info_loaded_ext}

```rust
fn is_player_commerce_info_loaded_ext(player_src: impl StrArg) -> bool
fn try_is_player_commerce_info_loaded_ext(player_src: impl StrArg) -> Result<bool>
```

Lua: `IsPlayerCommerceInfoLoadedExt` · Hash: `0x1D14F4FE` · [Documentation](https://docs.fivem.net/natives/?_0x1D14F4FE)

## IsPlayerEvadingWantedLevel {#is_player_evading_wanted_level}

```rust
fn is_player_evading_wanted_level(player_src: impl StrArg) -> bool
fn try_is_player_evading_wanted_level(player_src: impl StrArg) -> Result<bool>
```

Lua: `IsPlayerEvadingWantedLevel` · Hash: `0x89A3881A` · [Documentation](https://docs.fivem.net/natives/?_0x89A3881A)

## IsPlayerInFreeCamMode {#is_player_in_free_cam_mode}

```rust
fn is_player_in_free_cam_mode(player_src: impl StrArg) -> bool
fn try_is_player_in_free_cam_mode(player_src: impl StrArg) -> Result<bool>
```

Lua: `IsPlayerInFreeCamMode` · Hash: `0x1F14F2AC` · [Documentation](https://docs.fivem.net/natives/?_0x1F14F2AC)

## IsPlayerUsingSuperJump {#is_player_using_super_jump}

```rust
fn is_player_using_super_jump(player_src: impl StrArg) -> bool
fn try_is_player_using_super_jump(player_src: impl StrArg) -> Result<bool>
```

Lua: `IsPlayerUsingSuperJump` · Hash: `0xC7D2C20C` · [Documentation](https://docs.fivem.net/natives/?_0xC7D2C20C)

## LoadPlayerCommerceData {#load_player_commerce_data}

```rust
fn load_player_commerce_data(player_src: impl StrArg)
fn try_load_player_commerce_data(player_src: impl StrArg) -> Result<()>
```

Lua: `LoadPlayerCommerceData` · Hash: `0xA8F63EAB` · [Documentation](https://docs.fivem.net/natives/?_0xA8F63EAB)

## LoadPlayerCommerceDataExt {#load_player_commerce_data_ext}

```rust
fn load_player_commerce_data_ext(player_src: impl StrArg)
fn try_load_player_commerce_data_ext(player_src: impl StrArg) -> Result<()>
```

Lua: `LoadPlayerCommerceDataExt` · Hash: `0x7995539E` · [Documentation](https://docs.fivem.net/natives/?_0x7995539E)

## MumbleIsPlayerMuted {#mumble_is_player_muted}

```rust
fn mumble_is_player_muted(player_src: i32) -> bool
fn try_mumble_is_player_muted(player_src: i32) -> Result<bool>
```

Lua: `MumbleIsPlayerMuted` · Hash: `0x1D5D50C2` · [Documentation](https://docs.fivem.net/natives/?_0x1D5D50C2)

## MumbleSetPlayerMuted {#mumble_set_player_muted}

```rust
fn mumble_set_player_muted(player_src: i32, toggle: bool)
fn try_mumble_set_player_muted(player_src: i32, toggle: bool) -> Result<()>
```

Lua: `MumbleSetPlayerMuted` · Hash: `0xCC6C2EB1` · [Documentation](https://docs.fivem.net/natives/?_0xCC6C2EB1)

## NetworkGetVoiceProximityOverrideForPlayer {#network_get_voice_proximity_override_for_player}

```rust
fn network_get_voice_proximity_override_for_player(player_src: impl StrArg) -> Vector3
fn try_network_get_voice_proximity_override_for_player(player_src: impl StrArg) -> Result<Vector3>
```

Lua: `NetworkGetVoiceProximityOverrideForPlayer` · Hash: `0xFFEEF513` · [Documentation](https://docs.fivem.net/natives/?_0xFFEEF513)

## RequestPlayerCommerceSession {#request_player_commerce_session}

```rust
fn request_player_commerce_session(player_src: impl StrArg, sku_id: i32)
fn try_request_player_commerce_session(player_src: impl StrArg, sku_id: i32) -> Result<()>
```

Lua: `RequestPlayerCommerceSession` · Hash: `0x96F93CCE` · [Documentation](https://docs.fivem.net/natives/?_0x96F93CCE)

## SetPlayerControl {#set_player_control}

```rust
fn set_player_control(player: impl StrArg, b_has_control: bool, flags: i32)
fn try_set_player_control(player: impl StrArg, b_has_control: bool, flags: i32) -> Result<()>
```

Lua: `SetPlayerControl` · Hash: `0xD17AFCD8` · [Documentation](https://docs.fivem.net/natives/?_0xD17AFCD8)

## SetPlayerCullingRadius {#set_player_culling_radius}

```rust
fn set_player_culling_radius(player_src: impl StrArg, radius: f32)
fn try_set_player_culling_radius(player_src: impl StrArg, radius: f32) -> Result<()>
```

Lua: `SetPlayerCullingRadius` · Hash: `0x8A2FBAD4` · [Documentation](https://docs.fivem.net/natives/?_0x8A2FBAD4)

## SetPlayerInvincible {#set_player_invincible}

```rust
fn set_player_invincible(player: impl StrArg, b_invincible: bool)
fn try_set_player_invincible(player: impl StrArg, b_invincible: bool) -> Result<()>
```

Lua: `SetPlayerInvincible` · Hash: `0xDFB9A2A2` · [Documentation](https://docs.fivem.net/natives/?_0xDFB9A2A2)

## SetPlayerModel {#set_player_model}

```rust
fn set_player_model(player: impl StrArg, model: impl HashArg)
fn try_set_player_model(player: impl StrArg, model: impl HashArg) -> Result<()>
```

Lua: `SetPlayerModel` · Hash: `0x774A4C54` · [Documentation](https://docs.fivem.net/natives/?_0x774A4C54)

## SetPlayerName {#set_player_name}

```rust
fn set_player_name(player_src: impl StrArg, name: impl StrArg) -> bool
fn try_set_player_name(player_src: impl StrArg, name: impl StrArg) -> Result<bool>
```

Lua: `SetPlayerName` · Hash: `0xD9857112` · [Documentation](https://docs.fivem.net/natives/?_0xD9857112)

## SetPlayerRoutingBucket {#set_player_routing_bucket}

```rust
fn set_player_routing_bucket(player_src: impl StrArg, bucket: i32)
fn try_set_player_routing_bucket(player_src: impl StrArg, bucket: i32) -> Result<()>
```

Lua: `SetPlayerRoutingBucket` · Hash: `0x6504EB38` · [Documentation](https://docs.fivem.net/natives/?_0x6504EB38)

## SetPlayerWantedLevel {#set_player_wanted_level}

```rust
fn set_player_wanted_level(player: impl StrArg, wanted_level: i32, delayed_response: bool)
fn try_set_player_wanted_level(player: impl StrArg, wanted_level: i32, delayed_response: bool) -> Result<()>
```

Lua: `SetPlayerWantedLevel` · Hash: `0xB7A0914B` · [Documentation](https://docs.fivem.net/natives/?_0xB7A0914B)

## TempBanPlayer {#temp_ban_player}

```rust
fn temp_ban_player(player_src: impl StrArg, reason: impl StrArg)
fn try_temp_ban_player(player_src: impl StrArg, reason: impl StrArg) -> Result<()>
```

Lua: `TempBanPlayer` · Hash: `0x1E35DBBA` · [Documentation](https://docs.fivem.net/natives/?_0x1E35DBBA)
