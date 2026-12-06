---
title: Peds
---

# Peds

The natives of `fivers::natives::server` for peds. See [Natives](index.md) for how their parameters and results map to Rust.

## AddPedDecorationFromHashes {#add_ped_decoration_from_hashes}

```rust
fn add_ped_decoration_from_hashes(ped: impl EntityArg, collection: impl HashArg, overlay: impl HashArg)
fn try_add_ped_decoration_from_hashes(ped: impl EntityArg, collection: impl HashArg, overlay: impl HashArg) -> Result<()>
```

Lua: `AddPedDecorationFromHashes` · Hash: `0x70559AC7` · [Documentation](https://docs.fivem.net/natives/?_0x70559AC7)

Also known as `ApplyPedOverlay`, `SetPedDecoration`.

## ClearPedProp {#clear_ped_prop}

```rust
fn clear_ped_prop(ped: impl EntityArg, prop_id: i32)
fn try_clear_ped_prop(ped: impl EntityArg, prop_id: i32) -> Result<()>
```

Lua: `ClearPedProp` · Hash: `0x2D23D743` · [Documentation](https://docs.fivem.net/natives/?_0x2D23D743)

## ClearPedSecondaryTask {#clear_ped_secondary_task}

```rust
fn clear_ped_secondary_task(ped: impl EntityArg)
fn try_clear_ped_secondary_task(ped: impl EntityArg) -> Result<()>
```

Lua: `ClearPedSecondaryTask` · Hash: `0xA635F451` · [Documentation](https://docs.fivem.net/natives/?_0xA635F451)

## ClearPedTasks {#clear_ped_tasks}

```rust
fn clear_ped_tasks(ped: impl EntityArg)
fn try_clear_ped_tasks(ped: impl EntityArg) -> Result<()>
```

Lua: `ClearPedTasks` · Hash: `0xDE3316AB` · [Documentation](https://docs.fivem.net/natives/?_0xDE3316AB)

## ClearPedTasksImmediately {#clear_ped_tasks_immediately}

```rust
fn clear_ped_tasks_immediately(ped: impl EntityArg)
fn try_clear_ped_tasks_immediately(ped: impl EntityArg) -> Result<()>
```

Lua: `ClearPedTasksImmediately` · Hash: `0xBC045625` · [Documentation](https://docs.fivem.net/natives/?_0xBC045625)

## CreatePed {#create_ped}

```rust
fn create_ped(ped_type: i32, model_hash: impl HashArg, x: f32, y: f32, z: f32, heading: f32, is_network: bool, b_script_host_ped: bool) -> i32
fn try_create_ped(ped_type: i32, model_hash: impl HashArg, x: f32, y: f32, z: f32, heading: f32, is_network: bool, b_script_host_ped: bool) -> Result<i32>
```

Lua: `CreatePed` · Hash: `0x389EF71` · [Documentation](https://docs.fivem.net/natives/?_0x389EF71)

## GetAllPeds {#get_all_peds}

```rust
fn get_all_peds<T: DeserializeOwned>() -> T
fn try_get_all_peds<T: DeserializeOwned>() -> Result<T>
```

Lua: `GetAllPeds` · Hash: `0xB8584FEF` · [Documentation](https://docs.fivem.net/natives/?_0xB8584FEF)

## GetCurrentPedWeapon {#get_current_ped_weapon}

```rust
fn get_current_ped_weapon(ped: impl EntityArg) -> u32
fn try_get_current_ped_weapon(ped: impl EntityArg) -> Result<u32>
```

Lua: `GetCurrentPedWeapon` · Hash: `0xB0237302` · [Documentation](https://docs.fivem.net/natives/?_0xB0237302)

## GetPedArmour {#get_ped_armour}

```rust
fn get_ped_armour(ped: impl EntityArg) -> i32
fn try_get_ped_armour(ped: impl EntityArg) -> Result<i32>
```

Lua: `GetPedArmour` · Hash: `0x2CE311A7` · [Documentation](https://docs.fivem.net/natives/?_0x2CE311A7)

## GetPedCauseOfDeath {#get_ped_cause_of_death}

```rust
fn get_ped_cause_of_death(ped: impl EntityArg) -> u32
fn try_get_ped_cause_of_death(ped: impl EntityArg) -> Result<u32>
```

Lua: `GetPedCauseOfDeath` · Hash: `0x63458C27` · [Documentation](https://docs.fivem.net/natives/?_0x63458C27)

## GetPedDesiredHeading {#get_ped_desired_heading}

```rust
fn get_ped_desired_heading(ped: impl EntityArg) -> f32
fn try_get_ped_desired_heading(ped: impl EntityArg) -> Result<f32>
```

Lua: `GetPedDesiredHeading` · Hash: `0xC182F76E` · [Documentation](https://docs.fivem.net/natives/?_0xC182F76E)

## GetPedMaxHealth {#get_ped_max_health}

```rust
fn get_ped_max_health(ped: impl EntityArg) -> i32
fn try_get_ped_max_health(ped: impl EntityArg) -> Result<i32>
```

Lua: `GetPedMaxHealth` · Hash: `0xA45B6C8D` · [Documentation](https://docs.fivem.net/natives/?_0xA45B6C8D)

## GetPedRelationshipGroupHash {#get_ped_relationship_group_hash}

```rust
fn get_ped_relationship_group_hash(ped: impl EntityArg) -> u32
fn try_get_ped_relationship_group_hash(ped: impl EntityArg) -> Result<u32>
```

Lua: `GetPedRelationshipGroupHash` · Hash: `0x354F283C` · [Documentation](https://docs.fivem.net/natives/?_0x354F283C)

## GetPedScriptTaskCommand {#get_ped_script_task_command}

```rust
fn get_ped_script_task_command(ped: impl EntityArg) -> u32
fn try_get_ped_script_task_command(ped: impl EntityArg) -> Result<u32>
```

Lua: `GetPedScriptTaskCommand` · Hash: `0x84FE084` · [Documentation](https://docs.fivem.net/natives/?_0x84FE084)

## GetPedScriptTaskStage {#get_ped_script_task_stage}

```rust
fn get_ped_script_task_stage(ped: impl EntityArg) -> i32
fn try_get_ped_script_task_stage(ped: impl EntityArg) -> Result<i32>
```

Lua: `GetPedScriptTaskStage` · Hash: `0x44B0E5E2` · [Documentation](https://docs.fivem.net/natives/?_0x44B0E5E2)

## GetPedSourceOfDamage {#get_ped_source_of_damage}

```rust
fn get_ped_source_of_damage(ped: impl EntityArg) -> i32
fn try_get_ped_source_of_damage(ped: impl EntityArg) -> Result<i32>
```

Lua: `GetPedSourceOfDamage` · Hash: `0x535DB43F` · [Documentation](https://docs.fivem.net/natives/?_0x535DB43F)

## GetPedSourceOfDeath {#get_ped_source_of_death}

```rust
fn get_ped_source_of_death(ped: impl EntityArg) -> i32
fn try_get_ped_source_of_death(ped: impl EntityArg) -> Result<i32>
```

Lua: `GetPedSourceOfDeath` · Hash: `0x84ADF9EB` · [Documentation](https://docs.fivem.net/natives/?_0x84ADF9EB)

## GetPedSpecificTaskType {#get_ped_specific_task_type}

```rust
fn get_ped_specific_task_type(ped: impl EntityArg, index: i32) -> i32
fn try_get_ped_specific_task_type(ped: impl EntityArg, index: i32) -> Result<i32>
```

Lua: `GetPedSpecificTaskType` · Hash: `0x7F4563D3` · [Documentation](https://docs.fivem.net/natives/?_0x7F4563D3)

## GetPedStealthMovement {#get_ped_stealth_movement}

```rust
fn get_ped_stealth_movement(ped: impl EntityArg) -> bool
fn try_get_ped_stealth_movement(ped: impl EntityArg) -> Result<bool>
```

Lua: `GetPedStealthMovement` · Hash: `0x40321B83` · [Documentation](https://docs.fivem.net/natives/?_0x40321B83)

## GetSeatPedIsUsing {#get_seat_ped_is_using}

```rust
fn get_seat_ped_is_using(ped: impl EntityArg) -> i32
fn try_get_seat_ped_is_using(ped: impl EntityArg) -> Result<i32>
```

Lua: `GetSeatPedIsUsing` · Hash: `0x57B78C17` · [Documentation](https://docs.fivem.net/natives/?_0x57B78C17)

## GetSelectedPedWeapon {#get_selected_ped_weapon}

```rust
fn get_selected_ped_weapon(ped: impl EntityArg) -> u32
fn try_get_selected_ped_weapon(ped: impl EntityArg) -> Result<u32>
```

Lua: `GetSelectedPedWeapon` · Hash: `0xD240123E` · [Documentation](https://docs.fivem.net/natives/?_0xD240123E)

## GiveWeaponComponentToPed {#give_weapon_component_to_ped}

```rust
fn give_weapon_component_to_ped(ped: impl EntityArg, weapon_hash: impl HashArg, component_hash: impl HashArg)
fn try_give_weapon_component_to_ped(ped: impl EntityArg, weapon_hash: impl HashArg, component_hash: impl HashArg) -> Result<()>
```

Lua: `GiveWeaponComponentToPed` · Hash: `0x3E1E286D` · [Documentation](https://docs.fivem.net/natives/?_0x3E1E286D)

## GiveWeaponToPed {#give_weapon_to_ped}

```rust
fn give_weapon_to_ped(ped: impl EntityArg, weapon_hash: impl HashArg, ammo_count: i32, is_hidden: bool, b_force_in_hand: bool)
fn try_give_weapon_to_ped(ped: impl EntityArg, weapon_hash: impl HashArg, ammo_count: i32, is_hidden: bool, b_force_in_hand: bool) -> Result<()>
```

Lua: `GiveWeaponToPed` · Hash: `0xC4D88A85` · [Documentation](https://docs.fivem.net/natives/?_0xC4D88A85)

## IsPedHandcuffed {#is_ped_handcuffed}

```rust
fn is_ped_handcuffed(ped: impl EntityArg) -> bool
fn try_is_ped_handcuffed(ped: impl EntityArg) -> Result<bool>
```

Lua: `IsPedHandcuffed` · Hash: `0x25865633` · [Documentation](https://docs.fivem.net/natives/?_0x25865633)

## IsPedOnMount {#is_ped_on_mount}

```rust
fn is_ped_on_mount(ped: impl EntityArg) -> bool
fn try_is_ped_on_mount(ped: impl EntityArg) -> Result<bool>
```

Lua: `IsPedOnMount` · Hash: `0x43103006` · [Documentation](https://docs.fivem.net/natives/?_0x43103006)

## IsPedRagdoll {#is_ped_ragdoll}

```rust
fn is_ped_ragdoll(ped: impl EntityArg) -> bool
fn try_is_ped_ragdoll(ped: impl EntityArg) -> Result<bool>
```

Lua: `IsPedRagdoll` · Hash: `0xC833BBE1` · [Documentation](https://docs.fivem.net/natives/?_0xC833BBE1)

## IsPedStrafing {#is_ped_strafing}

```rust
fn is_ped_strafing(ped: impl EntityArg) -> bool
fn try_is_ped_strafing(ped: impl EntityArg) -> Result<bool>
```

Lua: `IsPedStrafing` · Hash: `0xEFEED13C` · [Documentation](https://docs.fivem.net/natives/?_0xEFEED13C)

## IsPedUsingActionMode {#is_ped_using_action_mode}

```rust
fn is_ped_using_action_mode(ped: impl EntityArg) -> bool
fn try_is_ped_using_action_mode(ped: impl EntityArg) -> Result<bool>
```

Lua: `IsPedUsingActionMode` · Hash: `0x5AE7EDA2` · [Documentation](https://docs.fivem.net/natives/?_0x5AE7EDA2)

## RemoveAllPedWeapons {#remove_all_ped_weapons}

```rust
fn remove_all_ped_weapons(ped: impl EntityArg, p1: bool)
fn try_remove_all_ped_weapons(ped: impl EntityArg, p1: bool) -> Result<()>
```

Lua: `RemoveAllPedWeapons` · Hash: `0xA44CE817` · [Documentation](https://docs.fivem.net/natives/?_0xA44CE817)

## RemoveWeaponComponentFromPed {#remove_weapon_component_from_ped}

```rust
fn remove_weapon_component_from_ped(ped: impl EntityArg, weapon_hash: impl HashArg, component_hash: impl HashArg)
fn try_remove_weapon_component_from_ped(ped: impl EntityArg, weapon_hash: impl HashArg, component_hash: impl HashArg) -> Result<()>
```

Lua: `RemoveWeaponComponentFromPed` · Hash: `0x412AA00D` · [Documentation](https://docs.fivem.net/natives/?_0x412AA00D)

## RemoveWeaponFromPed {#remove_weapon_from_ped}

```rust
fn remove_weapon_from_ped(ped: impl EntityArg, weapon_hash: impl HashArg)
fn try_remove_weapon_from_ped(ped: impl EntityArg, weapon_hash: impl HashArg) -> Result<()>
```

Lua: `RemoveWeaponFromPed` · Hash: `0x9C37F220` · [Documentation](https://docs.fivem.net/natives/?_0x9C37F220)

## SetCurrentPedWeapon {#set_current_ped_weapon}

```rust
fn set_current_ped_weapon(ped: impl EntityArg, weapon_hash: impl HashArg, b_force_in_hand: bool)
fn try_set_current_ped_weapon(ped: impl EntityArg, weapon_hash: impl HashArg, b_force_in_hand: bool) -> Result<()>
```

Lua: `SetCurrentPedWeapon` · Hash: `0xB8278882` · [Documentation](https://docs.fivem.net/natives/?_0xB8278882)

## SetPedAmmo {#set_ped_ammo}

```rust
fn set_ped_ammo(ped: impl EntityArg, weapon_hash: impl HashArg, ammo: i32)
fn try_set_ped_ammo(ped: impl EntityArg, weapon_hash: impl HashArg, ammo: i32) -> Result<()>
```

Lua: `SetPedAmmo` · Hash: `0xBF90DF1A` · [Documentation](https://docs.fivem.net/natives/?_0xBF90DF1A)

## SetPedArmour {#set_ped_armour}

```rust
fn set_ped_armour(ped: impl EntityArg, amount: i32)
fn try_set_ped_armour(ped: impl EntityArg, amount: i32) -> Result<()>
```

Lua: `SetPedArmour` · Hash: `0x4E3A0CC4` · [Documentation](https://docs.fivem.net/natives/?_0x4E3A0CC4)

## SetPedCanRagdoll {#set_ped_can_ragdoll}

```rust
fn set_ped_can_ragdoll(ped: impl EntityArg, toggle: bool)
fn try_set_ped_can_ragdoll(ped: impl EntityArg, toggle: bool) -> Result<()>
```

Lua: `SetPedCanRagdoll` · Hash: `0xCF1384C4` · [Documentation](https://docs.fivem.net/natives/?_0xCF1384C4)

## SetPedComponentVariation {#set_ped_component_variation}

```rust
fn set_ped_component_variation(ped: impl EntityArg, component_id: i32, drawable_id: i32, texture_id: i32, palette_id: i32)
fn try_set_ped_component_variation(ped: impl EntityArg, component_id: i32, drawable_id: i32, texture_id: i32, palette_id: i32) -> Result<()>
```

Lua: `SetPedComponentVariation` · Hash: `0xD4F7B05C` · [Documentation](https://docs.fivem.net/natives/?_0xD4F7B05C)

## SetPedConfigFlag {#set_ped_config_flag}

```rust
fn set_ped_config_flag(ped: impl EntityArg, flag_id: i32, value: bool)
fn try_set_ped_config_flag(ped: impl EntityArg, flag_id: i32, value: bool) -> Result<()>
```

Lua: `SetPedConfigFlag` · Hash: `0x9CFBE10D` · [Documentation](https://docs.fivem.net/natives/?_0x9CFBE10D)

## SetPedDefaultComponentVariation {#set_ped_default_component_variation}

```rust
fn set_ped_default_component_variation(ped: impl EntityArg)
fn try_set_ped_default_component_variation(ped: impl EntityArg) -> Result<()>
```

Lua: `SetPedDefaultComponentVariation` · Hash: `0xC866A984` · [Documentation](https://docs.fivem.net/natives/?_0xC866A984)

## SetPedEyeColor {#set_ped_eye_color}

```rust
fn set_ped_eye_color(ped: impl EntityArg, index: i32)
fn try_set_ped_eye_color(ped: impl EntityArg, index: i32) -> Result<()>
```

Lua: `SetPedEyeColor` · Hash: `0xEC09DB1B` · [Documentation](https://docs.fivem.net/natives/?_0xEC09DB1B)

## SetPedFaceFeature {#set_ped_face_feature}

```rust
fn set_ped_face_feature(ped: impl EntityArg, index: i32, scale: f32)
fn try_set_ped_face_feature(ped: impl EntityArg, index: i32, scale: f32) -> Result<()>
```

Lua: `SetPedFaceFeature` · Hash: `0x6C8D4458` · [Documentation](https://docs.fivem.net/natives/?_0x6C8D4458)

## SetPedHairTint {#set_ped_hair_tint}

```rust
fn set_ped_hair_tint(ped: impl EntityArg, color_id: i32, highlight_color_id: i32)
fn try_set_ped_hair_tint(ped: impl EntityArg, color_id: i32, highlight_color_id: i32) -> Result<()>
```

Lua: `SetPedHairTint` · Hash: `0xA23FE32C` · [Documentation](https://docs.fivem.net/natives/?_0xA23FE32C)

Also known as `SetPedHairColor`.

## SetPedHeadBlendData {#set_ped_head_blend_data}

```rust
fn set_ped_head_blend_data(ped: impl EntityArg, shape_first_id: i32, shape_second_id: i32, shape_third_id: i32, skin_first_id: i32, skin_second_id: i32, skin_third_id: i32, shape_mix: f32, skin_mix: f32, third_mix: f32, is_parent: bool)
fn try_set_ped_head_blend_data(ped: impl EntityArg, shape_first_id: i32, shape_second_id: i32, shape_third_id: i32, skin_first_id: i32, skin_second_id: i32, skin_third_id: i32, shape_mix: f32, skin_mix: f32, third_mix: f32, is_parent: bool) -> Result<()>
```

Lua: `SetPedHeadBlendData` · Hash: `0x60746B88` · [Documentation](https://docs.fivem.net/natives/?_0x60746B88)

## SetPedHeadOverlay {#set_ped_head_overlay}

```rust
fn set_ped_head_overlay(ped: impl EntityArg, overlay_id: i32, index: i32, opacity: f32)
fn try_set_ped_head_overlay(ped: impl EntityArg, overlay_id: i32, index: i32, opacity: f32) -> Result<()>
```

Lua: `SetPedHeadOverlay` · Hash: `0xD28DBA90` · [Documentation](https://docs.fivem.net/natives/?_0xD28DBA90)

## SetPedHeadOverlayColor {#set_ped_head_overlay_color}

```rust
fn set_ped_head_overlay_color(ped: impl EntityArg, overlay_id: i32, color_type: i32, color_id: i32, second_color_id: i32)
fn try_set_ped_head_overlay_color(ped: impl EntityArg, overlay_id: i32, color_type: i32, color_id: i32, second_color_id: i32) -> Result<()>
```

Lua: `SetPedHeadOverlayColor` · Hash: `0x78935A27` · [Documentation](https://docs.fivem.net/natives/?_0x78935A27)

## SetPedPropIndex {#set_ped_prop_index}

```rust
fn set_ped_prop_index(ped: impl EntityArg, component_id: i32, drawable_id: i32, texture_id: i32, attach: bool)
fn try_set_ped_prop_index(ped: impl EntityArg, component_id: i32, drawable_id: i32, texture_id: i32, attach: bool) -> Result<()>
```

Lua: `SetPedPropIndex` · Hash: `0x829F2E2` · [Documentation](https://docs.fivem.net/natives/?_0x829F2E2)

## SetPedRandomComponentVariation {#set_ped_random_component_variation}

```rust
fn set_ped_random_component_variation(ped: impl EntityArg, p1: i32)
fn try_set_ped_random_component_variation(ped: impl EntityArg, p1: i32) -> Result<()>
```

Lua: `SetPedRandomComponentVariation` · Hash: `0x4111BA46` · [Documentation](https://docs.fivem.net/natives/?_0x4111BA46)

## SetPedRandomProps {#set_ped_random_props}

```rust
fn set_ped_random_props(ped: impl EntityArg)
fn try_set_ped_random_props(ped: impl EntityArg) -> Result<()>
```

Lua: `SetPedRandomProps` · Hash: `0xE3318E0E` · [Documentation](https://docs.fivem.net/natives/?_0xE3318E0E)

## SetPedResetFlag {#set_ped_reset_flag}

```rust
fn set_ped_reset_flag(ped: impl EntityArg, flag_id: i32, do_reset: bool)
fn try_set_ped_reset_flag(ped: impl EntityArg, flag_id: i32, do_reset: bool) -> Result<()>
```

Lua: `SetPedResetFlag` · Hash: `0xCFF6FF66` · [Documentation](https://docs.fivem.net/natives/?_0xCFF6FF66)

## SetPedToRagdoll {#set_ped_to_ragdoll}

```rust
fn set_ped_to_ragdoll(ped: impl EntityArg, min_time: i32, max_time: i32, ragdoll_type: i32, b_abort_if_injured: bool, b_abort_if_dead: bool, b_force_script_control: bool)
fn try_set_ped_to_ragdoll(ped: impl EntityArg, min_time: i32, max_time: i32, ragdoll_type: i32, b_abort_if_injured: bool, b_abort_if_dead: bool, b_force_script_control: bool) -> Result<()>
```

Lua: `SetPedToRagdoll` · Hash: `0x83CB5052` · [Documentation](https://docs.fivem.net/natives/?_0x83CB5052)

## SetPedToRagdollWithFall {#set_ped_to_ragdoll_with_fall}

```rust
fn set_ped_to_ragdoll_with_fall(ped: impl EntityArg, min_time: i32, max_time: i32, n_fall_type: i32, dir_x: f32, dir_y: f32, dir_z: f32, f_ground_height: f32, grab1_x: f32, grab1_y: f32, grab1_z: f32, grab2_x: f32, grab2_y: f32, grab2_z: f32)
fn try_set_ped_to_ragdoll_with_fall(ped: impl EntityArg, min_time: i32, max_time: i32, n_fall_type: i32, dir_x: f32, dir_y: f32, dir_z: f32, f_ground_height: f32, grab1_x: f32, grab1_y: f32, grab1_z: f32, grab2_x: f32, grab2_y: f32, grab2_z: f32) -> Result<()>
```

Lua: `SetPedToRagdollWithFall` · Hash: `0xFA12E286` · [Documentation](https://docs.fivem.net/natives/?_0xFA12E286)

## TaskCombatPed {#task_combat_ped}

```rust
fn task_combat_ped(ped: impl EntityArg, target_ped: impl EntityArg, p2: i32, p3: i32)
fn try_task_combat_ped(ped: impl EntityArg, target_ped: impl EntityArg, p2: i32, p3: i32) -> Result<()>
```

Lua: `TaskCombatPed` · Hash: `0xCB0D8932` · [Documentation](https://docs.fivem.net/natives/?_0xCB0D8932)

## TaskReactAndFleePed {#task_react_and_flee_ped}

```rust
fn task_react_and_flee_ped(ped: impl EntityArg, flee_target: impl EntityArg)
fn try_task_react_and_flee_ped(ped: impl EntityArg, flee_target: impl EntityArg) -> Result<()>
```

Lua: `TaskReactAndFleePed` · Hash: `0x8A632BD8` · [Documentation](https://docs.fivem.net/natives/?_0x8A632BD8)
