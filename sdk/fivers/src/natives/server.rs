//! Natives of the `server` API set.
//!
//! Written by `native-gen` (tools/native-gen) from the Cfx.re native
//! declarations. Do not edit: run the generator again.
//!
//! Each native has a function that panics if the native fails, as Lua
//! raises an error, and a `try_` function that returns the error. The
//! parameters and results are those of the Lua functions; the Lua name
//! of each function is a search alias of the documentation, and each
//! function links to the official documentation of its native.

#![allow(clippy::too_many_arguments, clippy::needless_borrow)]

#[allow(unused_imports)]
use serde::{de::DeserializeOwned, Serialize};

#[allow(unused_imports)]
use super::ok;
#[allow(unused_imports)]
use crate::args::{EntityArg, FuncArg, HashArg, StrArg};
use crate::error::Result;
#[allow(unused_imports)]
use crate::msgpack;
use crate::native::{NativeCall, ResultKind};
#[allow(unused_imports)]
use crate::types::Vector3;


/// `AddBlipForArea` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x6228F159).
///
/// Native `_ADD_BLIP_FOR_AREA` (`0x6228F159`). Panics if the native fails, as Lua
/// raises an error; [`try_add_blip_for_area`] returns the error instead.
#[doc(alias = "AddBlipForArea")]
#[doc(alias = "_ADD_BLIP_FOR_AREA")]
#[track_caller]
pub fn add_blip_for_area(x: f32, y: f32, z: f32, width: f32, height: f32) -> i32 {
    ok(try_add_blip_for_area(x, y, z, width, height))
}

/// Like [`add_blip_for_area`], but returns the error instead of panicking.
#[doc(alias = "AddBlipForArea")]
pub fn try_add_blip_for_area(x: f32, y: f32, z: f32, width: f32, height: f32) -> Result<i32> {
    let results = NativeCall::new()
        .float(x)
        .float(y)
        .float(z)
        .float(width)
        .float(height)
        .invoke(0x6228F159, ResultKind::Int)?;
    Ok(results.int(0))
}

#[doc(hidden)]
pub use self::add_blip_for_area as n_0xce5d0e5e315db238;
#[doc(hidden)]
pub use self::try_add_blip_for_area as try_n_0xce5d0e5e315db238;

/// `AddBlipForCoord` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC6F43D0E).
///
/// Native `ADD_BLIP_FOR_COORD` (`0xC6F43D0E`). Panics if the native fails, as Lua
/// raises an error; [`try_add_blip_for_coord`] returns the error instead.
#[doc(alias = "AddBlipForCoord")]
#[doc(alias = "ADD_BLIP_FOR_COORD")]
#[track_caller]
pub fn add_blip_for_coord(x: f32, y: f32, z: f32) -> i32 {
    ok(try_add_blip_for_coord(x, y, z))
}

/// Like [`add_blip_for_coord`], but returns the error instead of panicking.
#[doc(alias = "AddBlipForCoord")]
pub fn try_add_blip_for_coord(x: f32, y: f32, z: f32) -> Result<i32> {
    let results = NativeCall::new()
        .float(x)
        .float(y)
        .float(z)
        .invoke(0xC6F43D0E, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `AddBlipForEntity` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x30822554).
///
/// Native `ADD_BLIP_FOR_ENTITY` (`0x30822554`). Panics if the native fails, as Lua
/// raises an error; [`try_add_blip_for_entity`] returns the error instead.
#[doc(alias = "AddBlipForEntity")]
#[doc(alias = "ADD_BLIP_FOR_ENTITY")]
#[track_caller]
pub fn add_blip_for_entity(entity: impl EntityArg) -> i32 {
    ok(try_add_blip_for_entity(entity))
}

/// Like [`add_blip_for_entity`], but returns the error instead of panicking.
#[doc(alias = "AddBlipForEntity")]
pub fn try_add_blip_for_entity(entity: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x30822554, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `AddBlipForRadius` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x4626756C).
///
/// Native `ADD_BLIP_FOR_RADIUS` (`0x4626756C`). Panics if the native fails, as Lua
/// raises an error; [`try_add_blip_for_radius`] returns the error instead.
#[doc(alias = "AddBlipForRadius")]
#[doc(alias = "ADD_BLIP_FOR_RADIUS")]
#[track_caller]
pub fn add_blip_for_radius(pos_x: f32, pos_y: f32, pos_z: f32, radius: f32) -> i32 {
    ok(try_add_blip_for_radius(pos_x, pos_y, pos_z, radius))
}

/// Like [`add_blip_for_radius`], but returns the error instead of panicking.
#[doc(alias = "AddBlipForRadius")]
pub fn try_add_blip_for_radius(pos_x: f32, pos_y: f32, pos_z: f32, radius: f32) -> Result<i32> {
    let results = NativeCall::new()
        .float(pos_x)
        .float(pos_y)
        .float(pos_z)
        .float(radius)
        .invoke(0x4626756C, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `AddConvarChangeListener` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xAB7F7241).
///
/// Native `ADD_CONVAR_CHANGE_LISTENER` (`0xAB7F7241`). Panics if the native fails, as Lua
/// raises an error; [`try_add_convar_change_listener`] returns the error instead.
#[doc(alias = "AddConvarChangeListener")]
#[doc(alias = "ADD_CONVAR_CHANGE_LISTENER")]
#[track_caller]
pub fn add_convar_change_listener(con_var_filter: impl StrArg, handler: impl FuncArg) -> i32 {
    ok(try_add_convar_change_listener(con_var_filter, handler))
}

/// Like [`add_convar_change_listener`], but returns the error instead of panicking.
#[doc(alias = "AddConvarChangeListener")]
pub fn try_add_convar_change_listener(con_var_filter: impl StrArg, handler: impl FuncArg) -> Result<i32> {
    let con_var_filter = con_var_filter.to_str_arg();
    let handler = handler.to_ref_string();
    let results = NativeCall::new()
        .str_opt(con_var_filter.as_deref())
        .str(&handler)
        .invoke(0xAB7F7241, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `AddPedDecorationFromHashes` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x70559AC7).
///
/// Native `ADD_PED_DECORATION_FROM_HASHES` (`0x70559AC7`). Panics if the native fails, as Lua
/// raises an error; [`try_add_ped_decoration_from_hashes`] returns the error instead.
#[doc(alias = "AddPedDecorationFromHashes")]
#[doc(alias = "ADD_PED_DECORATION_FROM_HASHES")]
#[track_caller]
pub fn add_ped_decoration_from_hashes(ped: impl EntityArg, collection: impl HashArg, overlay: impl HashArg) {
    ok(try_add_ped_decoration_from_hashes(ped, collection, overlay))
}

/// Like [`add_ped_decoration_from_hashes`], but returns the error instead of panicking.
#[doc(alias = "AddPedDecorationFromHashes")]
pub fn try_add_ped_decoration_from_hashes(ped: impl EntityArg, collection: impl HashArg, overlay: impl HashArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(collection.to_hash() as i32))
        .int(i64::from(overlay.to_hash() as i32))
        .invoke(0x70559AC7, ResultKind::Void)?;
    Ok(())
}

#[doc(hidden)]
pub use self::add_ped_decoration_from_hashes as apply_ped_overlay;
#[doc(hidden)]
pub use self::try_add_ped_decoration_from_hashes as try_apply_ped_overlay;

#[doc(hidden)]
pub use self::add_ped_decoration_from_hashes as set_ped_decoration;
#[doc(hidden)]
pub use self::try_add_ped_decoration_from_hashes as try_set_ped_decoration;

/// `AddStateBagChangeHandler` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x5BA35AAF).
///
/// Native `ADD_STATE_BAG_CHANGE_HANDLER` (`0x5BA35AAF`). Panics if the native fails, as Lua
/// raises an error; [`try_add_state_bag_change_handler`] returns the error instead.
#[doc(alias = "AddStateBagChangeHandler")]
#[doc(alias = "ADD_STATE_BAG_CHANGE_HANDLER")]
#[track_caller]
pub fn add_state_bag_change_handler(key_filter: impl StrArg, bag_filter: impl StrArg, handler: impl FuncArg) -> i32 {
    ok(try_add_state_bag_change_handler(key_filter, bag_filter, handler))
}

/// Like [`add_state_bag_change_handler`], but returns the error instead of panicking.
#[doc(alias = "AddStateBagChangeHandler")]
pub fn try_add_state_bag_change_handler(key_filter: impl StrArg, bag_filter: impl StrArg, handler: impl FuncArg) -> Result<i32> {
    let key_filter = key_filter.to_str_arg();
    let bag_filter = bag_filter.to_str_arg();
    let handler = handler.to_ref_string();
    let results = NativeCall::new()
        .str_opt(key_filter.as_deref())
        .str_opt(bag_filter.as_deref())
        .str(&handler)
        .invoke(0x5BA35AAF, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `ApplyForceToEntity` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC1C0855A).
///
/// Native `APPLY_FORCE_TO_ENTITY` (`0xC1C0855A`). Panics if the native fails, as Lua
/// raises an error; [`try_apply_force_to_entity`] returns the error instead.
#[doc(alias = "ApplyForceToEntity")]
#[doc(alias = "APPLY_FORCE_TO_ENTITY")]
#[track_caller]
pub fn apply_force_to_entity(entity: impl EntityArg, force_type: i32, x: f32, y: f32, z: f32, off_x: f32, off_y: f32, off_z: f32, n_component: i32, b_local_force: bool, b_local_offset: bool, b_scale_by_mass: bool, b_play_audio: bool, b_scale_by_time_warp: bool) {
    ok(try_apply_force_to_entity(entity, force_type, x, y, z, off_x, off_y, off_z, n_component, b_local_force, b_local_offset, b_scale_by_mass, b_play_audio, b_scale_by_time_warp))
}

/// Like [`apply_force_to_entity`], but returns the error instead of panicking.
#[doc(alias = "ApplyForceToEntity")]
pub fn try_apply_force_to_entity(entity: impl EntityArg, force_type: i32, x: f32, y: f32, z: f32, off_x: f32, off_y: f32, off_z: f32, n_component: i32, b_local_force: bool, b_local_offset: bool, b_scale_by_mass: bool, b_play_audio: bool, b_scale_by_time_warp: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .int(i64::from(force_type))
        .float(x)
        .float(y)
        .float(z)
        .float(off_x)
        .float(off_y)
        .float(off_z)
        .int(i64::from(n_component))
        .bool(b_local_force)
        .bool(b_local_offset)
        .bool(b_scale_by_mass)
        .bool(b_play_audio)
        .bool(b_scale_by_time_warp)
        .invoke(0xC1C0855A, ResultKind::Void)?;
    Ok(())
}

/// `CanPlayerStartCommerceSession` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x429461C3).
///
/// Native `CAN_PLAYER_START_COMMERCE_SESSION` (`0x429461C3`). Panics if the native fails, as Lua
/// raises an error; [`try_can_player_start_commerce_session`] returns the error instead.
#[doc(alias = "CanPlayerStartCommerceSession")]
#[doc(alias = "CAN_PLAYER_START_COMMERCE_SESSION")]
#[track_caller]
pub fn can_player_start_commerce_session(player_src: impl StrArg) -> bool {
    ok(try_can_player_start_commerce_session(player_src))
}

/// Like [`can_player_start_commerce_session`], but returns the error instead of panicking.
#[doc(alias = "CanPlayerStartCommerceSession")]
pub fn try_can_player_start_commerce_session(player_src: impl StrArg) -> Result<bool> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x429461C3, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `CancelEvent` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFA29D35D).
///
/// Native `CANCEL_EVENT` (`0xFA29D35D`). Panics if the native fails, as Lua
/// raises an error; [`try_cancel_event`] returns the error instead.
#[doc(alias = "CancelEvent")]
#[doc(alias = "CANCEL_EVENT")]
#[track_caller]
pub fn cancel_event() {
    ok(try_cancel_event())
}

/// Like [`cancel_event`], but returns the error instead of panicking.
#[doc(alias = "CancelEvent")]
pub fn try_cancel_event() -> Result<()> {
    NativeCall::new()
        .invoke(0xFA29D35D, ResultKind::Void)?;
    Ok(())
}

/// `ClearPedProp` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x2D23D743).
///
/// Native `CLEAR_PED_PROP` (`0x2D23D743`). Panics if the native fails, as Lua
/// raises an error; [`try_clear_ped_prop`] returns the error instead.
#[doc(alias = "ClearPedProp")]
#[doc(alias = "CLEAR_PED_PROP")]
#[track_caller]
pub fn clear_ped_prop(ped: impl EntityArg, prop_id: i32) {
    ok(try_clear_ped_prop(ped, prop_id))
}

/// Like [`clear_ped_prop`], but returns the error instead of panicking.
#[doc(alias = "ClearPedProp")]
pub fn try_clear_ped_prop(ped: impl EntityArg, prop_id: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(prop_id))
        .invoke(0x2D23D743, ResultKind::Void)?;
    Ok(())
}

/// `ClearPedSecondaryTask` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA635F451).
///
/// Native `CLEAR_PED_SECONDARY_TASK` (`0xA635F451`). Panics if the native fails, as Lua
/// raises an error; [`try_clear_ped_secondary_task`] returns the error instead.
#[doc(alias = "ClearPedSecondaryTask")]
#[doc(alias = "CLEAR_PED_SECONDARY_TASK")]
#[track_caller]
pub fn clear_ped_secondary_task(ped: impl EntityArg) {
    ok(try_clear_ped_secondary_task(ped))
}

/// Like [`clear_ped_secondary_task`], but returns the error instead of panicking.
#[doc(alias = "ClearPedSecondaryTask")]
pub fn try_clear_ped_secondary_task(ped: impl EntityArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0xA635F451, ResultKind::Void)?;
    Ok(())
}

/// `ClearPedTasks` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xDE3316AB).
///
/// Native `CLEAR_PED_TASKS` (`0xDE3316AB`). Panics if the native fails, as Lua
/// raises an error; [`try_clear_ped_tasks`] returns the error instead.
#[doc(alias = "ClearPedTasks")]
#[doc(alias = "CLEAR_PED_TASKS")]
#[track_caller]
pub fn clear_ped_tasks(ped: impl EntityArg) {
    ok(try_clear_ped_tasks(ped))
}

/// Like [`clear_ped_tasks`], but returns the error instead of panicking.
#[doc(alias = "ClearPedTasks")]
pub fn try_clear_ped_tasks(ped: impl EntityArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0xDE3316AB, ResultKind::Void)?;
    Ok(())
}

/// `ClearPedTasksImmediately` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xBC045625).
///
/// Native `CLEAR_PED_TASKS_IMMEDIATELY` (`0xBC045625`). Panics if the native fails, as Lua
/// raises an error; [`try_clear_ped_tasks_immediately`] returns the error instead.
#[doc(alias = "ClearPedTasksImmediately")]
#[doc(alias = "CLEAR_PED_TASKS_IMMEDIATELY")]
#[track_caller]
pub fn clear_ped_tasks_immediately(ped: impl EntityArg) {
    ok(try_clear_ped_tasks_immediately(ped))
}

/// Like [`clear_ped_tasks_immediately`], but returns the error instead of panicking.
#[doc(alias = "ClearPedTasksImmediately")]
pub fn try_clear_ped_tasks_immediately(ped: impl EntityArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0xBC045625, ResultKind::Void)?;
    Ok(())
}

/// `ClearPlayerWantedLevel` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x54EA5BCC).
///
/// Native `CLEAR_PLAYER_WANTED_LEVEL` (`0x54EA5BCC`). Panics if the native fails, as Lua
/// raises an error; [`try_clear_player_wanted_level`] returns the error instead.
#[doc(alias = "ClearPlayerWantedLevel")]
#[doc(alias = "CLEAR_PLAYER_WANTED_LEVEL")]
#[track_caller]
pub fn clear_player_wanted_level(player: impl StrArg) {
    ok(try_clear_player_wanted_level(player))
}

/// Like [`clear_player_wanted_level`], but returns the error instead of panicking.
#[doc(alias = "ClearPlayerWantedLevel")]
pub fn try_clear_player_wanted_level(player: impl StrArg) -> Result<()> {
    let player = player.to_str_arg();
    NativeCall::new()
        .str_opt(player.as_deref())
        .invoke(0x54EA5BCC, ResultKind::Void)?;
    Ok(())
}

/// `CreateColshapeCircle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB9C5AC6D).
///
/// Native `CREATE_COLSHAPE_CIRCLE` (`0xB9C5AC6D`). Panics if the native fails, as Lua
/// raises an error; [`try_create_colshape_circle`] returns the error instead.
#[doc(alias = "CreateColshapeCircle")]
#[doc(alias = "CREATE_COLSHAPE_CIRCLE")]
#[track_caller]
pub fn create_colshape_circle(x: f32, y: f32, radius: f32) -> i32 {
    ok(try_create_colshape_circle(x, y, radius))
}

/// Like [`create_colshape_circle`], but returns the error instead of panicking.
#[doc(alias = "CreateColshapeCircle")]
pub fn try_create_colshape_circle(x: f32, y: f32, radius: f32) -> Result<i32> {
    let results = NativeCall::new()
        .float(x)
        .float(y)
        .float(radius)
        .invoke(0xB9C5AC6D, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `CreateColshapeCuboid` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x79AE8777).
///
/// Native `CREATE_COLSHAPE_CUBOID` (`0x79AE8777`). Panics if the native fails, as Lua
/// raises an error; [`try_create_colshape_cuboid`] returns the error instead.
#[doc(alias = "CreateColshapeCuboid")]
#[doc(alias = "CREATE_COLSHAPE_CUBOID")]
#[track_caller]
pub fn create_colshape_cuboid(x: f32, y: f32, z: f32, width: f32, depth: f32, height: f32) -> i32 {
    ok(try_create_colshape_cuboid(x, y, z, width, depth, height))
}

/// Like [`create_colshape_cuboid`], but returns the error instead of panicking.
#[doc(alias = "CreateColshapeCuboid")]
pub fn try_create_colshape_cuboid(x: f32, y: f32, z: f32, width: f32, depth: f32, height: f32) -> Result<i32> {
    let results = NativeCall::new()
        .float(x)
        .float(y)
        .float(z)
        .float(width)
        .float(depth)
        .float(height)
        .invoke(0x79AE8777, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `CreateColshapeCylinder` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x59AD59AC).
///
/// Native `CREATE_COLSHAPE_CYLINDER` (`0x59AD59AC`). Panics if the native fails, as Lua
/// raises an error; [`try_create_colshape_cylinder`] returns the error instead.
#[doc(alias = "CreateColshapeCylinder")]
#[doc(alias = "CREATE_COLSHAPE_CYLINDER")]
#[track_caller]
pub fn create_colshape_cylinder(x: f32, y: f32, z: f32, radius: f32, height: f32) -> i32 {
    ok(try_create_colshape_cylinder(x, y, z, radius, height))
}

/// Like [`create_colshape_cylinder`], but returns the error instead of panicking.
#[doc(alias = "CreateColshapeCylinder")]
pub fn try_create_colshape_cylinder(x: f32, y: f32, z: f32, radius: f32, height: f32) -> Result<i32> {
    let results = NativeCall::new()
        .float(x)
        .float(y)
        .float(z)
        .float(radius)
        .float(height)
        .invoke(0x59AD59AC, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `CreateColshapePolygon` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1B055F04).
///
/// Native `CREATE_COLSHAPE_POLYGON` (`0x1B055F04`). Panics if the native fails, as Lua
/// raises an error; [`try_create_colshape_polygon`] returns the error instead.
#[doc(alias = "CreateColshapePolygon")]
#[doc(alias = "CREATE_COLSHAPE_POLYGON")]
#[track_caller]
pub fn create_colshape_polygon(min_z: f32, max_z: f32, points: &(impl Serialize + ?Sized)) -> i32 {
    ok(try_create_colshape_polygon(min_z, max_z, points))
}

/// Like [`create_colshape_polygon`], but returns the error instead of panicking.
#[doc(alias = "CreateColshapePolygon")]
pub fn try_create_colshape_polygon(min_z: f32, max_z: f32, points: &(impl Serialize + ?Sized)) -> Result<i32> {
    let points = msgpack::pack(points)?;
    let results = NativeCall::new()
        .float(min_z)
        .float(max_z)
        .bytes(&points)
        .int(points.len() as i64)
        .invoke(0x1B055F04, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `CreateColshapeRectangle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x58C3F669).
///
/// Native `CREATE_COLSHAPE_RECTANGLE` (`0x58C3F669`). Panics if the native fails, as Lua
/// raises an error; [`try_create_colshape_rectangle`] returns the error instead.
#[doc(alias = "CreateColshapeRectangle")]
#[doc(alias = "CREATE_COLSHAPE_RECTANGLE")]
#[track_caller]
pub fn create_colshape_rectangle(x: f32, y: f32, z: f32, width: f32, depth: f32, heading: f32) -> i32 {
    ok(try_create_colshape_rectangle(x, y, z, width, depth, heading))
}

/// Like [`create_colshape_rectangle`], but returns the error instead of panicking.
#[doc(alias = "CreateColshapeRectangle")]
pub fn try_create_colshape_rectangle(x: f32, y: f32, z: f32, width: f32, depth: f32, heading: f32) -> Result<i32> {
    let results = NativeCall::new()
        .float(x)
        .float(y)
        .float(z)
        .float(width)
        .float(depth)
        .float(heading)
        .invoke(0x58C3F669, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `CreateColshapeSphere` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB6710ACB).
///
/// Native `CREATE_COLSHAPE_SPHERE` (`0xB6710ACB`). Panics if the native fails, as Lua
/// raises an error; [`try_create_colshape_sphere`] returns the error instead.
#[doc(alias = "CreateColshapeSphere")]
#[doc(alias = "CREATE_COLSHAPE_SPHERE")]
#[track_caller]
pub fn create_colshape_sphere(x: f32, y: f32, z: f32, radius: f32) -> i32 {
    ok(try_create_colshape_sphere(x, y, z, radius))
}

/// Like [`create_colshape_sphere`], but returns the error instead of panicking.
#[doc(alias = "CreateColshapeSphere")]
pub fn try_create_colshape_sphere(x: f32, y: f32, z: f32, radius: f32) -> Result<i32> {
    let results = NativeCall::new()
        .float(x)
        .float(y)
        .float(z)
        .float(radius)
        .invoke(0xB6710ACB, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `CreateObject` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x2F7AA05C).
///
/// Native `CREATE_OBJECT` (`0x2F7AA05C`). Panics if the native fails, as Lua
/// raises an error; [`try_create_object`] returns the error instead.
#[doc(alias = "CreateObject")]
#[doc(alias = "CREATE_OBJECT")]
#[track_caller]
pub fn create_object(model_hash: impl HashArg, x: f32, y: f32, z: f32, is_network: bool, net_mission_entity: bool, door_flag: bool) -> i32 {
    ok(try_create_object(model_hash, x, y, z, is_network, net_mission_entity, door_flag))
}

/// Like [`create_object`], but returns the error instead of panicking.
#[doc(alias = "CreateObject")]
pub fn try_create_object(model_hash: impl HashArg, x: f32, y: f32, z: f32, is_network: bool, net_mission_entity: bool, door_flag: bool) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(model_hash.to_hash() as i32))
        .float(x)
        .float(y)
        .float(z)
        .bool(is_network)
        .bool(net_mission_entity)
        .bool(door_flag)
        .invoke(0x2F7AA05C, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `CreateObjectNoOffset` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x58040420).
///
/// Native `CREATE_OBJECT_NO_OFFSET` (`0x58040420`). Panics if the native fails, as Lua
/// raises an error; [`try_create_object_no_offset`] returns the error instead.
#[doc(alias = "CreateObjectNoOffset")]
#[doc(alias = "CREATE_OBJECT_NO_OFFSET")]
#[track_caller]
pub fn create_object_no_offset(model_hash: impl HashArg, x: f32, y: f32, z: f32, is_network: bool, net_mission_entity: bool, door_flag: bool) -> i32 {
    ok(try_create_object_no_offset(model_hash, x, y, z, is_network, net_mission_entity, door_flag))
}

/// Like [`create_object_no_offset`], but returns the error instead of panicking.
#[doc(alias = "CreateObjectNoOffset")]
pub fn try_create_object_no_offset(model_hash: impl HashArg, x: f32, y: f32, z: f32, is_network: bool, net_mission_entity: bool, door_flag: bool) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(model_hash.to_hash() as i32))
        .float(x)
        .float(y)
        .float(z)
        .bool(is_network)
        .bool(net_mission_entity)
        .bool(door_flag)
        .invoke(0x58040420, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `CreatePed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x389EF71).
///
/// Native `CREATE_PED` (`0x389EF71`). Panics if the native fails, as Lua
/// raises an error; [`try_create_ped`] returns the error instead.
#[doc(alias = "CreatePed")]
#[doc(alias = "CREATE_PED")]
#[track_caller]
pub fn create_ped(ped_type: i32, model_hash: impl HashArg, x: f32, y: f32, z: f32, heading: f32, is_network: bool, b_script_host_ped: bool) -> i32 {
    ok(try_create_ped(ped_type, model_hash, x, y, z, heading, is_network, b_script_host_ped))
}

/// Like [`create_ped`], but returns the error instead of panicking.
#[doc(alias = "CreatePed")]
pub fn try_create_ped(ped_type: i32, model_hash: impl HashArg, x: f32, y: f32, z: f32, heading: f32, is_network: bool, b_script_host_ped: bool) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(ped_type))
        .int(i64::from(model_hash.to_hash() as i32))
        .float(x)
        .float(y)
        .float(z)
        .float(heading)
        .bool(is_network)
        .bool(b_script_host_ped)
        .invoke(0x389EF71, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `CreatePedInsideVehicle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x3000F092).
///
/// Native `CREATE_PED_INSIDE_VEHICLE` (`0x3000F092`). Panics if the native fails, as Lua
/// raises an error; [`try_create_ped_inside_vehicle`] returns the error instead.
#[doc(alias = "CreatePedInsideVehicle")]
#[doc(alias = "CREATE_PED_INSIDE_VEHICLE")]
#[track_caller]
pub fn create_ped_inside_vehicle(vehicle: impl EntityArg, ped_type: i32, model_hash: impl HashArg, seat: i32, is_network: bool, b_script_host_ped: bool) -> i32 {
    ok(try_create_ped_inside_vehicle(vehicle, ped_type, model_hash, seat, is_network, b_script_host_ped))
}

/// Like [`create_ped_inside_vehicle`], but returns the error instead of panicking.
#[doc(alias = "CreatePedInsideVehicle")]
pub fn try_create_ped_inside_vehicle(vehicle: impl EntityArg, ped_type: i32, model_hash: impl HashArg, seat: i32, is_network: bool, b_script_host_ped: bool) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(ped_type))
        .int(i64::from(model_hash.to_hash() as i32))
        .int(i64::from(seat))
        .bool(is_network)
        .bool(b_script_host_ped)
        .invoke(0x3000F092, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `CreateVehicle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xDD75460A).
///
/// Native `CREATE_VEHICLE` (`0xDD75460A`). Panics if the native fails, as Lua
/// raises an error; [`try_create_vehicle`] returns the error instead.
#[doc(alias = "CreateVehicle")]
#[doc(alias = "CREATE_VEHICLE")]
#[track_caller]
pub fn create_vehicle(model_hash: impl HashArg, x: f32, y: f32, z: f32, heading: f32, is_network: bool, net_mission_entity: bool) -> i32 {
    ok(try_create_vehicle(model_hash, x, y, z, heading, is_network, net_mission_entity))
}

/// Like [`create_vehicle`], but returns the error instead of panicking.
#[doc(alias = "CreateVehicle")]
pub fn try_create_vehicle(model_hash: impl HashArg, x: f32, y: f32, z: f32, heading: f32, is_network: bool, net_mission_entity: bool) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(model_hash.to_hash() as i32))
        .float(x)
        .float(y)
        .float(z)
        .float(heading)
        .bool(is_network)
        .bool(net_mission_entity)
        .invoke(0xDD75460A, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `CreateVehicleServerSetter` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x6AE51D4B).
///
/// Native `CREATE_VEHICLE_SERVER_SETTER` (`0x6AE51D4B`). Panics if the native fails, as Lua
/// raises an error; [`try_create_vehicle_server_setter`] returns the error instead.
#[doc(alias = "CreateVehicleServerSetter")]
#[doc(alias = "CREATE_VEHICLE_SERVER_SETTER")]
#[track_caller]
pub fn create_vehicle_server_setter(model_hash: impl HashArg, type_: impl StrArg, x: f32, y: f32, z: f32, heading: f32) -> i32 {
    ok(try_create_vehicle_server_setter(model_hash, type_, x, y, z, heading))
}

/// Like [`create_vehicle_server_setter`], but returns the error instead of panicking.
#[doc(alias = "CreateVehicleServerSetter")]
pub fn try_create_vehicle_server_setter(model_hash: impl HashArg, type_: impl StrArg, x: f32, y: f32, z: f32, heading: f32) -> Result<i32> {
    let type_ = type_.to_str_arg();
    let results = NativeCall::new()
        .int(i64::from(model_hash.to_hash() as i32))
        .str_opt(type_.as_deref())
        .float(x)
        .float(y)
        .float(z)
        .float(heading)
        .invoke(0x6AE51D4B, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `DeleteColshape` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x16B9F12B).
///
/// Native `DELETE_COLSHAPE` (`0x16B9F12B`). Panics if the native fails, as Lua
/// raises an error; [`try_delete_colshape`] returns the error instead.
#[doc(alias = "DeleteColshape")]
#[doc(alias = "DELETE_COLSHAPE")]
#[track_caller]
pub fn delete_colshape(col_shape_id: i32) {
    ok(try_delete_colshape(col_shape_id))
}

/// Like [`delete_colshape`], but returns the error instead of panicking.
#[doc(alias = "DeleteColshape")]
pub fn try_delete_colshape(col_shape_id: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(col_shape_id))
        .invoke(0x16B9F12B, ResultKind::Void)?;
    Ok(())
}

/// `DeleteEntity` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFAA3D236).
///
/// Native `DELETE_ENTITY` (`0xFAA3D236`). Panics if the native fails, as Lua
/// raises an error; [`try_delete_entity`] returns the error instead.
#[doc(alias = "DeleteEntity")]
#[doc(alias = "DELETE_ENTITY")]
#[track_caller]
pub fn delete_entity(entity: impl EntityArg) {
    ok(try_delete_entity(entity))
}

/// Like [`delete_entity`], but returns the error instead of panicking.
#[doc(alias = "DeleteEntity")]
pub fn try_delete_entity(entity: impl EntityArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0xFAA3D236, ResultKind::Void)?;
    Ok(())
}

/// `DeleteFunctionReference` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1E86F206).
///
/// Native `DELETE_FUNCTION_REFERENCE` (`0x1E86F206`). Panics if the native fails, as Lua
/// raises an error; [`try_delete_function_reference`] returns the error instead.
#[doc(alias = "DeleteFunctionReference")]
#[doc(alias = "DELETE_FUNCTION_REFERENCE")]
#[track_caller]
pub fn delete_function_reference(reference_identity: impl StrArg) {
    ok(try_delete_function_reference(reference_identity))
}

/// Like [`delete_function_reference`], but returns the error instead of panicking.
#[doc(alias = "DeleteFunctionReference")]
pub fn try_delete_function_reference(reference_identity: impl StrArg) -> Result<()> {
    let reference_identity = reference_identity.to_str_arg();
    NativeCall::new()
        .str_opt(reference_identity.as_deref())
        .invoke(0x1E86F206, ResultKind::Void)?;
    Ok(())
}

/// `DeleteResourceKvp` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x7389B5DF).
///
/// Native `DELETE_RESOURCE_KVP` (`0x7389B5DF`). Panics if the native fails, as Lua
/// raises an error; [`try_delete_resource_kvp`] returns the error instead.
#[doc(alias = "DeleteResourceKvp")]
#[doc(alias = "DELETE_RESOURCE_KVP")]
#[track_caller]
pub fn delete_resource_kvp(key: impl StrArg) {
    ok(try_delete_resource_kvp(key))
}

/// Like [`delete_resource_kvp`], but returns the error instead of panicking.
#[doc(alias = "DeleteResourceKvp")]
pub fn try_delete_resource_kvp(key: impl StrArg) -> Result<()> {
    let key = key.to_str_arg();
    NativeCall::new()
        .str_opt(key.as_deref())
        .invoke(0x7389B5DF, ResultKind::Void)?;
    Ok(())
}

/// `DeleteResourceKvpNoSync` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x4152C90).
///
/// Native `DELETE_RESOURCE_KVP_NO_SYNC` (`0x4152C90`). Panics if the native fails, as Lua
/// raises an error; [`try_delete_resource_kvp_no_sync`] returns the error instead.
#[doc(alias = "DeleteResourceKvpNoSync")]
#[doc(alias = "DELETE_RESOURCE_KVP_NO_SYNC")]
#[track_caller]
pub fn delete_resource_kvp_no_sync(key: impl StrArg) {
    ok(try_delete_resource_kvp_no_sync(key))
}

/// Like [`delete_resource_kvp_no_sync`], but returns the error instead of panicking.
#[doc(alias = "DeleteResourceKvpNoSync")]
pub fn try_delete_resource_kvp_no_sync(key: impl StrArg) -> Result<()> {
    let key = key.to_str_arg();
    NativeCall::new()
        .str_opt(key.as_deref())
        .invoke(0x4152C90, ResultKind::Void)?;
    Ok(())
}

/// `DeleteTrain` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x523BA3DA).
///
/// Native `DELETE_TRAIN` (`0x523BA3DA`). Panics if the native fails, as Lua
/// raises an error; [`try_delete_train`] returns the error instead.
#[doc(alias = "DeleteTrain")]
#[doc(alias = "DELETE_TRAIN")]
#[track_caller]
pub fn delete_train(entity: impl EntityArg) {
    ok(try_delete_train(entity))
}

/// Like [`delete_train`], but returns the error instead of panicking.
#[doc(alias = "DeleteTrain")]
pub fn try_delete_train(entity: impl EntityArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x523BA3DA, ResultKind::Void)?;
    Ok(())
}

/// `DoesBoatSinkWhenWrecked` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x43F15989).
///
/// Native `DOES_BOAT_SINK_WHEN_WRECKED` (`0x43F15989`). Panics if the native fails, as Lua
/// raises an error; [`try_does_boat_sink_when_wrecked`] returns the error instead.
#[doc(alias = "DoesBoatSinkWhenWrecked")]
#[doc(alias = "DOES_BOAT_SINK_WHEN_WRECKED")]
#[track_caller]
pub fn does_boat_sink_when_wrecked(vehicle: impl EntityArg) -> bool {
    ok(try_does_boat_sink_when_wrecked(vehicle))
}

/// Like [`does_boat_sink_when_wrecked`], but returns the error instead of panicking.
#[doc(alias = "DoesBoatSinkWhenWrecked")]
pub fn try_does_boat_sink_when_wrecked(vehicle: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x43F15989, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `DoesColshapeExist` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9A2EC46D).
///
/// Native `DOES_COLSHAPE_EXIST` (`0x9A2EC46D`). Panics if the native fails, as Lua
/// raises an error; [`try_does_colshape_exist`] returns the error instead.
#[doc(alias = "DoesColshapeExist")]
#[doc(alias = "DOES_COLSHAPE_EXIST")]
#[track_caller]
pub fn does_colshape_exist(col_shape_id: i32) -> bool {
    ok(try_does_colshape_exist(col_shape_id))
}

/// Like [`does_colshape_exist`], but returns the error instead of panicking.
#[doc(alias = "DoesColshapeExist")]
pub fn try_does_colshape_exist(col_shape_id: i32) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .invoke(0x9A2EC46D, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `DoesEntityExist` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x3AC90869).
///
/// Native `DOES_ENTITY_EXIST` (`0x3AC90869`). Panics if the native fails, as Lua
/// raises an error; [`try_does_entity_exist`] returns the error instead.
#[doc(alias = "DoesEntityExist")]
#[doc(alias = "DOES_ENTITY_EXIST")]
#[track_caller]
pub fn does_entity_exist(entity: impl EntityArg) -> bool {
    ok(try_does_entity_exist(entity))
}

/// Like [`does_entity_exist`], but returns the error instead of panicking.
#[doc(alias = "DoesEntityExist")]
pub fn try_does_entity_exist(entity: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x3AC90869, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `DoesPlayerExist` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x12038599).
///
/// Native `DOES_PLAYER_EXIST` (`0x12038599`). Panics if the native fails, as Lua
/// raises an error; [`try_does_player_exist`] returns the error instead.
#[doc(alias = "DoesPlayerExist")]
#[doc(alias = "DOES_PLAYER_EXIST")]
#[track_caller]
pub fn does_player_exist(player_src: impl StrArg) -> bool {
    ok(try_does_player_exist(player_src))
}

/// Like [`does_player_exist`], but returns the error instead of panicking.
#[doc(alias = "DoesPlayerExist")]
pub fn try_does_player_exist(player_src: impl StrArg) -> Result<bool> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x12038599, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `DoesPlayerOwnSku` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x167ABA27).
///
/// Native `DOES_PLAYER_OWN_SKU` (`0x167ABA27`). Panics if the native fails, as Lua
/// raises an error; [`try_does_player_own_sku`] returns the error instead.
#[doc(alias = "DoesPlayerOwnSku")]
#[doc(alias = "DOES_PLAYER_OWN_SKU")]
#[track_caller]
pub fn does_player_own_sku(player_src: impl StrArg, sku_id: i32) -> bool {
    ok(try_does_player_own_sku(player_src, sku_id))
}

/// Like [`does_player_own_sku`], but returns the error instead of panicking.
#[doc(alias = "DoesPlayerOwnSku")]
pub fn try_does_player_own_sku(player_src: impl StrArg, sku_id: i32) -> Result<bool> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .int(i64::from(sku_id))
        .invoke(0x167ABA27, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `DoesPlayerOwnSkuExt` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xDEF0480B).
///
/// Native `DOES_PLAYER_OWN_SKU_EXT` (`0xDEF0480B`). Panics if the native fails, as Lua
/// raises an error; [`try_does_player_own_sku_ext`] returns the error instead.
#[doc(alias = "DoesPlayerOwnSkuExt")]
#[doc(alias = "DOES_PLAYER_OWN_SKU_EXT")]
#[track_caller]
pub fn does_player_own_sku_ext(player_src: impl StrArg, sku_id: i32) -> bool {
    ok(try_does_player_own_sku_ext(player_src, sku_id))
}

/// Like [`does_player_own_sku_ext`], but returns the error instead of panicking.
#[doc(alias = "DoesPlayerOwnSkuExt")]
pub fn try_does_player_own_sku_ext(player_src: impl StrArg, sku_id: i32) -> Result<bool> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .int(i64::from(sku_id))
        .invoke(0xDEF0480B, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `DoesTrainStopAtStations` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x77CC80DC).
///
/// Native `DOES_TRAIN_STOP_AT_STATIONS` (`0x77CC80DC`). Panics if the native fails, as Lua
/// raises an error; [`try_does_train_stop_at_stations`] returns the error instead.
#[doc(alias = "DoesTrainStopAtStations")]
#[doc(alias = "DOES_TRAIN_STOP_AT_STATIONS")]
#[track_caller]
pub fn does_train_stop_at_stations(train: impl EntityArg) -> bool {
    ok(try_does_train_stop_at_stations(train))
}

/// Like [`does_train_stop_at_stations`], but returns the error instead of panicking.
#[doc(alias = "DoesTrainStopAtStations")]
pub fn try_does_train_stop_at_stations(train: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(train.to_handle()))
        .invoke(0x77CC80DC, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `DropPlayer` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xBA0613E1).
///
/// Native `DROP_PLAYER` (`0xBA0613E1`). Panics if the native fails, as Lua
/// raises an error; [`try_drop_player`] returns the error instead.
#[doc(alias = "DropPlayer")]
#[doc(alias = "DROP_PLAYER")]
#[track_caller]
pub fn drop_player(player_src: impl StrArg, reason: impl StrArg) {
    ok(try_drop_player(player_src, reason))
}

/// Like [`drop_player`], but returns the error instead of panicking.
#[doc(alias = "DropPlayer")]
pub fn try_drop_player(player_src: impl StrArg, reason: impl StrArg) -> Result<()> {
    let player_src = player_src.to_str_arg();
    let reason = reason.to_str_arg();
    NativeCall::new()
        .str_opt(player_src.as_deref())
        .str_opt(reason.as_deref())
        .invoke(0xBA0613E1, ResultKind::Void)?;
    Ok(())
}

/// `DuplicateFunctionReference` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xF4E2079D).
///
/// Native `DUPLICATE_FUNCTION_REFERENCE` (`0xF4E2079D`). Panics if the native fails, as Lua
/// raises an error; [`try_duplicate_function_reference`] returns the error instead.
#[doc(alias = "DuplicateFunctionReference")]
#[doc(alias = "DUPLICATE_FUNCTION_REFERENCE")]
#[track_caller]
pub fn duplicate_function_reference(reference_identity: impl StrArg) -> Option<String> {
    ok(try_duplicate_function_reference(reference_identity))
}

/// Like [`duplicate_function_reference`], but returns the error instead of panicking.
#[doc(alias = "DuplicateFunctionReference")]
pub fn try_duplicate_function_reference(reference_identity: impl StrArg) -> Result<Option<String>> {
    let reference_identity = reference_identity.to_str_arg();
    let results = NativeCall::new()
        .str_opt(reference_identity.as_deref())
        .invoke(0xF4E2079D, ResultKind::String)?;
    Ok(results.string())
}

/// `EnableEnhancedHostSupport` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xF97B1C93).
///
/// Native `ENABLE_ENHANCED_HOST_SUPPORT` (`0xF97B1C93`). Panics if the native fails, as Lua
/// raises an error; [`try_enable_enhanced_host_support`] returns the error instead.
#[doc(alias = "EnableEnhancedHostSupport")]
#[doc(alias = "ENABLE_ENHANCED_HOST_SUPPORT")]
#[track_caller]
pub fn enable_enhanced_host_support(enabled: bool) {
    ok(try_enable_enhanced_host_support(enabled))
}

/// Like [`enable_enhanced_host_support`], but returns the error instead of panicking.
#[doc(alias = "EnableEnhancedHostSupport")]
pub fn try_enable_enhanced_host_support(enabled: bool) -> Result<()> {
    NativeCall::new()
        .bool(enabled)
        .invoke(0xF97B1C93, ResultKind::Void)?;
    Ok(())
}

/// `EndFindKvp` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB3210203).
///
/// Native `END_FIND_KVP` (`0xB3210203`). Panics if the native fails, as Lua
/// raises an error; [`try_end_find_kvp`] returns the error instead.
#[doc(alias = "EndFindKvp")]
#[doc(alias = "END_FIND_KVP")]
#[track_caller]
pub fn end_find_kvp(handle: i32) {
    ok(try_end_find_kvp(handle))
}

/// Like [`end_find_kvp`], but returns the error instead of panicking.
#[doc(alias = "EndFindKvp")]
pub fn try_end_find_kvp(handle: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(handle))
        .invoke(0xB3210203, ResultKind::Void)?;
    Ok(())
}

/// `EnsureEntityStateBag` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x3BB78F05).
///
/// Native `ENSURE_ENTITY_STATE_BAG` (`0x3BB78F05`). Panics if the native fails, as Lua
/// raises an error; [`try_ensure_entity_state_bag`] returns the error instead.
#[doc(alias = "EnsureEntityStateBag")]
#[doc(alias = "ENSURE_ENTITY_STATE_BAG")]
#[track_caller]
pub fn ensure_entity_state_bag(entity: impl EntityArg) {
    ok(try_ensure_entity_state_bag(entity))
}

/// Like [`ensure_entity_state_bag`], but returns the error instead of panicking.
#[doc(alias = "EnsureEntityStateBag")]
pub fn try_ensure_entity_state_bag(entity: impl EntityArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x3BB78F05, ResultKind::Void)?;
    Ok(())
}

/// `ExecuteCommand` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x561C060B).
///
/// Native `EXECUTE_COMMAND` (`0x561C060B`). Panics if the native fails, as Lua
/// raises an error; [`try_execute_command`] returns the error instead.
#[doc(alias = "ExecuteCommand")]
#[doc(alias = "EXECUTE_COMMAND")]
#[track_caller]
pub fn execute_command(command_string: impl StrArg) {
    ok(try_execute_command(command_string))
}

/// Like [`execute_command`], but returns the error instead of panicking.
#[doc(alias = "ExecuteCommand")]
pub fn try_execute_command(command_string: impl StrArg) -> Result<()> {
    let command_string = command_string.to_str_arg();
    NativeCall::new()
        .str_opt(command_string.as_deref())
        .invoke(0x561C060B, ResultKind::Void)?;
    Ok(())
}

/// `FindKvp` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xBD7BEBC5).
///
/// Native `FIND_KVP` (`0xBD7BEBC5`). Panics if the native fails, as Lua
/// raises an error; [`try_find_kvp`] returns the error instead.
#[doc(alias = "FindKvp")]
#[doc(alias = "FIND_KVP")]
#[track_caller]
pub fn find_kvp(handle: i32) -> Option<String> {
    ok(try_find_kvp(handle))
}

/// Like [`find_kvp`], but returns the error instead of panicking.
#[doc(alias = "FindKvp")]
pub fn try_find_kvp(handle: i32) -> Result<Option<String>> {
    let results = NativeCall::new()
        .int(i64::from(handle))
        .invoke(0xBD7BEBC5, ResultKind::String)?;
    Ok(results.string())
}

/// `FlagServerAsPrivate` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x13B6855D).
///
/// Native `FLAG_SERVER_AS_PRIVATE` (`0x13B6855D`). Panics if the native fails, as Lua
/// raises an error; [`try_flag_server_as_private`] returns the error instead.
#[doc(alias = "FlagServerAsPrivate")]
#[doc(alias = "FLAG_SERVER_AS_PRIVATE")]
#[track_caller]
pub fn flag_server_as_private(private_: bool) {
    ok(try_flag_server_as_private(private_))
}

/// Like [`flag_server_as_private`], but returns the error instead of panicking.
#[doc(alias = "FlagServerAsPrivate")]
pub fn try_flag_server_as_private(private_: bool) -> Result<()> {
    NativeCall::new()
        .bool(private_)
        .invoke(0x13B6855D, ResultKind::Void)?;
    Ok(())
}

/// `FlushResourceKvp` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xE27C97A0).
///
/// Native `FLUSH_RESOURCE_KVP` (`0xE27C97A0`). Panics if the native fails, as Lua
/// raises an error; [`try_flush_resource_kvp`] returns the error instead.
#[doc(alias = "FlushResourceKvp")]
#[doc(alias = "FLUSH_RESOURCE_KVP")]
#[track_caller]
pub fn flush_resource_kvp() {
    ok(try_flush_resource_kvp())
}

/// Like [`flush_resource_kvp`], but returns the error instead of panicking.
#[doc(alias = "FlushResourceKvp")]
pub fn try_flush_resource_kvp() -> Result<()> {
    NativeCall::new()
        .invoke(0xE27C97A0, ResultKind::Void)?;
    Ok(())
}

/// `FormatStackTrace` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD70C3BCA).
///
/// Native `FORMAT_STACK_TRACE` (`0xD70C3BCA`). Panics if the native fails, as Lua
/// raises an error; [`try_format_stack_trace`] returns the error instead.
#[doc(alias = "FormatStackTrace")]
#[doc(alias = "FORMAT_STACK_TRACE")]
#[track_caller]
pub fn format_stack_trace(trace_data: &(impl Serialize + ?Sized)) -> Option<String> {
    ok(try_format_stack_trace(trace_data))
}

/// Like [`format_stack_trace`], but returns the error instead of panicking.
#[doc(alias = "FormatStackTrace")]
pub fn try_format_stack_trace(trace_data: &(impl Serialize + ?Sized)) -> Result<Option<String>> {
    let trace_data = msgpack::pack(trace_data)?;
    let results = NativeCall::new()
        .bytes(&trace_data)
        .int(trace_data.len() as i64)
        .invoke(0xD70C3BCA, ResultKind::String)?;
    Ok(results.string())
}

/// `FreezeEntityPosition` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x65C16D57).
///
/// Native `FREEZE_ENTITY_POSITION` (`0x65C16D57`). Panics if the native fails, as Lua
/// raises an error; [`try_freeze_entity_position`] returns the error instead.
#[doc(alias = "FreezeEntityPosition")]
#[doc(alias = "FREEZE_ENTITY_POSITION")]
#[track_caller]
pub fn freeze_entity_position(entity: impl EntityArg, toggle: bool) {
    ok(try_freeze_entity_position(entity, toggle))
}

/// Like [`freeze_entity_position`], but returns the error instead of panicking.
#[doc(alias = "FreezeEntityPosition")]
pub fn try_freeze_entity_position(entity: impl EntityArg, toggle: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .bool(toggle)
        .invoke(0x65C16D57, ResultKind::Void)?;
    Ok(())
}

/// `GetAirDragMultiplierForPlayersVehicle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x62FC38D0).
///
/// Native `GET_AIR_DRAG_MULTIPLIER_FOR_PLAYERS_VEHICLE` (`0x62FC38D0`). Panics if the native fails, as Lua
/// raises an error; [`try_get_air_drag_multiplier_for_players_vehicle`] returns the error instead.
#[doc(alias = "GetAirDragMultiplierForPlayersVehicle")]
#[doc(alias = "GET_AIR_DRAG_MULTIPLIER_FOR_PLAYERS_VEHICLE")]
#[track_caller]
pub fn get_air_drag_multiplier_for_players_vehicle(player_src: impl StrArg) -> f32 {
    ok(try_get_air_drag_multiplier_for_players_vehicle(player_src))
}

/// Like [`get_air_drag_multiplier_for_players_vehicle`], but returns the error instead of panicking.
#[doc(alias = "GetAirDragMultiplierForPlayersVehicle")]
pub fn try_get_air_drag_multiplier_for_players_vehicle(player_src: impl StrArg) -> Result<f32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x62FC38D0, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetAllObjects` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x6886C3FE).
///
/// Native `GET_ALL_OBJECTS` (`0x6886C3FE`). Panics if the native fails, as Lua
/// raises an error; [`try_get_all_objects`] returns the error instead.
#[doc(alias = "GetAllObjects")]
#[doc(alias = "GET_ALL_OBJECTS")]
#[track_caller]
pub fn get_all_objects<T: DeserializeOwned>() -> T {
    ok(try_get_all_objects())
}

/// Like [`get_all_objects`], but returns the error instead of panicking.
#[doc(alias = "GetAllObjects")]
pub fn try_get_all_objects<T: DeserializeOwned>() -> Result<T> {
    let results = NativeCall::new()
        .invoke(0x6886C3FE, ResultKind::Object)?;
    results.object()
}

/// `GetAllPeds` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB8584FEF).
///
/// Native `GET_ALL_PEDS` (`0xB8584FEF`). Panics if the native fails, as Lua
/// raises an error; [`try_get_all_peds`] returns the error instead.
#[doc(alias = "GetAllPeds")]
#[doc(alias = "GET_ALL_PEDS")]
#[track_caller]
pub fn get_all_peds<T: DeserializeOwned>() -> T {
    ok(try_get_all_peds())
}

/// Like [`get_all_peds`], but returns the error instead of panicking.
#[doc(alias = "GetAllPeds")]
pub fn try_get_all_peds<T: DeserializeOwned>() -> Result<T> {
    let results = NativeCall::new()
        .invoke(0xB8584FEF, ResultKind::Object)?;
    results.object()
}

/// `GetAllVehicles` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x332169F5).
///
/// Native `GET_ALL_VEHICLES` (`0x332169F5`). Panics if the native fails, as Lua
/// raises an error; [`try_get_all_vehicles`] returns the error instead.
#[doc(alias = "GetAllVehicles")]
#[doc(alias = "GET_ALL_VEHICLES")]
#[track_caller]
pub fn get_all_vehicles<T: DeserializeOwned>() -> T {
    ok(try_get_all_vehicles())
}

/// Like [`get_all_vehicles`], but returns the error instead of panicking.
#[doc(alias = "GetAllVehicles")]
pub fn try_get_all_vehicles<T: DeserializeOwned>() -> Result<T> {
    let results = NativeCall::new()
        .invoke(0x332169F5, ResultKind::Object)?;
    results.object()
}

/// `GetBlipSprite` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x72FF2E73).
///
/// Native `GET_BLIP_SPRITE` (`0x72FF2E73`). Panics if the native fails, as Lua
/// raises an error; [`try_get_blip_sprite`] returns the error instead.
#[doc(alias = "GetBlipSprite")]
#[doc(alias = "GET_BLIP_SPRITE")]
#[track_caller]
pub fn get_blip_sprite(self_: i32) -> i32 {
    ok(try_get_blip_sprite(self_))
}

/// Like [`get_blip_sprite`], but returns the error instead of panicking.
#[doc(alias = "GetBlipSprite")]
pub fn try_get_blip_sprite(self_: i32) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(self_))
        .invoke(0x72FF2E73, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetColshapeCircleData` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1DC0D547).
///
/// Native `GET_COLSHAPE_CIRCLE_DATA` (`0x1DC0D547`). Panics if the native fails, as Lua
/// raises an error; [`try_get_colshape_circle_data`] returns the error instead.
#[doc(alias = "GetColshapeCircleData")]
#[doc(alias = "GET_COLSHAPE_CIRCLE_DATA")]
#[track_caller]
pub fn get_colshape_circle_data(col_shape_id: i32) -> (bool, f32, f32, f32) {
    ok(try_get_colshape_circle_data(col_shape_id))
}

/// Like [`get_colshape_circle_data`], but returns the error instead of panicking.
#[doc(alias = "GetColshapeCircleData")]
pub fn try_get_colshape_circle_data(col_shape_id: i32) -> Result<(bool, f32, f32, f32)> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .invoke(0x1DC0D547, ResultKind::Int)?;
    Ok((results.bool(0), results.float(1), results.float(2), results.float(3)))
}

/// `GetColshapeCuboidData` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9D0BC07C).
///
/// Native `GET_COLSHAPE_CUBOID_DATA` (`0x9D0BC07C`). Panics if the native fails, as Lua
/// raises an error; [`try_get_colshape_cuboid_data`] returns the error instead.
#[doc(alias = "GetColshapeCuboidData")]
#[doc(alias = "GET_COLSHAPE_CUBOID_DATA")]
#[track_caller]
pub fn get_colshape_cuboid_data(col_shape_id: i32) -> (bool, f32, f32, f32, f32, f32, f32) {
    ok(try_get_colshape_cuboid_data(col_shape_id))
}

/// Like [`get_colshape_cuboid_data`], but returns the error instead of panicking.
#[doc(alias = "GetColshapeCuboidData")]
pub fn try_get_colshape_cuboid_data(col_shape_id: i32) -> Result<(bool, f32, f32, f32, f32, f32, f32)> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .invoke(0x9D0BC07C, ResultKind::Int)?;
    Ok((results.bool(0), results.float(1), results.float(2), results.float(3), results.float(4), results.float(5), results.float(6)))
}

/// `GetColshapeCylinderData` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x83B79CDA).
///
/// Native `GET_COLSHAPE_CYLINDER_DATA` (`0x83B79CDA`). Panics if the native fails, as Lua
/// raises an error; [`try_get_colshape_cylinder_data`] returns the error instead.
#[doc(alias = "GetColshapeCylinderData")]
#[doc(alias = "GET_COLSHAPE_CYLINDER_DATA")]
#[track_caller]
pub fn get_colshape_cylinder_data(col_shape_id: i32) -> (bool, f32, f32, f32, f32, f32) {
    ok(try_get_colshape_cylinder_data(col_shape_id))
}

/// Like [`get_colshape_cylinder_data`], but returns the error instead of panicking.
#[doc(alias = "GetColshapeCylinderData")]
pub fn try_get_colshape_cylinder_data(col_shape_id: i32) -> Result<(bool, f32, f32, f32, f32, f32)> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .invoke(0x83B79CDA, ResultKind::Int)?;
    Ok((results.bool(0), results.float(1), results.float(2), results.float(3), results.float(4), results.float(5)))
}

/// `GetColshapePolygonData` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xCD8BFE8D).
///
/// Native `GET_COLSHAPE_POLYGON_DATA` (`0xCD8BFE8D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_colshape_polygon_data`] returns the error instead.
#[doc(alias = "GetColshapePolygonData")]
#[doc(alias = "GET_COLSHAPE_POLYGON_DATA")]
#[track_caller]
pub fn get_colshape_polygon_data(col_shape_id: i32) -> (bool, f32, f32) {
    ok(try_get_colshape_polygon_data(col_shape_id))
}

/// Like [`get_colshape_polygon_data`], but returns the error instead of panicking.
#[doc(alias = "GetColshapePolygonData")]
pub fn try_get_colshape_polygon_data(col_shape_id: i32) -> Result<(bool, f32, f32)> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .out_float(0.0)
        .out_float(0.0)
        .invoke(0xCD8BFE8D, ResultKind::Int)?;
    Ok((results.bool(0), results.float(1), results.float(2)))
}

/// `GetColshapeRectangleData` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xED8B05DF).
///
/// Native `GET_COLSHAPE_RECTANGLE_DATA` (`0xED8B05DF`). Panics if the native fails, as Lua
/// raises an error; [`try_get_colshape_rectangle_data`] returns the error instead.
#[doc(alias = "GetColshapeRectangleData")]
#[doc(alias = "GET_COLSHAPE_RECTANGLE_DATA")]
#[track_caller]
pub fn get_colshape_rectangle_data(col_shape_id: i32) -> (bool, f32, f32, f32, f32, f32, f32) {
    ok(try_get_colshape_rectangle_data(col_shape_id))
}

/// Like [`get_colshape_rectangle_data`], but returns the error instead of panicking.
#[doc(alias = "GetColshapeRectangleData")]
pub fn try_get_colshape_rectangle_data(col_shape_id: i32) -> Result<(bool, f32, f32, f32, f32, f32, f32)> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .invoke(0xED8B05DF, ResultKind::Int)?;
    Ok((results.bool(0), results.float(1), results.float(2), results.float(3), results.float(4), results.float(5), results.float(6)))
}

/// `GetColshapeSphereData` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFF94C6DB).
///
/// Native `GET_COLSHAPE_SPHERE_DATA` (`0xFF94C6DB`). Panics if the native fails, as Lua
/// raises an error; [`try_get_colshape_sphere_data`] returns the error instead.
#[doc(alias = "GetColshapeSphereData")]
#[doc(alias = "GET_COLSHAPE_SPHERE_DATA")]
#[track_caller]
pub fn get_colshape_sphere_data(col_shape_id: i32) -> (bool, f32, f32, f32, f32) {
    ok(try_get_colshape_sphere_data(col_shape_id))
}

/// Like [`get_colshape_sphere_data`], but returns the error instead of panicking.
#[doc(alias = "GetColshapeSphereData")]
pub fn try_get_colshape_sphere_data(col_shape_id: i32) -> Result<(bool, f32, f32, f32, f32)> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .out_float(0.0)
        .invoke(0xFF94C6DB, ResultKind::Int)?;
    Ok((results.bool(0), results.float(1), results.float(2), results.float(3), results.float(4)))
}

/// `GetConsoleBuffer` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xE57429FA).
///
/// Native `GET_CONSOLE_BUFFER` (`0xE57429FA`). Panics if the native fails, as Lua
/// raises an error; [`try_get_console_buffer`] returns the error instead.
#[doc(alias = "GetConsoleBuffer")]
#[doc(alias = "GET_CONSOLE_BUFFER")]
#[track_caller]
pub fn get_console_buffer() -> Option<String> {
    ok(try_get_console_buffer())
}

/// Like [`get_console_buffer`], but returns the error instead of panicking.
#[doc(alias = "GetConsoleBuffer")]
pub fn try_get_console_buffer() -> Result<Option<String>> {
    let results = NativeCall::new()
        .invoke(0xE57429FA, ResultKind::String)?;
    Ok(results.string())
}

/// `GetConvar` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x6CCD2564).
///
/// Native `GET_CONVAR` (`0x6CCD2564`). Panics if the native fails, as Lua
/// raises an error; [`try_get_convar`] returns the error instead.
#[doc(alias = "GetConvar")]
#[doc(alias = "GET_CONVAR")]
#[track_caller]
pub fn get_convar(var_name: impl StrArg, default_: impl StrArg) -> Option<String> {
    ok(try_get_convar(var_name, default_))
}

/// Like [`get_convar`], but returns the error instead of panicking.
#[doc(alias = "GetConvar")]
pub fn try_get_convar(var_name: impl StrArg, default_: impl StrArg) -> Result<Option<String>> {
    let var_name = var_name.to_str_arg();
    let default_ = default_.to_str_arg();
    let results = NativeCall::new()
        .str_opt(var_name.as_deref())
        .str_opt(default_.as_deref())
        .invoke(0x6CCD2564, ResultKind::String)?;
    Ok(results.string())
}

/// `GetConvarBool` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x7E8EBFE5).
///
/// Native `GET_CONVAR_BOOL` (`0x7E8EBFE5`). Panics if the native fails, as Lua
/// raises an error; [`try_get_convar_bool`] returns the error instead.
#[doc(alias = "GetConvarBool")]
#[doc(alias = "GET_CONVAR_BOOL")]
#[track_caller]
pub fn get_convar_bool(var_name: impl StrArg, default_value: bool) -> bool {
    ok(try_get_convar_bool(var_name, default_value))
}

/// Like [`get_convar_bool`], but returns the error instead of panicking.
#[doc(alias = "GetConvarBool")]
pub fn try_get_convar_bool(var_name: impl StrArg, default_value: bool) -> Result<bool> {
    let var_name = var_name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(var_name.as_deref())
        .bool(default_value)
        .invoke(0x7E8EBFE5, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `GetConvarFloat` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9E666D).
///
/// Native `GET_CONVAR_FLOAT` (`0x9E666D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_convar_float`] returns the error instead.
#[doc(alias = "GetConvarFloat")]
#[doc(alias = "GET_CONVAR_FLOAT")]
#[track_caller]
pub fn get_convar_float(var_name: impl StrArg, default_value: f32) -> f32 {
    ok(try_get_convar_float(var_name, default_value))
}

/// Like [`get_convar_float`], but returns the error instead of panicking.
#[doc(alias = "GetConvarFloat")]
pub fn try_get_convar_float(var_name: impl StrArg, default_value: f32) -> Result<f32> {
    let var_name = var_name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(var_name.as_deref())
        .float(default_value)
        .invoke(0x9E666D, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetConvarInt` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x935C0AB2).
///
/// Native `GET_CONVAR_INT` (`0x935C0AB2`). Panics if the native fails, as Lua
/// raises an error; [`try_get_convar_int`] returns the error instead.
#[doc(alias = "GetConvarInt")]
#[doc(alias = "GET_CONVAR_INT")]
#[track_caller]
pub fn get_convar_int(var_name: impl StrArg, default_: i32) -> i32 {
    ok(try_get_convar_int(var_name, default_))
}

/// Like [`get_convar_int`], but returns the error instead of panicking.
#[doc(alias = "GetConvarInt")]
pub fn try_get_convar_int(var_name: impl StrArg, default_: i32) -> Result<i32> {
    let var_name = var_name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(var_name.as_deref())
        .int(i64::from(default_))
        .invoke(0x935C0AB2, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetCurrentPedWeapon` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB0237302).
///
/// Native `GET_CURRENT_PED_WEAPON` (`0xB0237302`). Panics if the native fails, as Lua
/// raises an error; [`try_get_current_ped_weapon`] returns the error instead.
#[doc(alias = "GetCurrentPedWeapon")]
#[doc(alias = "GET_CURRENT_PED_WEAPON")]
#[track_caller]
pub fn get_current_ped_weapon(ped: impl EntityArg) -> u32 {
    ok(try_get_current_ped_weapon(ped))
}

/// Like [`get_current_ped_weapon`], but returns the error instead of panicking.
#[doc(alias = "GetCurrentPedWeapon")]
pub fn try_get_current_ped_weapon(ped: impl EntityArg) -> Result<u32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0xB0237302, ResultKind::Int)?;
    Ok(results.int(0) as u32)
}

/// `GetCurrentResourceName` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xE5E9EBBB).
///
/// Native `GET_CURRENT_RESOURCE_NAME` (`0xE5E9EBBB`). Panics if the native fails, as Lua
/// raises an error; [`try_get_current_resource_name`] returns the error instead.
#[doc(alias = "GetCurrentResourceName")]
#[doc(alias = "GET_CURRENT_RESOURCE_NAME")]
#[track_caller]
pub fn get_current_resource_name() -> Option<String> {
    ok(try_get_current_resource_name())
}

/// Like [`get_current_resource_name`], but returns the error instead of panicking.
#[doc(alias = "GetCurrentResourceName")]
pub fn try_get_current_resource_name() -> Result<Option<String>> {
    let results = NativeCall::new()
        .invoke(0xE5E9EBBB, ResultKind::String)?;
    Ok(results.string())
}

/// `GetEntitiesInRadius` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xDFFBA12F).
///
/// Native `GET_ENTITIES_IN_RADIUS` (`0xDFFBA12F`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entities_in_radius`] returns the error instead.
#[doc(alias = "GetEntitiesInRadius")]
#[doc(alias = "GET_ENTITIES_IN_RADIUS")]
#[track_caller]
pub fn get_entities_in_radius<T: DeserializeOwned>(x: f32, y: f32, z: f32, radius: f32, entity_type: i32, sort_by_distance: bool, models: &(impl Serialize + ?Sized)) -> T {
    ok(try_get_entities_in_radius(x, y, z, radius, entity_type, sort_by_distance, models))
}

/// Like [`get_entities_in_radius`], but returns the error instead of panicking.
#[doc(alias = "GetEntitiesInRadius")]
pub fn try_get_entities_in_radius<T: DeserializeOwned>(x: f32, y: f32, z: f32, radius: f32, entity_type: i32, sort_by_distance: bool, models: &(impl Serialize + ?Sized)) -> Result<T> {
    let models = msgpack::pack(models)?;
    let results = NativeCall::new()
        .float(x)
        .float(y)
        .float(z)
        .float(radius)
        .int(i64::from(entity_type))
        .bool(sort_by_distance)
        .bytes(&models)
        .int(models.len() as i64)
        .invoke(0xDFFBA12F, ResultKind::Object)?;
    results.object()
}

/// `GetEntityAttachedTo` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFE1589F9).
///
/// Native `GET_ENTITY_ATTACHED_TO` (`0xFE1589F9`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_attached_to`] returns the error instead.
#[doc(alias = "GetEntityAttachedTo")]
#[doc(alias = "GET_ENTITY_ATTACHED_TO")]
#[track_caller]
pub fn get_entity_attached_to(entity: impl EntityArg) -> i32 {
    ok(try_get_entity_attached_to(entity))
}

/// Like [`get_entity_attached_to`], but returns the error instead of panicking.
#[doc(alias = "GetEntityAttachedTo")]
pub fn try_get_entity_attached_to(entity: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0xFE1589F9, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetEntityCollisionDisabled` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xE8C0C629).
///
/// Native `GET_ENTITY_COLLISION_DISABLED` (`0xE8C0C629`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_collision_disabled`] returns the error instead.
#[doc(alias = "GetEntityCollisionDisabled")]
#[doc(alias = "GET_ENTITY_COLLISION_DISABLED")]
#[track_caller]
pub fn get_entity_collision_disabled(entity: impl EntityArg) -> bool {
    ok(try_get_entity_collision_disabled(entity))
}

/// Like [`get_entity_collision_disabled`], but returns the error instead of panicking.
#[doc(alias = "GetEntityCollisionDisabled")]
pub fn try_get_entity_collision_disabled(entity: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0xE8C0C629, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `GetEntityCoords` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1647F1CB).
///
/// Native `GET_ENTITY_COORDS` (`0x1647F1CB`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_coords`] returns the error instead.
#[doc(alias = "GetEntityCoords")]
#[doc(alias = "GET_ENTITY_COORDS")]
#[track_caller]
pub fn get_entity_coords(entity: impl EntityArg) -> Vector3 {
    ok(try_get_entity_coords(entity))
}

/// Like [`get_entity_coords`], but returns the error instead of panicking.
#[doc(alias = "GetEntityCoords")]
pub fn try_get_entity_coords(entity: impl EntityArg) -> Result<Vector3> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x1647F1CB, ResultKind::Vector3)?;
    Ok(results.vector3(0))
}

/// `GetEntityFromStateBagName` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x4BDF1867).
///
/// Native `GET_ENTITY_FROM_STATE_BAG_NAME` (`0x4BDF1867`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_from_state_bag_name`] returns the error instead.
#[doc(alias = "GetEntityFromStateBagName")]
#[doc(alias = "GET_ENTITY_FROM_STATE_BAG_NAME")]
#[track_caller]
pub fn get_entity_from_state_bag_name(bag_name: impl StrArg) -> i32 {
    ok(try_get_entity_from_state_bag_name(bag_name))
}

/// Like [`get_entity_from_state_bag_name`], but returns the error instead of panicking.
#[doc(alias = "GetEntityFromStateBagName")]
pub fn try_get_entity_from_state_bag_name(bag_name: impl StrArg) -> Result<i32> {
    let bag_name = bag_name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(bag_name.as_deref())
        .invoke(0x4BDF1867, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetEntityHeading` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x972CC383).
///
/// Native `GET_ENTITY_HEADING` (`0x972CC383`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_heading`] returns the error instead.
#[doc(alias = "GetEntityHeading")]
#[doc(alias = "GET_ENTITY_HEADING")]
#[track_caller]
pub fn get_entity_heading(entity: impl EntityArg) -> f32 {
    ok(try_get_entity_heading(entity))
}

/// Like [`get_entity_heading`], but returns the error instead of panicking.
#[doc(alias = "GetEntityHeading")]
pub fn try_get_entity_heading(entity: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x972CC383, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetEntityHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8E3222B7).
///
/// Native `GET_ENTITY_HEALTH` (`0x8E3222B7`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_health`] returns the error instead.
#[doc(alias = "GetEntityHealth")]
#[doc(alias = "GET_ENTITY_HEALTH")]
#[track_caller]
pub fn get_entity_health(entity: impl EntityArg) -> i32 {
    ok(try_get_entity_health(entity))
}

/// Like [`get_entity_health`], but returns the error instead of panicking.
#[doc(alias = "GetEntityHealth")]
pub fn try_get_entity_health(entity: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x8E3222B7, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetEntityMaxHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC7AE6AA1).
///
/// Native `GET_ENTITY_MAX_HEALTH` (`0xC7AE6AA1`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_max_health`] returns the error instead.
#[doc(alias = "GetEntityMaxHealth")]
#[doc(alias = "GET_ENTITY_MAX_HEALTH")]
#[track_caller]
pub fn get_entity_max_health(entity: impl EntityArg) -> i32 {
    ok(try_get_entity_max_health(entity))
}

/// Like [`get_entity_max_health`], but returns the error instead of panicking.
#[doc(alias = "GetEntityMaxHealth")]
pub fn try_get_entity_max_health(entity: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0xC7AE6AA1, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetEntityModel` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xDAFCB3EC).
///
/// Native `GET_ENTITY_MODEL` (`0xDAFCB3EC`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_model`] returns the error instead.
#[doc(alias = "GetEntityModel")]
#[doc(alias = "GET_ENTITY_MODEL")]
#[track_caller]
pub fn get_entity_model(entity: impl EntityArg) -> u32 {
    ok(try_get_entity_model(entity))
}

/// Like [`get_entity_model`], but returns the error instead of panicking.
#[doc(alias = "GetEntityModel")]
pub fn try_get_entity_model(entity: impl EntityArg) -> Result<u32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0xDAFCB3EC, ResultKind::Int)?;
    Ok(results.int(0) as u32)
}

/// `GetEntityOrphanMode` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD16EA02F).
///
/// Native `GET_ENTITY_ORPHAN_MODE` (`0xD16EA02F`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_orphan_mode`] returns the error instead.
#[doc(alias = "GetEntityOrphanMode")]
#[doc(alias = "GET_ENTITY_ORPHAN_MODE")]
#[track_caller]
pub fn get_entity_orphan_mode(entity: impl EntityArg) -> i32 {
    ok(try_get_entity_orphan_mode(entity))
}

/// Like [`get_entity_orphan_mode`], but returns the error instead of panicking.
#[doc(alias = "GetEntityOrphanMode")]
pub fn try_get_entity_orphan_mode(entity: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0xD16EA02F, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetEntityPopulationType` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFC30DDFF).
///
/// Native `GET_ENTITY_POPULATION_TYPE` (`0xFC30DDFF`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_population_type`] returns the error instead.
#[doc(alias = "GetEntityPopulationType")]
#[doc(alias = "GET_ENTITY_POPULATION_TYPE")]
#[track_caller]
pub fn get_entity_population_type(entity: impl EntityArg) -> i32 {
    ok(try_get_entity_population_type(entity))
}

/// Like [`get_entity_population_type`], but returns the error instead of panicking.
#[doc(alias = "GetEntityPopulationType")]
pub fn try_get_entity_population_type(entity: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0xFC30DDFF, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetEntityRemoteSyncedScenesAllowed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x91B38FB6).
///
/// Native `GET_ENTITY_REMOTE_SYNCED_SCENES_ALLOWED` (`0x91B38FB6`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_remote_synced_scenes_allowed`] returns the error instead.
#[doc(alias = "GetEntityRemoteSyncedScenesAllowed")]
#[doc(alias = "GET_ENTITY_REMOTE_SYNCED_SCENES_ALLOWED")]
#[track_caller]
pub fn get_entity_remote_synced_scenes_allowed(entity: impl EntityArg) -> bool {
    ok(try_get_entity_remote_synced_scenes_allowed(entity))
}

/// Like [`get_entity_remote_synced_scenes_allowed`], but returns the error instead of panicking.
#[doc(alias = "GetEntityRemoteSyncedScenesAllowed")]
pub fn try_get_entity_remote_synced_scenes_allowed(entity: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x91B38FB6, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `GetEntityRotation` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8FF45B04).
///
/// Native `GET_ENTITY_ROTATION` (`0x8FF45B04`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_rotation`] returns the error instead.
#[doc(alias = "GetEntityRotation")]
#[doc(alias = "GET_ENTITY_ROTATION")]
#[track_caller]
pub fn get_entity_rotation(entity: impl EntityArg) -> Vector3 {
    ok(try_get_entity_rotation(entity))
}

/// Like [`get_entity_rotation`], but returns the error instead of panicking.
#[doc(alias = "GetEntityRotation")]
pub fn try_get_entity_rotation(entity: impl EntityArg) -> Result<Vector3> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x8FF45B04, ResultKind::Vector3)?;
    Ok(results.vector3(0))
}

/// `GetEntityRotationVelocity` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9BF8A73F).
///
/// Native `GET_ENTITY_ROTATION_VELOCITY` (`0x9BF8A73F`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_rotation_velocity`] returns the error instead.
#[doc(alias = "GetEntityRotationVelocity")]
#[doc(alias = "GET_ENTITY_ROTATION_VELOCITY")]
#[track_caller]
pub fn get_entity_rotation_velocity(entity: impl EntityArg) -> Vector3 {
    ok(try_get_entity_rotation_velocity(entity))
}

/// Like [`get_entity_rotation_velocity`], but returns the error instead of panicking.
#[doc(alias = "GetEntityRotationVelocity")]
pub fn try_get_entity_rotation_velocity(entity: impl EntityArg) -> Result<Vector3> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x9BF8A73F, ResultKind::Vector3)?;
    Ok(results.vector3(0))
}

/// `GetEntityRoutingBucket` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xED4B0486).
///
/// Native `GET_ENTITY_ROUTING_BUCKET` (`0xED4B0486`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_routing_bucket`] returns the error instead.
#[doc(alias = "GetEntityRoutingBucket")]
#[doc(alias = "GET_ENTITY_ROUTING_BUCKET")]
#[track_caller]
pub fn get_entity_routing_bucket(entity: impl EntityArg) -> i32 {
    ok(try_get_entity_routing_bucket(entity))
}

/// Like [`get_entity_routing_bucket`], but returns the error instead of panicking.
#[doc(alias = "GetEntityRoutingBucket")]
pub fn try_get_entity_routing_bucket(entity: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0xED4B0486, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetEntityScript` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB7F70784).
///
/// Native `GET_ENTITY_SCRIPT` (`0xB7F70784`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_script`] returns the error instead.
#[doc(alias = "GetEntityScript")]
#[doc(alias = "GET_ENTITY_SCRIPT")]
#[track_caller]
pub fn get_entity_script(entity: impl EntityArg) -> Option<String> {
    ok(try_get_entity_script(entity))
}

/// Like [`get_entity_script`], but returns the error instead of panicking.
#[doc(alias = "GetEntityScript")]
pub fn try_get_entity_script(entity: impl EntityArg) -> Result<Option<String>> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0xB7F70784, ResultKind::String)?;
    Ok(results.string())
}

/// `GetEntitySpeed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9E1E4798).
///
/// Native `GET_ENTITY_SPEED` (`0x9E1E4798`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_speed`] returns the error instead.
#[doc(alias = "GetEntitySpeed")]
#[doc(alias = "GET_ENTITY_SPEED")]
#[track_caller]
pub fn get_entity_speed(entity: impl EntityArg) -> f32 {
    ok(try_get_entity_speed(entity))
}

/// Like [`get_entity_speed`], but returns the error instead of panicking.
#[doc(alias = "GetEntitySpeed")]
pub fn try_get_entity_speed(entity: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x9E1E4798, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetEntityType` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB1BD08D).
///
/// Native `GET_ENTITY_TYPE` (`0xB1BD08D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_type`] returns the error instead.
#[doc(alias = "GetEntityType")]
#[doc(alias = "GET_ENTITY_TYPE")]
#[track_caller]
pub fn get_entity_type(entity: impl EntityArg) -> i32 {
    ok(try_get_entity_type(entity))
}

/// Like [`get_entity_type`], but returns the error instead of panicking.
#[doc(alias = "GetEntityType")]
pub fn try_get_entity_type(entity: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0xB1BD08D, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetEntityVelocity` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC14C9B6B).
///
/// Native `GET_ENTITY_VELOCITY` (`0xC14C9B6B`). Panics if the native fails, as Lua
/// raises an error; [`try_get_entity_velocity`] returns the error instead.
#[doc(alias = "GetEntityVelocity")]
#[doc(alias = "GET_ENTITY_VELOCITY")]
#[track_caller]
pub fn get_entity_velocity(entity: impl EntityArg) -> Vector3 {
    ok(try_get_entity_velocity(entity))
}

/// Like [`get_entity_velocity`], but returns the error instead of panicking.
#[doc(alias = "GetEntityVelocity")]
pub fn try_get_entity_velocity(entity: impl EntityArg) -> Result<Vector3> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0xC14C9B6B, ResultKind::Vector3)?;
    Ok(results.vector3(0))
}

/// `GetGameBuildNumber` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x804B9F7B).
///
/// Native `GET_GAME_BUILD_NUMBER` (`0x804B9F7B`). Panics if the native fails, as Lua
/// raises an error; [`try_get_game_build_number`] returns the error instead.
#[doc(alias = "GetGameBuildNumber")]
#[doc(alias = "GET_GAME_BUILD_NUMBER")]
#[track_caller]
pub fn get_game_build_number() -> i32 {
    ok(try_get_game_build_number())
}

/// Like [`get_game_build_number`], but returns the error instead of panicking.
#[doc(alias = "GetGameBuildNumber")]
pub fn try_get_game_build_number() -> Result<i32> {
    let results = NativeCall::new()
        .invoke(0x804B9F7B, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetGameName` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xE8EAA18B).
///
/// Native `GET_GAME_NAME` (`0xE8EAA18B`). Panics if the native fails, as Lua
/// raises an error; [`try_get_game_name`] returns the error instead.
#[doc(alias = "GetGameName")]
#[doc(alias = "GET_GAME_NAME")]
#[track_caller]
pub fn get_game_name() -> Option<String> {
    ok(try_get_game_name())
}

/// Like [`get_game_name`], but returns the error instead of panicking.
#[doc(alias = "GetGameName")]
pub fn try_get_game_name() -> Result<Option<String>> {
    let results = NativeCall::new()
        .invoke(0xE8EAA18B, ResultKind::String)?;
    Ok(results.string())
}

/// `GetGamePool` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x2B9D4F50).
///
/// Native `GET_GAME_POOL` (`0x2B9D4F50`). Panics if the native fails, as Lua
/// raises an error; [`try_get_game_pool`] returns the error instead.
#[doc(alias = "GetGamePool")]
#[doc(alias = "GET_GAME_POOL")]
#[track_caller]
pub fn get_game_pool<T: DeserializeOwned>(pool_name: impl StrArg) -> T {
    ok(try_get_game_pool(pool_name))
}

/// Like [`get_game_pool`], but returns the error instead of panicking.
#[doc(alias = "GetGamePool")]
pub fn try_get_game_pool<T: DeserializeOwned>(pool_name: impl StrArg) -> Result<T> {
    let pool_name = pool_name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(pool_name.as_deref())
        .invoke(0x2B9D4F50, ResultKind::Object)?;
    results.object()
}

/// `GetGameTimer` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA4EA0691).
///
/// Native `GET_GAME_TIMER` (`0xA4EA0691`). Panics if the native fails, as Lua
/// raises an error; [`try_get_game_timer`] returns the error instead.
#[doc(alias = "GetGameTimer")]
#[doc(alias = "GET_GAME_TIMER")]
#[track_caller]
pub fn get_game_timer() -> i64 {
    ok(try_get_game_timer())
}

/// Like [`get_game_timer`], but returns the error instead of panicking.
#[doc(alias = "GetGameTimer")]
pub fn try_get_game_timer() -> Result<i64> {
    let results = NativeCall::new()
        .invoke(0xA4EA0691, ResultKind::Long)?;
    Ok(results.long(0))
}

/// `GetHashKey` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x98EFF6F1).
///
/// Native `GET_HASH_KEY` (`0x98EFF6F1`). Panics if the native fails, as Lua
/// raises an error; [`try_get_hash_key`] returns the error instead.
#[doc(alias = "GetHashKey")]
#[doc(alias = "GET_HASH_KEY")]
#[track_caller]
pub fn get_hash_key(model: impl StrArg) -> u32 {
    ok(try_get_hash_key(model))
}

/// Like [`get_hash_key`], but returns the error instead of panicking.
#[doc(alias = "GetHashKey")]
pub fn try_get_hash_key(model: impl StrArg) -> Result<u32> {
    let model = model.to_str_arg();
    let results = NativeCall::new()
        .str_opt(model.as_deref())
        .invoke(0x98EFF6F1, ResultKind::Int)?;
    Ok(results.int(0) as u32)
}

/// `GetHeliBodyHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA886495D).
///
/// Native `GET_HELI_BODY_HEALTH` (`0xA886495D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_body_health`] returns the error instead.
#[doc(alias = "GetHeliBodyHealth")]
#[doc(alias = "GET_HELI_BODY_HEALTH")]
#[track_caller]
pub fn get_heli_body_health(heli: impl EntityArg) -> i32 {
    ok(try_get_heli_body_health(heli))
}

/// Like [`get_heli_body_health`], but returns the error instead of panicking.
#[doc(alias = "GetHeliBodyHealth")]
pub fn try_get_heli_body_health(heli: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0xA886495D, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetHeliDisableExplodeFromBodyDamage` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x82AFC0A3).
///
/// Native `GET_HELI_DISABLE_EXPLODE_FROM_BODY_DAMAGE` (`0x82AFC0A3`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_disable_explode_from_body_damage`] returns the error instead.
#[doc(alias = "GetHeliDisableExplodeFromBodyDamage")]
#[doc(alias = "GET_HELI_DISABLE_EXPLODE_FROM_BODY_DAMAGE")]
#[track_caller]
pub fn get_heli_disable_explode_from_body_damage(heli: impl EntityArg) -> bool {
    ok(try_get_heli_disable_explode_from_body_damage(heli))
}

/// Like [`get_heli_disable_explode_from_body_damage`], but returns the error instead of panicking.
#[doc(alias = "GetHeliDisableExplodeFromBodyDamage")]
pub fn try_get_heli_disable_explode_from_body_damage(heli: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0x82AFC0A3, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `GetHeliEngineHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA0FA0354).
///
/// Native `GET_HELI_ENGINE_HEALTH` (`0xA0FA0354`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_engine_health`] returns the error instead.
#[doc(alias = "GetHeliEngineHealth")]
#[doc(alias = "GET_HELI_ENGINE_HEALTH")]
#[track_caller]
pub fn get_heli_engine_health(heli: impl EntityArg) -> i32 {
    ok(try_get_heli_engine_health(heli))
}

/// Like [`get_heli_engine_health`], but returns the error instead of panicking.
#[doc(alias = "GetHeliEngineHealth")]
pub fn try_get_heli_engine_health(heli: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0xA0FA0354, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetHeliGasTankHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD4EC7858).
///
/// Native `GET_HELI_GAS_TANK_HEALTH` (`0xD4EC7858`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_gas_tank_health`] returns the error instead.
#[doc(alias = "GetHeliGasTankHealth")]
#[doc(alias = "GET_HELI_GAS_TANK_HEALTH")]
#[track_caller]
pub fn get_heli_gas_tank_health(heli: impl EntityArg) -> i32 {
    ok(try_get_heli_gas_tank_health(heli))
}

/// Like [`get_heli_gas_tank_health`], but returns the error instead of panicking.
#[doc(alias = "GetHeliGasTankHealth")]
pub fn try_get_heli_gas_tank_health(heli: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0xD4EC7858, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetHeliMainRotorDamageScale` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC37D668).
///
/// Native `GET_HELI_MAIN_ROTOR_DAMAGE_SCALE` (`0xC37D668`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_main_rotor_damage_scale`] returns the error instead.
#[doc(alias = "GetHeliMainRotorDamageScale")]
#[doc(alias = "GET_HELI_MAIN_ROTOR_DAMAGE_SCALE")]
#[track_caller]
pub fn get_heli_main_rotor_damage_scale(heli: impl EntityArg) -> f32 {
    ok(try_get_heli_main_rotor_damage_scale(heli))
}

/// Like [`get_heli_main_rotor_damage_scale`], but returns the error instead of panicking.
#[doc(alias = "GetHeliMainRotorDamageScale")]
pub fn try_get_heli_main_rotor_damage_scale(heli: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0xC37D668, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetHeliMainRotorHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xF01E2AAB).
///
/// Native `GET_HELI_MAIN_ROTOR_HEALTH` (`0xF01E2AAB`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_main_rotor_health`] returns the error instead.
#[doc(alias = "GetHeliMainRotorHealth")]
#[doc(alias = "GET_HELI_MAIN_ROTOR_HEALTH")]
#[track_caller]
pub fn get_heli_main_rotor_health(vehicle: impl EntityArg) -> f32 {
    ok(try_get_heli_main_rotor_health(vehicle))
}

/// Like [`get_heli_main_rotor_health`], but returns the error instead of panicking.
#[doc(alias = "GetHeliMainRotorHealth")]
pub fn try_get_heli_main_rotor_health(vehicle: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xF01E2AAB, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetHeliPitchControl` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1944AC95).
///
/// Native `GET_HELI_PITCH_CONTROL` (`0x1944AC95`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_pitch_control`] returns the error instead.
#[doc(alias = "GetHeliPitchControl")]
#[doc(alias = "GET_HELI_PITCH_CONTROL")]
#[track_caller]
pub fn get_heli_pitch_control(heli: impl EntityArg) -> f32 {
    ok(try_get_heli_pitch_control(heli))
}

/// Like [`get_heli_pitch_control`], but returns the error instead of panicking.
#[doc(alias = "GetHeliPitchControl")]
pub fn try_get_heli_pitch_control(heli: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0x1944AC95, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetHeliRearRotorDamageScale` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC40161E2).
///
/// Native `GET_HELI_REAR_ROTOR_DAMAGE_SCALE` (`0xC40161E2`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_rear_rotor_damage_scale`] returns the error instead.
#[doc(alias = "GetHeliRearRotorDamageScale")]
#[doc(alias = "GET_HELI_REAR_ROTOR_DAMAGE_SCALE")]
#[track_caller]
pub fn get_heli_rear_rotor_damage_scale(heli: impl EntityArg) -> f32 {
    ok(try_get_heli_rear_rotor_damage_scale(heli))
}

/// Like [`get_heli_rear_rotor_damage_scale`], but returns the error instead of panicking.
#[doc(alias = "GetHeliRearRotorDamageScale")]
pub fn try_get_heli_rear_rotor_damage_scale(heli: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0xC40161E2, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetHeliRearRotorHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x33EE6E2B).
///
/// Native `GET_HELI_REAR_ROTOR_HEALTH` (`0x33EE6E2B`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_rear_rotor_health`] returns the error instead.
#[doc(alias = "GetHeliRearRotorHealth")]
#[doc(alias = "GET_HELI_REAR_ROTOR_HEALTH")]
#[track_caller]
pub fn get_heli_rear_rotor_health(vehicle: impl EntityArg) -> f32 {
    ok(try_get_heli_rear_rotor_health(vehicle))
}

/// Like [`get_heli_rear_rotor_health`], but returns the error instead of panicking.
#[doc(alias = "GetHeliRearRotorHealth")]
pub fn try_get_heli_rear_rotor_health(vehicle: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x33EE6E2B, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetHeliRollControl` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x12948DE9).
///
/// Native `GET_HELI_ROLL_CONTROL` (`0x12948DE9`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_roll_control`] returns the error instead.
#[doc(alias = "GetHeliRollControl")]
#[doc(alias = "GET_HELI_ROLL_CONTROL")]
#[track_caller]
pub fn get_heli_roll_control(heli: impl EntityArg) -> f32 {
    ok(try_get_heli_roll_control(heli))
}

/// Like [`get_heli_roll_control`], but returns the error instead of panicking.
#[doc(alias = "GetHeliRollControl")]
pub fn try_get_heli_roll_control(heli: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0x12948DE9, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetHeliTailRotorDamageScale` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x22239130).
///
/// Native `GET_HELI_TAIL_ROTOR_DAMAGE_SCALE` (`0x22239130`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_tail_rotor_damage_scale`] returns the error instead.
#[doc(alias = "GetHeliTailRotorDamageScale")]
#[doc(alias = "GET_HELI_TAIL_ROTOR_DAMAGE_SCALE")]
#[track_caller]
pub fn get_heli_tail_rotor_damage_scale(heli: impl EntityArg) -> f32 {
    ok(try_get_heli_tail_rotor_damage_scale(heli))
}

/// Like [`get_heli_tail_rotor_damage_scale`], but returns the error instead of panicking.
#[doc(alias = "GetHeliTailRotorDamageScale")]
pub fn try_get_heli_tail_rotor_damage_scale(heli: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0x22239130, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetHeliTailRotorHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA41BC13D).
///
/// Native `GET_HELI_TAIL_ROTOR_HEALTH` (`0xA41BC13D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_tail_rotor_health`] returns the error instead.
#[doc(alias = "GetHeliTailRotorHealth")]
#[doc(alias = "GET_HELI_TAIL_ROTOR_HEALTH")]
#[track_caller]
pub fn get_heli_tail_rotor_health(vehicle: impl EntityArg) -> f32 {
    ok(try_get_heli_tail_rotor_health(vehicle))
}

/// Like [`get_heli_tail_rotor_health`], but returns the error instead of panicking.
#[doc(alias = "GetHeliTailRotorHealth")]
pub fn try_get_heli_tail_rotor_health(vehicle: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xA41BC13D, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetHeliThrottleControl` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8E86238D).
///
/// Native `GET_HELI_THROTTLE_CONTROL` (`0x8E86238D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_throttle_control`] returns the error instead.
#[doc(alias = "GetHeliThrottleControl")]
#[doc(alias = "GET_HELI_THROTTLE_CONTROL")]
#[track_caller]
pub fn get_heli_throttle_control(heli: impl EntityArg) -> f32 {
    ok(try_get_heli_throttle_control(heli))
}

/// Like [`get_heli_throttle_control`], but returns the error instead of panicking.
#[doc(alias = "GetHeliThrottleControl")]
pub fn try_get_heli_throttle_control(heli: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0x8E86238D, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetHeliYawControl` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8FDC0768).
///
/// Native `GET_HELI_YAW_CONTROL` (`0x8FDC0768`). Panics if the native fails, as Lua
/// raises an error; [`try_get_heli_yaw_control`] returns the error instead.
#[doc(alias = "GetHeliYawControl")]
#[doc(alias = "GET_HELI_YAW_CONTROL")]
#[track_caller]
pub fn get_heli_yaw_control(heli: impl EntityArg) -> f32 {
    ok(try_get_heli_yaw_control(heli))
}

/// Like [`get_heli_yaw_control`], but returns the error instead of panicking.
#[doc(alias = "GetHeliYawControl")]
pub fn try_get_heli_yaw_control(heli: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0x8FDC0768, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetHostId` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x5F70F5A3).
///
/// Native `GET_HOST_ID` (`0x5F70F5A3`). Panics if the native fails, as Lua
/// raises an error; [`try_get_host_id`] returns the error instead.
#[doc(alias = "GetHostId")]
#[doc(alias = "GET_HOST_ID")]
#[track_caller]
pub fn get_host_id() -> Option<String> {
    ok(try_get_host_id())
}

/// Like [`get_host_id`], but returns the error instead of panicking.
#[doc(alias = "GetHostId")]
pub fn try_get_host_id() -> Result<Option<String>> {
    let results = NativeCall::new()
        .invoke(0x5F70F5A3, ResultKind::String)?;
    Ok(results.string())
}

/// `GetInstanceId` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9F1C4383).
///
/// Native `GET_INSTANCE_ID` (`0x9F1C4383`). Panics if the native fails, as Lua
/// raises an error; [`try_get_instance_id`] returns the error instead.
#[doc(alias = "GetInstanceId")]
#[doc(alias = "GET_INSTANCE_ID")]
#[track_caller]
pub fn get_instance_id() -> i32 {
    ok(try_get_instance_id())
}

/// Like [`get_instance_id`], but returns the error instead of panicking.
#[doc(alias = "GetInstanceId")]
pub fn try_get_instance_id() -> Result<i32> {
    let results = NativeCall::new()
        .invoke(0x9F1C4383, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetInvokingResource` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x4D52FE5B).
///
/// Native `GET_INVOKING_RESOURCE` (`0x4D52FE5B`). Panics if the native fails, as Lua
/// raises an error; [`try_get_invoking_resource`] returns the error instead.
#[doc(alias = "GetInvokingResource")]
#[doc(alias = "GET_INVOKING_RESOURCE")]
#[track_caller]
pub fn get_invoking_resource() -> Option<String> {
    ok(try_get_invoking_resource())
}

/// Like [`get_invoking_resource`], but returns the error instead of panicking.
#[doc(alias = "GetInvokingResource")]
pub fn try_get_invoking_resource() -> Result<Option<String>> {
    let results = NativeCall::new()
        .invoke(0x4D52FE5B, ResultKind::String)?;
    Ok(results.string())
}

/// `GetIsHeliEngineRunning` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x3EFE38D1).
///
/// Native `GET_IS_HELI_ENGINE_RUNNING` (`0x3EFE38D1`). Panics if the native fails, as Lua
/// raises an error; [`try_get_is_heli_engine_running`] returns the error instead.
#[doc(alias = "GetIsHeliEngineRunning")]
#[doc(alias = "GET_IS_HELI_ENGINE_RUNNING")]
#[track_caller]
pub fn get_is_heli_engine_running(heli: impl EntityArg) -> bool {
    ok(try_get_is_heli_engine_running(heli))
}

/// Like [`get_is_heli_engine_running`], but returns the error instead of panicking.
#[doc(alias = "GetIsHeliEngineRunning")]
pub fn try_get_is_heli_engine_running(heli: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0x3EFE38D1, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `GetIsVehicleEngineRunning` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x7DC6D022).
///
/// Native `GET_IS_VEHICLE_ENGINE_RUNNING` (`0x7DC6D022`). Panics if the native fails, as Lua
/// raises an error; [`try_get_is_vehicle_engine_running`] returns the error instead.
#[doc(alias = "GetIsVehicleEngineRunning")]
#[doc(alias = "GET_IS_VEHICLE_ENGINE_RUNNING")]
#[track_caller]
pub fn get_is_vehicle_engine_running(vehicle: impl EntityArg) -> bool {
    ok(try_get_is_vehicle_engine_running(vehicle))
}

/// Like [`get_is_vehicle_engine_running`], but returns the error instead of panicking.
#[doc(alias = "GetIsVehicleEngineRunning")]
pub fn try_get_is_vehicle_engine_running(vehicle: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x7DC6D022, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `GetIsVehiclePrimaryColourCustom` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD7EC8760).
///
/// Native `GET_IS_VEHICLE_PRIMARY_COLOUR_CUSTOM` (`0xD7EC8760`). Panics if the native fails, as Lua
/// raises an error; [`try_get_is_vehicle_primary_colour_custom`] returns the error instead.
#[doc(alias = "GetIsVehiclePrimaryColourCustom")]
#[doc(alias = "GET_IS_VEHICLE_PRIMARY_COLOUR_CUSTOM")]
#[track_caller]
pub fn get_is_vehicle_primary_colour_custom(vehicle: impl EntityArg) -> bool {
    ok(try_get_is_vehicle_primary_colour_custom(vehicle))
}

/// Like [`get_is_vehicle_primary_colour_custom`], but returns the error instead of panicking.
#[doc(alias = "GetIsVehiclePrimaryColourCustom")]
pub fn try_get_is_vehicle_primary_colour_custom(vehicle: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xD7EC8760, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `GetIsVehicleSecondaryColourCustom` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x288AD228).
///
/// Native `GET_IS_VEHICLE_SECONDARY_COLOUR_CUSTOM` (`0x288AD228`). Panics if the native fails, as Lua
/// raises an error; [`try_get_is_vehicle_secondary_colour_custom`] returns the error instead.
#[doc(alias = "GetIsVehicleSecondaryColourCustom")]
#[doc(alias = "GET_IS_VEHICLE_SECONDARY_COLOUR_CUSTOM")]
#[track_caller]
pub fn get_is_vehicle_secondary_colour_custom(vehicle: impl EntityArg) -> bool {
    ok(try_get_is_vehicle_secondary_colour_custom(vehicle))
}

/// Like [`get_is_vehicle_secondary_colour_custom`], but returns the error instead of panicking.
#[doc(alias = "GetIsVehicleSecondaryColourCustom")]
pub fn try_get_is_vehicle_secondary_colour_custom(vehicle: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x288AD228, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `GetLandingGearState` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA6F02670).
///
/// Native `GET_LANDING_GEAR_STATE` (`0xA6F02670`). Panics if the native fails, as Lua
/// raises an error; [`try_get_landing_gear_state`] returns the error instead.
#[doc(alias = "GetLandingGearState")]
#[doc(alias = "GET_LANDING_GEAR_STATE")]
#[track_caller]
pub fn get_landing_gear_state(vehicle: impl EntityArg) -> i32 {
    ok(try_get_landing_gear_state(vehicle))
}

/// Like [`get_landing_gear_state`], but returns the error instead of panicking.
#[doc(alias = "GetLandingGearState")]
pub fn try_get_landing_gear_state(vehicle: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xA6F02670, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetLastPedInVehicleSeat` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xF7C6792D).
///
/// Native `GET_LAST_PED_IN_VEHICLE_SEAT` (`0xF7C6792D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_last_ped_in_vehicle_seat`] returns the error instead.
#[doc(alias = "GetLastPedInVehicleSeat")]
#[doc(alias = "GET_LAST_PED_IN_VEHICLE_SEAT")]
#[track_caller]
pub fn get_last_ped_in_vehicle_seat(vehicle: impl EntityArg, seat_index: i32) -> i32 {
    ok(try_get_last_ped_in_vehicle_seat(vehicle, seat_index))
}

/// Like [`get_last_ped_in_vehicle_seat`], but returns the error instead of panicking.
#[doc(alias = "GetLastPedInVehicleSeat")]
pub fn try_get_last_ped_in_vehicle_seat(vehicle: impl EntityArg, seat_index: i32) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(seat_index))
        .invoke(0xF7C6792D, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetMount` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xDD31EC4E).
///
/// Native `GET_MOUNT` (`0xDD31EC4E`). Panics if the native fails, as Lua
/// raises an error; [`try_get_mount`] returns the error instead.
#[doc(alias = "GetMount")]
#[doc(alias = "GET_MOUNT")]
#[track_caller]
pub fn get_mount(ped: impl EntityArg) -> i32 {
    ok(try_get_mount(ped))
}

/// Like [`get_mount`], but returns the error instead of panicking.
#[doc(alias = "GetMount")]
pub fn try_get_mount(ped: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0xDD31EC4E, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetNetTypeFromEntity` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x23B2A641).
///
/// Native `GET_NET_TYPE_FROM_ENTITY` (`0x23B2A641`). Panics if the native fails, as Lua
/// raises an error; [`try_get_net_type_from_entity`] returns the error instead.
#[doc(alias = "GetNetTypeFromEntity")]
#[doc(alias = "GET_NET_TYPE_FROM_ENTITY")]
#[track_caller]
pub fn get_net_type_from_entity(entity: impl EntityArg) -> i32 {
    ok(try_get_net_type_from_entity(entity))
}

/// Like [`get_net_type_from_entity`], but returns the error instead of panicking.
#[doc(alias = "GetNetTypeFromEntity")]
pub fn try_get_net_type_from_entity(entity: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x23B2A641, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetNumPlayerIdentifiers` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFF7F66AB).
///
/// Native `GET_NUM_PLAYER_IDENTIFIERS` (`0xFF7F66AB`). Panics if the native fails, as Lua
/// raises an error; [`try_get_num_player_identifiers`] returns the error instead.
#[doc(alias = "GetNumPlayerIdentifiers")]
#[doc(alias = "GET_NUM_PLAYER_IDENTIFIERS")]
#[track_caller]
pub fn get_num_player_identifiers(player_src: impl StrArg) -> i32 {
    ok(try_get_num_player_identifiers(player_src))
}

/// Like [`get_num_player_identifiers`], but returns the error instead of panicking.
#[doc(alias = "GetNumPlayerIdentifiers")]
pub fn try_get_num_player_identifiers(player_src: impl StrArg) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0xFF7F66AB, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetNumPlayerIndices` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x63D13184).
///
/// Native `GET_NUM_PLAYER_INDICES` (`0x63D13184`). Panics if the native fails, as Lua
/// raises an error; [`try_get_num_player_indices`] returns the error instead.
#[doc(alias = "GetNumPlayerIndices")]
#[doc(alias = "GET_NUM_PLAYER_INDICES")]
#[track_caller]
pub fn get_num_player_indices() -> i32 {
    ok(try_get_num_player_indices())
}

/// Like [`get_num_player_indices`], but returns the error instead of panicking.
#[doc(alias = "GetNumPlayerIndices")]
pub fn try_get_num_player_indices() -> Result<i32> {
    let results = NativeCall::new()
        .invoke(0x63D13184, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetNumPlayerTokens` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x619E4A3D).
///
/// Native `GET_NUM_PLAYER_TOKENS` (`0x619E4A3D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_num_player_tokens`] returns the error instead.
#[doc(alias = "GetNumPlayerTokens")]
#[doc(alias = "GET_NUM_PLAYER_TOKENS")]
#[track_caller]
pub fn get_num_player_tokens(player_src: impl StrArg) -> i32 {
    ok(try_get_num_player_tokens(player_src))
}

/// Like [`get_num_player_tokens`], but returns the error instead of panicking.
#[doc(alias = "GetNumPlayerTokens")]
pub fn try_get_num_player_tokens(player_src: impl StrArg) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x619E4A3D, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetNumResourceMetadata` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x776E864).
///
/// Native `GET_NUM_RESOURCE_METADATA` (`0x776E864`). Panics if the native fails, as Lua
/// raises an error; [`try_get_num_resource_metadata`] returns the error instead.
#[doc(alias = "GetNumResourceMetadata")]
#[doc(alias = "GET_NUM_RESOURCE_METADATA")]
#[track_caller]
pub fn get_num_resource_metadata(resource_name: impl StrArg, metadata_key: impl StrArg) -> i32 {
    ok(try_get_num_resource_metadata(resource_name, metadata_key))
}

/// Like [`get_num_resource_metadata`], but returns the error instead of panicking.
#[doc(alias = "GetNumResourceMetadata")]
pub fn try_get_num_resource_metadata(resource_name: impl StrArg, metadata_key: impl StrArg) -> Result<i32> {
    let resource_name = resource_name.to_str_arg();
    let metadata_key = metadata_key.to_str_arg();
    let results = NativeCall::new()
        .str_opt(resource_name.as_deref())
        .str_opt(metadata_key.as_deref())
        .invoke(0x776E864, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetNumResources` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x863F27B).
///
/// Native `GET_NUM_RESOURCES` (`0x863F27B`). Panics if the native fails, as Lua
/// raises an error; [`try_get_num_resources`] returns the error instead.
#[doc(alias = "GetNumResources")]
#[doc(alias = "GET_NUM_RESOURCES")]
#[track_caller]
pub fn get_num_resources() -> i32 {
    ok(try_get_num_resources())
}

/// Like [`get_num_resources`], but returns the error instead of panicking.
#[doc(alias = "GetNumResources")]
pub fn try_get_num_resources() -> Result<i32> {
    let results = NativeCall::new()
        .invoke(0x863F27B, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPasswordHash` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x23473EA4).
///
/// Native `GET_PASSWORD_HASH` (`0x23473EA4`). Panics if the native fails, as Lua
/// raises an error; [`try_get_password_hash`] returns the error instead.
#[doc(alias = "GetPasswordHash")]
#[doc(alias = "GET_PASSWORD_HASH")]
#[track_caller]
pub fn get_password_hash(password: impl StrArg) -> Option<String> {
    ok(try_get_password_hash(password))
}

/// Like [`get_password_hash`], but returns the error instead of panicking.
#[doc(alias = "GetPasswordHash")]
pub fn try_get_password_hash(password: impl StrArg) -> Result<Option<String>> {
    let password = password.to_str_arg();
    let results = NativeCall::new()
        .str_opt(password.as_deref())
        .invoke(0x23473EA4, ResultKind::String)?;
    Ok(results.string())
}

/// `GetPedArmour` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x2CE311A7).
///
/// Native `GET_PED_ARMOUR` (`0x2CE311A7`). Panics if the native fails, as Lua
/// raises an error; [`try_get_ped_armour`] returns the error instead.
#[doc(alias = "GetPedArmour")]
#[doc(alias = "GET_PED_ARMOUR")]
#[track_caller]
pub fn get_ped_armour(ped: impl EntityArg) -> i32 {
    ok(try_get_ped_armour(ped))
}

/// Like [`get_ped_armour`], but returns the error instead of panicking.
#[doc(alias = "GetPedArmour")]
pub fn try_get_ped_armour(ped: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x2CE311A7, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPedCauseOfDeath` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x63458C27).
///
/// Native `GET_PED_CAUSE_OF_DEATH` (`0x63458C27`). Panics if the native fails, as Lua
/// raises an error; [`try_get_ped_cause_of_death`] returns the error instead.
#[doc(alias = "GetPedCauseOfDeath")]
#[doc(alias = "GET_PED_CAUSE_OF_DEATH")]
#[track_caller]
pub fn get_ped_cause_of_death(ped: impl EntityArg) -> u32 {
    ok(try_get_ped_cause_of_death(ped))
}

/// Like [`get_ped_cause_of_death`], but returns the error instead of panicking.
#[doc(alias = "GetPedCauseOfDeath")]
pub fn try_get_ped_cause_of_death(ped: impl EntityArg) -> Result<u32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x63458C27, ResultKind::Int)?;
    Ok(results.int(0) as u32)
}

/// `GetPedDesiredHeading` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC182F76E).
///
/// Native `GET_PED_DESIRED_HEADING` (`0xC182F76E`). Panics if the native fails, as Lua
/// raises an error; [`try_get_ped_desired_heading`] returns the error instead.
#[doc(alias = "GetPedDesiredHeading")]
#[doc(alias = "GET_PED_DESIRED_HEADING")]
#[track_caller]
pub fn get_ped_desired_heading(ped: impl EntityArg) -> f32 {
    ok(try_get_ped_desired_heading(ped))
}

/// Like [`get_ped_desired_heading`], but returns the error instead of panicking.
#[doc(alias = "GetPedDesiredHeading")]
pub fn try_get_ped_desired_heading(ped: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0xC182F76E, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetPedInVehicleSeat` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x388FDE9A).
///
/// Native `GET_PED_IN_VEHICLE_SEAT` (`0x388FDE9A`). Panics if the native fails, as Lua
/// raises an error; [`try_get_ped_in_vehicle_seat`] returns the error instead.
#[doc(alias = "GetPedInVehicleSeat")]
#[doc(alias = "GET_PED_IN_VEHICLE_SEAT")]
#[track_caller]
pub fn get_ped_in_vehicle_seat(vehicle: impl EntityArg, seat_index: i32) -> i32 {
    ok(try_get_ped_in_vehicle_seat(vehicle, seat_index))
}

/// Like [`get_ped_in_vehicle_seat`], but returns the error instead of panicking.
#[doc(alias = "GetPedInVehicleSeat")]
pub fn try_get_ped_in_vehicle_seat(vehicle: impl EntityArg, seat_index: i32) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(seat_index))
        .invoke(0x388FDE9A, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPedMaxHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA45B6C8D).
///
/// Native `GET_PED_MAX_HEALTH` (`0xA45B6C8D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_ped_max_health`] returns the error instead.
#[doc(alias = "GetPedMaxHealth")]
#[doc(alias = "GET_PED_MAX_HEALTH")]
#[track_caller]
pub fn get_ped_max_health(ped: impl EntityArg) -> i32 {
    ok(try_get_ped_max_health(ped))
}

/// Like [`get_ped_max_health`], but returns the error instead of panicking.
#[doc(alias = "GetPedMaxHealth")]
pub fn try_get_ped_max_health(ped: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0xA45B6C8D, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPedRelationshipGroupHash` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x354F283C).
///
/// Native `GET_PED_RELATIONSHIP_GROUP_HASH` (`0x354F283C`). Panics if the native fails, as Lua
/// raises an error; [`try_get_ped_relationship_group_hash`] returns the error instead.
#[doc(alias = "GetPedRelationshipGroupHash")]
#[doc(alias = "GET_PED_RELATIONSHIP_GROUP_HASH")]
#[track_caller]
pub fn get_ped_relationship_group_hash(ped: impl EntityArg) -> u32 {
    ok(try_get_ped_relationship_group_hash(ped))
}

/// Like [`get_ped_relationship_group_hash`], but returns the error instead of panicking.
#[doc(alias = "GetPedRelationshipGroupHash")]
pub fn try_get_ped_relationship_group_hash(ped: impl EntityArg) -> Result<u32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x354F283C, ResultKind::Int)?;
    Ok(results.int(0) as u32)
}

/// `GetPedScriptTaskCommand` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x84FE084).
///
/// Native `GET_PED_SCRIPT_TASK_COMMAND` (`0x84FE084`). Panics if the native fails, as Lua
/// raises an error; [`try_get_ped_script_task_command`] returns the error instead.
#[doc(alias = "GetPedScriptTaskCommand")]
#[doc(alias = "GET_PED_SCRIPT_TASK_COMMAND")]
#[track_caller]
pub fn get_ped_script_task_command(ped: impl EntityArg) -> u32 {
    ok(try_get_ped_script_task_command(ped))
}

/// Like [`get_ped_script_task_command`], but returns the error instead of panicking.
#[doc(alias = "GetPedScriptTaskCommand")]
pub fn try_get_ped_script_task_command(ped: impl EntityArg) -> Result<u32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x84FE084, ResultKind::Int)?;
    Ok(results.int(0) as u32)
}

/// `GetPedScriptTaskStage` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x44B0E5E2).
///
/// Native `GET_PED_SCRIPT_TASK_STAGE` (`0x44B0E5E2`). Panics if the native fails, as Lua
/// raises an error; [`try_get_ped_script_task_stage`] returns the error instead.
#[doc(alias = "GetPedScriptTaskStage")]
#[doc(alias = "GET_PED_SCRIPT_TASK_STAGE")]
#[track_caller]
pub fn get_ped_script_task_stage(ped: impl EntityArg) -> i32 {
    ok(try_get_ped_script_task_stage(ped))
}

/// Like [`get_ped_script_task_stage`], but returns the error instead of panicking.
#[doc(alias = "GetPedScriptTaskStage")]
pub fn try_get_ped_script_task_stage(ped: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x44B0E5E2, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPedSourceOfDamage` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x535DB43F).
///
/// Native `GET_PED_SOURCE_OF_DAMAGE` (`0x535DB43F`). Panics if the native fails, as Lua
/// raises an error; [`try_get_ped_source_of_damage`] returns the error instead.
#[doc(alias = "GetPedSourceOfDamage")]
#[doc(alias = "GET_PED_SOURCE_OF_DAMAGE")]
#[track_caller]
pub fn get_ped_source_of_damage(ped: impl EntityArg) -> i32 {
    ok(try_get_ped_source_of_damage(ped))
}

/// Like [`get_ped_source_of_damage`], but returns the error instead of panicking.
#[doc(alias = "GetPedSourceOfDamage")]
pub fn try_get_ped_source_of_damage(ped: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x535DB43F, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPedSourceOfDeath` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x84ADF9EB).
///
/// Native `GET_PED_SOURCE_OF_DEATH` (`0x84ADF9EB`). Panics if the native fails, as Lua
/// raises an error; [`try_get_ped_source_of_death`] returns the error instead.
#[doc(alias = "GetPedSourceOfDeath")]
#[doc(alias = "GET_PED_SOURCE_OF_DEATH")]
#[track_caller]
pub fn get_ped_source_of_death(ped: impl EntityArg) -> i32 {
    ok(try_get_ped_source_of_death(ped))
}

/// Like [`get_ped_source_of_death`], but returns the error instead of panicking.
#[doc(alias = "GetPedSourceOfDeath")]
pub fn try_get_ped_source_of_death(ped: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x84ADF9EB, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPedSpecificTaskType` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x7F4563D3).
///
/// Native `GET_PED_SPECIFIC_TASK_TYPE` (`0x7F4563D3`). Panics if the native fails, as Lua
/// raises an error; [`try_get_ped_specific_task_type`] returns the error instead.
#[doc(alias = "GetPedSpecificTaskType")]
#[doc(alias = "GET_PED_SPECIFIC_TASK_TYPE")]
#[track_caller]
pub fn get_ped_specific_task_type(ped: impl EntityArg, index: i32) -> i32 {
    ok(try_get_ped_specific_task_type(ped, index))
}

/// Like [`get_ped_specific_task_type`], but returns the error instead of panicking.
#[doc(alias = "GetPedSpecificTaskType")]
pub fn try_get_ped_specific_task_type(ped: impl EntityArg, index: i32) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(index))
        .invoke(0x7F4563D3, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPedStealthMovement` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x40321B83).
///
/// Native `GET_PED_STEALTH_MOVEMENT` (`0x40321B83`). Panics if the native fails, as Lua
/// raises an error; [`try_get_ped_stealth_movement`] returns the error instead.
#[doc(alias = "GetPedStealthMovement")]
#[doc(alias = "GET_PED_STEALTH_MOVEMENT")]
#[track_caller]
pub fn get_ped_stealth_movement(ped: impl EntityArg) -> bool {
    ok(try_get_ped_stealth_movement(ped))
}

/// Like [`get_ped_stealth_movement`], but returns the error instead of panicking.
#[doc(alias = "GetPedStealthMovement")]
pub fn try_get_ped_stealth_movement(ped: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x40321B83, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `GetPlayerCameraRotation` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x433C765D).
///
/// Native `GET_PLAYER_CAMERA_ROTATION` (`0x433C765D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_camera_rotation`] returns the error instead.
#[doc(alias = "GetPlayerCameraRotation")]
#[doc(alias = "GET_PLAYER_CAMERA_ROTATION")]
#[track_caller]
pub fn get_player_camera_rotation(player_src: impl StrArg) -> Vector3 {
    ok(try_get_player_camera_rotation(player_src))
}

/// Like [`get_player_camera_rotation`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerCameraRotation")]
pub fn try_get_player_camera_rotation(player_src: impl StrArg) -> Result<Vector3> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x433C765D, ResultKind::Vector3)?;
    Ok(results.vector3(0))
}

/// `GetPlayerEndpoint` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFEE404F9).
///
/// Native `GET_PLAYER_ENDPOINT` (`0xFEE404F9`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_endpoint`] returns the error instead.
#[doc(alias = "GetPlayerEndpoint")]
#[doc(alias = "GET_PLAYER_ENDPOINT")]
#[track_caller]
pub fn get_player_endpoint(player_src: impl StrArg) -> Option<String> {
    ok(try_get_player_endpoint(player_src))
}

/// Like [`get_player_endpoint`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerEndpoint")]
pub fn try_get_player_endpoint(player_src: impl StrArg) -> Result<Option<String>> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0xFEE404F9, ResultKind::String)?;
    Ok(results.string())
}

/// `GetPlayerFakeWantedLevel` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x98D244).
///
/// Native `GET_PLAYER_FAKE_WANTED_LEVEL` (`0x98D244`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_fake_wanted_level`] returns the error instead.
#[doc(alias = "GetPlayerFakeWantedLevel")]
#[doc(alias = "GET_PLAYER_FAKE_WANTED_LEVEL")]
#[track_caller]
pub fn get_player_fake_wanted_level(player_src: impl StrArg) -> i32 {
    ok(try_get_player_fake_wanted_level(player_src))
}

/// Like [`get_player_fake_wanted_level`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerFakeWantedLevel")]
pub fn try_get_player_fake_wanted_level(player_src: impl StrArg) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x98D244, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPlayerFocusPos` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x586F80FF).
///
/// Native `GET_PLAYER_FOCUS_POS` (`0x586F80FF`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_focus_pos`] returns the error instead.
#[doc(alias = "GetPlayerFocusPos")]
#[doc(alias = "GET_PLAYER_FOCUS_POS")]
#[track_caller]
pub fn get_player_focus_pos(player_src: impl StrArg) -> Vector3 {
    ok(try_get_player_focus_pos(player_src))
}

/// Like [`get_player_focus_pos`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerFocusPos")]
pub fn try_get_player_focus_pos(player_src: impl StrArg) -> Result<Vector3> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x586F80FF, ResultKind::Vector3)?;
    Ok(results.vector3(0))
}

/// `GetPlayerFromIndex` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC8A9CE08).
///
/// Native `GET_PLAYER_FROM_INDEX` (`0xC8A9CE08`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_from_index`] returns the error instead.
#[doc(alias = "GetPlayerFromIndex")]
#[doc(alias = "GET_PLAYER_FROM_INDEX")]
#[track_caller]
pub fn get_player_from_index(index: i32) -> Option<String> {
    ok(try_get_player_from_index(index))
}

/// Like [`get_player_from_index`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerFromIndex")]
pub fn try_get_player_from_index(index: i32) -> Result<Option<String>> {
    let results = NativeCall::new()
        .int(i64::from(index))
        .invoke(0xC8A9CE08, ResultKind::String)?;
    Ok(results.string())
}

/// `GetPlayerFromStateBagName` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA56135E0).
///
/// Native `GET_PLAYER_FROM_STATE_BAG_NAME` (`0xA56135E0`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_from_state_bag_name`] returns the error instead.
#[doc(alias = "GetPlayerFromStateBagName")]
#[doc(alias = "GET_PLAYER_FROM_STATE_BAG_NAME")]
#[track_caller]
pub fn get_player_from_state_bag_name(bag_name: impl StrArg) -> i32 {
    ok(try_get_player_from_state_bag_name(bag_name))
}

/// Like [`get_player_from_state_bag_name`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerFromStateBagName")]
pub fn try_get_player_from_state_bag_name(bag_name: impl StrArg) -> Result<i32> {
    let bag_name = bag_name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(bag_name.as_deref())
        .invoke(0xA56135E0, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPlayerGuid` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xE52D9680).
///
/// Native `GET_PLAYER_GUID` (`0xE52D9680`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_guid`] returns the error instead.
#[doc(alias = "GetPlayerGuid")]
#[doc(alias = "GET_PLAYER_GUID")]
#[track_caller]
pub fn get_player_guid(player_src: impl StrArg) -> Option<String> {
    ok(try_get_player_guid(player_src))
}

/// Like [`get_player_guid`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerGuid")]
pub fn try_get_player_guid(player_src: impl StrArg) -> Result<Option<String>> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0xE52D9680, ResultKind::String)?;
    Ok(results.string())
}

/// `GetPlayerIdentifier` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x7302DBCF).
///
/// Native `GET_PLAYER_IDENTIFIER` (`0x7302DBCF`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_identifier`] returns the error instead.
#[doc(alias = "GetPlayerIdentifier")]
#[doc(alias = "GET_PLAYER_IDENTIFIER")]
#[track_caller]
pub fn get_player_identifier(player_src: impl StrArg, identifer_index: i32) -> Option<String> {
    ok(try_get_player_identifier(player_src, identifer_index))
}

/// Like [`get_player_identifier`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerIdentifier")]
pub fn try_get_player_identifier(player_src: impl StrArg, identifer_index: i32) -> Result<Option<String>> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .int(i64::from(identifer_index))
        .invoke(0x7302DBCF, ResultKind::String)?;
    Ok(results.string())
}

/// `GetPlayerIdentifierByType` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA61C8FC6).
///
/// Native `GET_PLAYER_IDENTIFIER_BY_TYPE` (`0xA61C8FC6`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_identifier_by_type`] returns the error instead.
#[doc(alias = "GetPlayerIdentifierByType")]
#[doc(alias = "GET_PLAYER_IDENTIFIER_BY_TYPE")]
#[track_caller]
pub fn get_player_identifier_by_type(player_src: impl StrArg, identifier_type: impl StrArg) -> Option<String> {
    ok(try_get_player_identifier_by_type(player_src, identifier_type))
}

/// Like [`get_player_identifier_by_type`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerIdentifierByType")]
pub fn try_get_player_identifier_by_type(player_src: impl StrArg, identifier_type: impl StrArg) -> Result<Option<String>> {
    let player_src = player_src.to_str_arg();
    let identifier_type = identifier_type.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .str_opt(identifier_type.as_deref())
        .invoke(0xA61C8FC6, ResultKind::String)?;
    Ok(results.string())
}

/// `GetPlayerInvincible` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x680C90EE).
///
/// Native `GET_PLAYER_INVINCIBLE` (`0x680C90EE`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_invincible`] returns the error instead.
#[doc(alias = "GetPlayerInvincible")]
#[doc(alias = "GET_PLAYER_INVINCIBLE")]
#[track_caller]
pub fn get_player_invincible(player_src: impl StrArg) -> bool {
    ok(try_get_player_invincible(player_src))
}

/// Like [`get_player_invincible`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerInvincible")]
pub fn try_get_player_invincible(player_src: impl StrArg) -> Result<bool> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x680C90EE, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `GetPlayerLastMsg` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x427E8E6A).
///
/// Native `GET_PLAYER_LAST_MSG` (`0x427E8E6A`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_last_msg`] returns the error instead.
#[doc(alias = "GetPlayerLastMsg")]
#[doc(alias = "GET_PLAYER_LAST_MSG")]
#[track_caller]
pub fn get_player_last_msg(player_src: impl StrArg) -> i32 {
    ok(try_get_player_last_msg(player_src))
}

/// Like [`get_player_last_msg`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerLastMsg")]
pub fn try_get_player_last_msg(player_src: impl StrArg) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x427E8E6A, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPlayerMaxArmour` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x2A50657).
///
/// Native `GET_PLAYER_MAX_ARMOUR` (`0x2A50657`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_max_armour`] returns the error instead.
#[doc(alias = "GetPlayerMaxArmour")]
#[doc(alias = "GET_PLAYER_MAX_ARMOUR")]
#[track_caller]
pub fn get_player_max_armour(player_src: impl StrArg) -> i32 {
    ok(try_get_player_max_armour(player_src))
}

/// Like [`get_player_max_armour`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerMaxArmour")]
pub fn try_get_player_max_armour(player_src: impl StrArg) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x2A50657, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPlayerMaxHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8154E470).
///
/// Native `GET_PLAYER_MAX_HEALTH` (`0x8154E470`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_max_health`] returns the error instead.
#[doc(alias = "GetPlayerMaxHealth")]
#[doc(alias = "GET_PLAYER_MAX_HEALTH")]
#[track_caller]
pub fn get_player_max_health(player_src: impl StrArg) -> i32 {
    ok(try_get_player_max_health(player_src))
}

/// Like [`get_player_max_health`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerMaxHealth")]
pub fn try_get_player_max_health(player_src: impl StrArg) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x8154E470, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPlayerMeleeWeaponDamageModifier` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8689A825).
///
/// Native `GET_PLAYER_MELEE_WEAPON_DAMAGE_MODIFIER` (`0x8689A825`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_melee_weapon_damage_modifier`] returns the error instead.
#[doc(alias = "GetPlayerMeleeWeaponDamageModifier")]
#[doc(alias = "GET_PLAYER_MELEE_WEAPON_DAMAGE_MODIFIER")]
#[track_caller]
pub fn get_player_melee_weapon_damage_modifier(player_id: impl StrArg) -> f32 {
    ok(try_get_player_melee_weapon_damage_modifier(player_id))
}

/// Like [`get_player_melee_weapon_damage_modifier`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerMeleeWeaponDamageModifier")]
pub fn try_get_player_melee_weapon_damage_modifier(player_id: impl StrArg) -> Result<f32> {
    let player_id = player_id.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_id.as_deref())
        .invoke(0x8689A825, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetPlayerName` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x406B4B20).
///
/// Native `GET_PLAYER_NAME` (`0x406B4B20`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_name`] returns the error instead.
#[doc(alias = "GetPlayerName")]
#[doc(alias = "GET_PLAYER_NAME")]
#[track_caller]
pub fn get_player_name(player_src: impl StrArg) -> Option<String> {
    ok(try_get_player_name(player_src))
}

/// Like [`get_player_name`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerName")]
pub fn try_get_player_name(player_src: impl StrArg) -> Result<Option<String>> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x406B4B20, ResultKind::String)?;
    Ok(results.string())
}

/// `GetPlayerPed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x6E31E993).
///
/// Native `GET_PLAYER_PED` (`0x6E31E993`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_ped`] returns the error instead.
#[doc(alias = "GetPlayerPed")]
#[doc(alias = "GET_PLAYER_PED")]
#[track_caller]
pub fn get_player_ped(player_src: impl StrArg) -> i32 {
    ok(try_get_player_ped(player_src))
}

/// Like [`get_player_ped`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerPed")]
pub fn try_get_player_ped(player_src: impl StrArg) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x6E31E993, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPlayerPeerStatistics` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9A928294).
///
/// Native `GET_PLAYER_PEER_STATISTICS` (`0x9A928294`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_peer_statistics`] returns the error instead.
#[doc(alias = "GetPlayerPeerStatistics")]
#[doc(alias = "GET_PLAYER_PEER_STATISTICS")]
#[track_caller]
pub fn get_player_peer_statistics(player_src: impl StrArg, peer_statistic: i32) -> i32 {
    ok(try_get_player_peer_statistics(player_src, peer_statistic))
}

/// Like [`get_player_peer_statistics`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerPeerStatistics")]
pub fn try_get_player_peer_statistics(player_src: impl StrArg, peer_statistic: i32) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .int(i64::from(peer_statistic))
        .invoke(0x9A928294, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPlayerPing` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFF1290D4).
///
/// Native `GET_PLAYER_PING` (`0xFF1290D4`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_ping`] returns the error instead.
#[doc(alias = "GetPlayerPing")]
#[doc(alias = "GET_PLAYER_PING")]
#[track_caller]
pub fn get_player_ping(player_src: impl StrArg) -> i32 {
    ok(try_get_player_ping(player_src))
}

/// Like [`get_player_ping`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerPing")]
pub fn try_get_player_ping(player_src: impl StrArg) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0xFF1290D4, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPlayerRoutingBucket` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x52441C34).
///
/// Native `GET_PLAYER_ROUTING_BUCKET` (`0x52441C34`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_routing_bucket`] returns the error instead.
#[doc(alias = "GetPlayerRoutingBucket")]
#[doc(alias = "GET_PLAYER_ROUTING_BUCKET")]
#[track_caller]
pub fn get_player_routing_bucket(player_src: impl StrArg) -> i32 {
    ok(try_get_player_routing_bucket(player_src))
}

/// Like [`get_player_routing_bucket`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerRoutingBucket")]
pub fn try_get_player_routing_bucket(player_src: impl StrArg) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x52441C34, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPlayerTeam` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9873E404).
///
/// Native `GET_PLAYER_TEAM` (`0x9873E404`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_team`] returns the error instead.
#[doc(alias = "GetPlayerTeam")]
#[doc(alias = "GET_PLAYER_TEAM")]
#[track_caller]
pub fn get_player_team(player_src: impl StrArg) -> i32 {
    ok(try_get_player_team(player_src))
}

/// Like [`get_player_team`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerTeam")]
pub fn try_get_player_team(player_src: impl StrArg) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x9873E404, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPlayerTimeInPursuit` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x7ADE63E1).
///
/// Native `GET_PLAYER_TIME_IN_PURSUIT` (`0x7ADE63E1`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_time_in_pursuit`] returns the error instead.
#[doc(alias = "GetPlayerTimeInPursuit")]
#[doc(alias = "GET_PLAYER_TIME_IN_PURSUIT")]
#[track_caller]
pub fn get_player_time_in_pursuit(player_src: impl StrArg, last_pursuit: bool) -> i32 {
    ok(try_get_player_time_in_pursuit(player_src, last_pursuit))
}

/// Like [`get_player_time_in_pursuit`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerTimeInPursuit")]
pub fn try_get_player_time_in_pursuit(player_src: impl StrArg, last_pursuit: bool) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .bool(last_pursuit)
        .invoke(0x7ADE63E1, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPlayerTimeOnline` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x67D2E605).
///
/// Native `GET_PLAYER_TIME_ONLINE` (`0x67D2E605`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_time_online`] returns the error instead.
#[doc(alias = "GetPlayerTimeOnline")]
#[doc(alias = "GET_PLAYER_TIME_ONLINE")]
#[track_caller]
pub fn get_player_time_online(player_src: impl StrArg) -> i32 {
    ok(try_get_player_time_online(player_src))
}

/// Like [`get_player_time_online`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerTimeOnline")]
pub fn try_get_player_time_online(player_src: impl StrArg) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x67D2E605, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPlayerToken` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x54C06897).
///
/// Native `GET_PLAYER_TOKEN` (`0x54C06897`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_token`] returns the error instead.
#[doc(alias = "GetPlayerToken")]
#[doc(alias = "GET_PLAYER_TOKEN")]
#[track_caller]
pub fn get_player_token(player_src: impl StrArg, index: i32) -> Option<String> {
    ok(try_get_player_token(player_src, index))
}

/// Like [`get_player_token`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerToken")]
pub fn try_get_player_token(player_src: impl StrArg, index: i32) -> Result<Option<String>> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .int(i64::from(index))
        .invoke(0x54C06897, ResultKind::String)?;
    Ok(results.string())
}

/// `GetPlayerWantedCentrePosition` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x821F2D2C).
///
/// Native `GET_PLAYER_WANTED_CENTRE_POSITION` (`0x821F2D2C`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_wanted_centre_position`] returns the error instead.
#[doc(alias = "GetPlayerWantedCentrePosition")]
#[doc(alias = "GET_PLAYER_WANTED_CENTRE_POSITION")]
#[track_caller]
pub fn get_player_wanted_centre_position(player_src: impl StrArg) -> Vector3 {
    ok(try_get_player_wanted_centre_position(player_src))
}

/// Like [`get_player_wanted_centre_position`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerWantedCentrePosition")]
pub fn try_get_player_wanted_centre_position(player_src: impl StrArg) -> Result<Vector3> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x821F2D2C, ResultKind::Vector3)?;
    Ok(results.vector3(0))
}

/// `GetPlayerWantedLevel` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xBDCDD163).
///
/// Native `GET_PLAYER_WANTED_LEVEL` (`0xBDCDD163`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_wanted_level`] returns the error instead.
#[doc(alias = "GetPlayerWantedLevel")]
#[doc(alias = "GET_PLAYER_WANTED_LEVEL")]
#[track_caller]
pub fn get_player_wanted_level(player_src: impl StrArg) -> i32 {
    ok(try_get_player_wanted_level(player_src))
}

/// Like [`get_player_wanted_level`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerWantedLevel")]
pub fn try_get_player_wanted_level(player_src: impl StrArg) -> Result<i32> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0xBDCDD163, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetPlayerWeaponDamageModifier` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x2A3D7CDA).
///
/// Native `GET_PLAYER_WEAPON_DAMAGE_MODIFIER` (`0x2A3D7CDA`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_weapon_damage_modifier`] returns the error instead.
#[doc(alias = "GetPlayerWeaponDamageModifier")]
#[doc(alias = "GET_PLAYER_WEAPON_DAMAGE_MODIFIER")]
#[track_caller]
pub fn get_player_weapon_damage_modifier(player_id: impl StrArg) -> f32 {
    ok(try_get_player_weapon_damage_modifier(player_id))
}

/// Like [`get_player_weapon_damage_modifier`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerWeaponDamageModifier")]
pub fn try_get_player_weapon_damage_modifier(player_id: impl StrArg) -> Result<f32> {
    let player_id = player_id.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_id.as_deref())
        .invoke(0x2A3D7CDA, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetPlayerWeaponDefenseModifier` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xF1543251).
///
/// Native `GET_PLAYER_WEAPON_DEFENSE_MODIFIER` (`0xF1543251`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_weapon_defense_modifier`] returns the error instead.
#[doc(alias = "GetPlayerWeaponDefenseModifier")]
#[doc(alias = "GET_PLAYER_WEAPON_DEFENSE_MODIFIER")]
#[track_caller]
pub fn get_player_weapon_defense_modifier(player_id: impl StrArg) -> f32 {
    ok(try_get_player_weapon_defense_modifier(player_id))
}

/// Like [`get_player_weapon_defense_modifier`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerWeaponDefenseModifier")]
pub fn try_get_player_weapon_defense_modifier(player_id: impl StrArg) -> Result<f32> {
    let player_id = player_id.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_id.as_deref())
        .invoke(0xF1543251, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetPlayerWeaponDefenseModifier_2` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x986B65FF).
///
/// Native `GET_PLAYER_WEAPON_DEFENSE_MODIFIER_2` (`0x986B65FF`). Panics if the native fails, as Lua
/// raises an error; [`try_get_player_weapon_defense_modifier_2`] returns the error instead.
#[doc(alias = "GetPlayerWeaponDefenseModifier_2")]
#[doc(alias = "GET_PLAYER_WEAPON_DEFENSE_MODIFIER_2")]
#[track_caller]
pub fn get_player_weapon_defense_modifier_2(player_id: impl StrArg) -> f32 {
    ok(try_get_player_weapon_defense_modifier_2(player_id))
}

/// Like [`get_player_weapon_defense_modifier_2`], but returns the error instead of panicking.
#[doc(alias = "GetPlayerWeaponDefenseModifier_2")]
pub fn try_get_player_weapon_defense_modifier_2(player_id: impl StrArg) -> Result<f32> {
    let player_id = player_id.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_id.as_deref())
        .invoke(0x986B65FF, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetRegisteredCommands` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD4BEF069).
///
/// Native `GET_REGISTERED_COMMANDS` (`0xD4BEF069`). Panics if the native fails, as Lua
/// raises an error; [`try_get_registered_commands`] returns the error instead.
#[doc(alias = "GetRegisteredCommands")]
#[doc(alias = "GET_REGISTERED_COMMANDS")]
#[track_caller]
pub fn get_registered_commands<T: DeserializeOwned>() -> T {
    ok(try_get_registered_commands())
}

/// Like [`get_registered_commands`], but returns the error instead of panicking.
#[doc(alias = "GetRegisteredCommands")]
pub fn try_get_registered_commands<T: DeserializeOwned>() -> Result<T> {
    let results = NativeCall::new()
        .invoke(0xD4BEF069, ResultKind::Object)?;
    results.object()
}

/// `GetResourceByFindIndex` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x387246B7).
///
/// Native `GET_RESOURCE_BY_FIND_INDEX` (`0x387246B7`). Panics if the native fails, as Lua
/// raises an error; [`try_get_resource_by_find_index`] returns the error instead.
#[doc(alias = "GetResourceByFindIndex")]
#[doc(alias = "GET_RESOURCE_BY_FIND_INDEX")]
#[track_caller]
pub fn get_resource_by_find_index(find_index: i32) -> Option<String> {
    ok(try_get_resource_by_find_index(find_index))
}

/// Like [`get_resource_by_find_index`], but returns the error instead of panicking.
#[doc(alias = "GetResourceByFindIndex")]
pub fn try_get_resource_by_find_index(find_index: i32) -> Result<Option<String>> {
    let results = NativeCall::new()
        .int(i64::from(find_index))
        .invoke(0x387246B7, ResultKind::String)?;
    Ok(results.string())
}

/// `GetResourceCommands` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x97628584).
///
/// Native `GET_RESOURCE_COMMANDS` (`0x97628584`). Panics if the native fails, as Lua
/// raises an error; [`try_get_resource_commands`] returns the error instead.
#[doc(alias = "GetResourceCommands")]
#[doc(alias = "GET_RESOURCE_COMMANDS")]
#[track_caller]
pub fn get_resource_commands<T: DeserializeOwned>(resource: impl StrArg) -> T {
    ok(try_get_resource_commands(resource))
}

/// Like [`get_resource_commands`], but returns the error instead of panicking.
#[doc(alias = "GetResourceCommands")]
pub fn try_get_resource_commands<T: DeserializeOwned>(resource: impl StrArg) -> Result<T> {
    let resource = resource.to_str_arg();
    let results = NativeCall::new()
        .str_opt(resource.as_deref())
        .invoke(0x97628584, ResultKind::Object)?;
    results.object()
}

/// `GetResourceKvpFloat` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x35BDCEEA).
///
/// Native `GET_RESOURCE_KVP_FLOAT` (`0x35BDCEEA`). Panics if the native fails, as Lua
/// raises an error; [`try_get_resource_kvp_float`] returns the error instead.
#[doc(alias = "GetResourceKvpFloat")]
#[doc(alias = "GET_RESOURCE_KVP_FLOAT")]
#[track_caller]
pub fn get_resource_kvp_float(key: impl StrArg) -> f32 {
    ok(try_get_resource_kvp_float(key))
}

/// Like [`get_resource_kvp_float`], but returns the error instead of panicking.
#[doc(alias = "GetResourceKvpFloat")]
pub fn try_get_resource_kvp_float(key: impl StrArg) -> Result<f32> {
    let key = key.to_str_arg();
    let results = NativeCall::new()
        .str_opt(key.as_deref())
        .invoke(0x35BDCEEA, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetResourceKvpInt` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x557B586A).
///
/// Native `GET_RESOURCE_KVP_INT` (`0x557B586A`). Panics if the native fails, as Lua
/// raises an error; [`try_get_resource_kvp_int`] returns the error instead.
#[doc(alias = "GetResourceKvpInt")]
#[doc(alias = "GET_RESOURCE_KVP_INT")]
#[track_caller]
pub fn get_resource_kvp_int(key: impl StrArg) -> i32 {
    ok(try_get_resource_kvp_int(key))
}

/// Like [`get_resource_kvp_int`], but returns the error instead of panicking.
#[doc(alias = "GetResourceKvpInt")]
pub fn try_get_resource_kvp_int(key: impl StrArg) -> Result<i32> {
    let key = key.to_str_arg();
    let results = NativeCall::new()
        .str_opt(key.as_deref())
        .invoke(0x557B586A, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetResourceKvpString` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x5240DA5A).
///
/// Native `GET_RESOURCE_KVP_STRING` (`0x5240DA5A`). Panics if the native fails, as Lua
/// raises an error; [`try_get_resource_kvp_string`] returns the error instead.
#[doc(alias = "GetResourceKvpString")]
#[doc(alias = "GET_RESOURCE_KVP_STRING")]
#[track_caller]
pub fn get_resource_kvp_string(key: impl StrArg) -> Option<String> {
    ok(try_get_resource_kvp_string(key))
}

/// Like [`get_resource_kvp_string`], but returns the error instead of panicking.
#[doc(alias = "GetResourceKvpString")]
pub fn try_get_resource_kvp_string(key: impl StrArg) -> Result<Option<String>> {
    let key = key.to_str_arg();
    let results = NativeCall::new()
        .str_opt(key.as_deref())
        .invoke(0x5240DA5A, ResultKind::String)?;
    Ok(results.string())
}

/// `GetResourceMetadata` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x964BAB1D).
///
/// Native `GET_RESOURCE_METADATA` (`0x964BAB1D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_resource_metadata`] returns the error instead.
#[doc(alias = "GetResourceMetadata")]
#[doc(alias = "GET_RESOURCE_METADATA")]
#[track_caller]
pub fn get_resource_metadata(resource_name: impl StrArg, metadata_key: impl StrArg, index: i32) -> Option<String> {
    ok(try_get_resource_metadata(resource_name, metadata_key, index))
}

/// Like [`get_resource_metadata`], but returns the error instead of panicking.
#[doc(alias = "GetResourceMetadata")]
pub fn try_get_resource_metadata(resource_name: impl StrArg, metadata_key: impl StrArg, index: i32) -> Result<Option<String>> {
    let resource_name = resource_name.to_str_arg();
    let metadata_key = metadata_key.to_str_arg();
    let results = NativeCall::new()
        .str_opt(resource_name.as_deref())
        .str_opt(metadata_key.as_deref())
        .int(i64::from(index))
        .invoke(0x964BAB1D, ResultKind::String)?;
    Ok(results.string())
}

/// `GetResourcePath` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x61DCF017).
///
/// Native `GET_RESOURCE_PATH` (`0x61DCF017`). Panics if the native fails, as Lua
/// raises an error; [`try_get_resource_path`] returns the error instead.
#[doc(alias = "GetResourcePath")]
#[doc(alias = "GET_RESOURCE_PATH")]
#[track_caller]
pub fn get_resource_path(resource_name: impl StrArg) -> Option<String> {
    ok(try_get_resource_path(resource_name))
}

/// Like [`get_resource_path`], but returns the error instead of panicking.
#[doc(alias = "GetResourcePath")]
pub fn try_get_resource_path(resource_name: impl StrArg) -> Result<Option<String>> {
    let resource_name = resource_name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(resource_name.as_deref())
        .invoke(0x61DCF017, ResultKind::String)?;
    Ok(results.string())
}

/// `GetResourceState` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x4039B485).
///
/// Native `GET_RESOURCE_STATE` (`0x4039B485`). Panics if the native fails, as Lua
/// raises an error; [`try_get_resource_state`] returns the error instead.
#[doc(alias = "GetResourceState")]
#[doc(alias = "GET_RESOURCE_STATE")]
#[track_caller]
pub fn get_resource_state(resource_name: impl StrArg) -> Option<String> {
    ok(try_get_resource_state(resource_name))
}

/// Like [`get_resource_state`], but returns the error instead of panicking.
#[doc(alias = "GetResourceState")]
pub fn try_get_resource_state(resource_name: impl StrArg) -> Result<Option<String>> {
    let resource_name = resource_name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(resource_name.as_deref())
        .invoke(0x4039B485, ResultKind::String)?;
    Ok(results.string())
}

/// `GetSeatPedIsUsing` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x57B78C17).
///
/// Native `GET_SEAT_PED_IS_USING` (`0x57B78C17`). Panics if the native fails, as Lua
/// raises an error; [`try_get_seat_ped_is_using`] returns the error instead.
#[doc(alias = "GetSeatPedIsUsing")]
#[doc(alias = "GET_SEAT_PED_IS_USING")]
#[track_caller]
pub fn get_seat_ped_is_using(ped: impl EntityArg) -> i32 {
    ok(try_get_seat_ped_is_using(ped))
}

/// Like [`get_seat_ped_is_using`], but returns the error instead of panicking.
#[doc(alias = "GetSeatPedIsUsing")]
pub fn try_get_seat_ped_is_using(ped: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x57B78C17, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetSelectedPedWeapon` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD240123E).
///
/// Native `GET_SELECTED_PED_WEAPON` (`0xD240123E`). Panics if the native fails, as Lua
/// raises an error; [`try_get_selected_ped_weapon`] returns the error instead.
#[doc(alias = "GetSelectedPedWeapon")]
#[doc(alias = "GET_SELECTED_PED_WEAPON")]
#[track_caller]
pub fn get_selected_ped_weapon(ped: impl EntityArg) -> u32 {
    ok(try_get_selected_ped_weapon(ped))
}

/// Like [`get_selected_ped_weapon`], but returns the error instead of panicking.
#[doc(alias = "GetSelectedPedWeapon")]
pub fn try_get_selected_ped_weapon(ped: impl EntityArg) -> Result<u32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0xD240123E, ResultKind::Int)?;
    Ok(results.int(0) as u32)
}

/// `GetStateBagKeys` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x78D864C7).
///
/// Native `GET_STATE_BAG_KEYS` (`0x78D864C7`). Panics if the native fails, as Lua
/// raises an error; [`try_get_state_bag_keys`] returns the error instead.
#[doc(alias = "GetStateBagKeys")]
#[doc(alias = "GET_STATE_BAG_KEYS")]
#[track_caller]
pub fn get_state_bag_keys<T: DeserializeOwned>(bag_name: impl StrArg) -> T {
    ok(try_get_state_bag_keys(bag_name))
}

/// Like [`get_state_bag_keys`], but returns the error instead of panicking.
#[doc(alias = "GetStateBagKeys")]
pub fn try_get_state_bag_keys<T: DeserializeOwned>(bag_name: impl StrArg) -> Result<T> {
    let bag_name = bag_name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(bag_name.as_deref())
        .invoke(0x78D864C7, ResultKind::Object)?;
    results.object()
}

/// `GetStateBagValue` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x637F4C75).
///
/// Native `GET_STATE_BAG_VALUE` (`0x637F4C75`). Panics if the native fails, as Lua
/// raises an error; [`try_get_state_bag_value`] returns the error instead.
#[doc(alias = "GetStateBagValue")]
#[doc(alias = "GET_STATE_BAG_VALUE")]
#[track_caller]
pub fn get_state_bag_value<T: DeserializeOwned>(bag_name: impl StrArg, key: impl StrArg) -> T {
    ok(try_get_state_bag_value(bag_name, key))
}

/// Like [`get_state_bag_value`], but returns the error instead of panicking.
#[doc(alias = "GetStateBagValue")]
pub fn try_get_state_bag_value<T: DeserializeOwned>(bag_name: impl StrArg, key: impl StrArg) -> Result<T> {
    let bag_name = bag_name.to_str_arg();
    let key = key.to_str_arg();
    let results = NativeCall::new()
        .str_opt(bag_name.as_deref())
        .str_opt(key.as_deref())
        .invoke(0x637F4C75, ResultKind::Object)?;
    results.object()
}

/// `GetThrusterSideRcsThrottle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1C939E87).
///
/// Native `GET_THRUSTER_SIDE_RCS_THROTTLE` (`0x1C939E87`). Panics if the native fails, as Lua
/// raises an error; [`try_get_thruster_side_rcs_throttle`] returns the error instead.
#[doc(alias = "GetThrusterSideRcsThrottle")]
#[doc(alias = "GET_THRUSTER_SIDE_RCS_THROTTLE")]
#[track_caller]
pub fn get_thruster_side_rcs_throttle(jetpack: impl EntityArg) -> f32 {
    ok(try_get_thruster_side_rcs_throttle(jetpack))
}

/// Like [`get_thruster_side_rcs_throttle`], but returns the error instead of panicking.
#[doc(alias = "GetThrusterSideRcsThrottle")]
pub fn try_get_thruster_side_rcs_throttle(jetpack: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(jetpack.to_handle()))
        .invoke(0x1C939E87, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetThrusterThrottle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x94E24C96).
///
/// Native `GET_THRUSTER_THROTTLE` (`0x94E24C96`). Panics if the native fails, as Lua
/// raises an error; [`try_get_thruster_throttle`] returns the error instead.
#[doc(alias = "GetThrusterThrottle")]
#[doc(alias = "GET_THRUSTER_THROTTLE")]
#[track_caller]
pub fn get_thruster_throttle(jetpack: impl EntityArg) -> f32 {
    ok(try_get_thruster_throttle(jetpack))
}

/// Like [`get_thruster_throttle`], but returns the error instead of panicking.
#[doc(alias = "GetThrusterThrottle")]
pub fn try_get_thruster_throttle(jetpack: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(jetpack.to_handle()))
        .invoke(0x94E24C96, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetTrainBackwardCarriage` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x456E34A).
///
/// Native `GET_TRAIN_BACKWARD_CARRIAGE` (`0x456E34A`). Panics if the native fails, as Lua
/// raises an error; [`try_get_train_backward_carriage`] returns the error instead.
#[doc(alias = "GetTrainBackwardCarriage")]
#[doc(alias = "GET_TRAIN_BACKWARD_CARRIAGE")]
#[track_caller]
pub fn get_train_backward_carriage(train: impl EntityArg) -> i32 {
    ok(try_get_train_backward_carriage(train))
}

/// Like [`get_train_backward_carriage`], but returns the error instead of panicking.
#[doc(alias = "GetTrainBackwardCarriage")]
pub fn try_get_train_backward_carriage(train: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(train.to_handle()))
        .invoke(0x456E34A, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetTrainCarriageEngine` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x95070FA).
///
/// Native `GET_TRAIN_CARRIAGE_ENGINE` (`0x95070FA`). Panics if the native fails, as Lua
/// raises an error; [`try_get_train_carriage_engine`] returns the error instead.
#[doc(alias = "GetTrainCarriageEngine")]
#[doc(alias = "GET_TRAIN_CARRIAGE_ENGINE")]
#[track_caller]
pub fn get_train_carriage_engine(train: impl EntityArg) -> i32 {
    ok(try_get_train_carriage_engine(train))
}

/// Like [`get_train_carriage_engine`], but returns the error instead of panicking.
#[doc(alias = "GetTrainCarriageEngine")]
pub fn try_get_train_carriage_engine(train: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(train.to_handle()))
        .invoke(0x95070FA, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetTrainCarriageIndex` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x4B8285CF).
///
/// Native `GET_TRAIN_CARRIAGE_INDEX` (`0x4B8285CF`). Panics if the native fails, as Lua
/// raises an error; [`try_get_train_carriage_index`] returns the error instead.
#[doc(alias = "GetTrainCarriageIndex")]
#[doc(alias = "GET_TRAIN_CARRIAGE_INDEX")]
#[track_caller]
pub fn get_train_carriage_index(train: impl EntityArg) -> i32 {
    ok(try_get_train_carriage_index(train))
}

/// Like [`get_train_carriage_index`], but returns the error instead of panicking.
#[doc(alias = "GetTrainCarriageIndex")]
pub fn try_get_train_carriage_index(train: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(train.to_handle()))
        .invoke(0x4B8285CF, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetTrainCruiseSpeed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA4921EF5).
///
/// Native `GET_TRAIN_CRUISE_SPEED` (`0xA4921EF5`). Panics if the native fails, as Lua
/// raises an error; [`try_get_train_cruise_speed`] returns the error instead.
#[doc(alias = "GetTrainCruiseSpeed")]
#[doc(alias = "GET_TRAIN_CRUISE_SPEED")]
#[track_caller]
pub fn get_train_cruise_speed(train: impl EntityArg) -> f32 {
    ok(try_get_train_cruise_speed(train))
}

/// Like [`get_train_cruise_speed`], but returns the error instead of panicking.
#[doc(alias = "GetTrainCruiseSpeed")]
pub fn try_get_train_cruise_speed(train: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(train.to_handle()))
        .invoke(0xA4921EF5, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetTrainDirection` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8DAF79B6).
///
/// Native `GET_TRAIN_DIRECTION` (`0x8DAF79B6`). Panics if the native fails, as Lua
/// raises an error; [`try_get_train_direction`] returns the error instead.
#[doc(alias = "GetTrainDirection")]
#[doc(alias = "GET_TRAIN_DIRECTION")]
#[track_caller]
pub fn get_train_direction(train: impl EntityArg) -> bool {
    ok(try_get_train_direction(train))
}

/// Like [`get_train_direction`], but returns the error instead of panicking.
#[doc(alias = "GetTrainDirection")]
pub fn try_get_train_direction(train: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(train.to_handle()))
        .invoke(0x8DAF79B6, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `GetTrainForwardCarriage` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x24DC88D9).
///
/// Native `GET_TRAIN_FORWARD_CARRIAGE` (`0x24DC88D9`). Panics if the native fails, as Lua
/// raises an error; [`try_get_train_forward_carriage`] returns the error instead.
#[doc(alias = "GetTrainForwardCarriage")]
#[doc(alias = "GET_TRAIN_FORWARD_CARRIAGE")]
#[track_caller]
pub fn get_train_forward_carriage(train: impl EntityArg) -> i32 {
    ok(try_get_train_forward_carriage(train))
}

/// Like [`get_train_forward_carriage`], but returns the error instead of panicking.
#[doc(alias = "GetTrainForwardCarriage")]
pub fn try_get_train_forward_carriage(train: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(train.to_handle()))
        .invoke(0x24DC88D9, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetTrainState` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x81B50033).
///
/// Native `GET_TRAIN_STATE` (`0x81B50033`). Panics if the native fails, as Lua
/// raises an error; [`try_get_train_state`] returns the error instead.
#[doc(alias = "GetTrainState")]
#[doc(alias = "GET_TRAIN_STATE")]
#[track_caller]
pub fn get_train_state(train: impl EntityArg) -> i32 {
    ok(try_get_train_state(train))
}

/// Like [`get_train_state`], but returns the error instead of panicking.
#[doc(alias = "GetTrainState")]
pub fn try_get_train_state(train: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(train.to_handle()))
        .invoke(0x81B50033, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetTrainTrackIndex` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9AA339D).
///
/// Native `GET_TRAIN_TRACK_INDEX` (`0x9AA339D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_train_track_index`] returns the error instead.
#[doc(alias = "GetTrainTrackIndex")]
#[doc(alias = "GET_TRAIN_TRACK_INDEX")]
#[track_caller]
pub fn get_train_track_index(train: impl EntityArg) -> i32 {
    ok(try_get_train_track_index(train))
}

/// Like [`get_train_track_index`], but returns the error instead of panicking.
#[doc(alias = "GetTrainTrackIndex")]
pub fn try_get_train_track_index(train: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(train.to_handle()))
        .invoke(0x9AA339D, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehicleBodyHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x2B2FCC28).
///
/// Native `GET_VEHICLE_BODY_HEALTH` (`0x2B2FCC28`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_body_health`] returns the error instead.
#[doc(alias = "GetVehicleBodyHealth")]
#[doc(alias = "GET_VEHICLE_BODY_HEALTH")]
#[track_caller]
pub fn get_vehicle_body_health(vehicle: impl EntityArg) -> f32 {
    ok(try_get_vehicle_body_health(vehicle))
}

/// Like [`get_vehicle_body_health`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleBodyHealth")]
pub fn try_get_vehicle_body_health(vehicle: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x2B2FCC28, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetVehicleColours` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x40D82D88).
///
/// Native `GET_VEHICLE_COLOURS` (`0x40D82D88`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_colours`] returns the error instead.
#[doc(alias = "GetVehicleColours")]
#[doc(alias = "GET_VEHICLE_COLOURS")]
#[track_caller]
pub fn get_vehicle_colours(vehicle: impl EntityArg) -> (i32, i32) {
    ok(try_get_vehicle_colours(vehicle))
}

/// Like [`get_vehicle_colours`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleColours")]
pub fn try_get_vehicle_colours(vehicle: impl EntityArg) -> Result<(i32, i32)> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .out_int(0)
        .out_int(0)
        .invoke(0x40D82D88, ResultKind::Void)?;
    Ok((results.int(0), results.int(1)))
}

/// `GetVehicleCustomPrimaryColour` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1C2B9FEF).
///
/// Native `GET_VEHICLE_CUSTOM_PRIMARY_COLOUR` (`0x1C2B9FEF`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_custom_primary_colour`] returns the error instead.
#[doc(alias = "GetVehicleCustomPrimaryColour")]
#[doc(alias = "GET_VEHICLE_CUSTOM_PRIMARY_COLOUR")]
#[track_caller]
pub fn get_vehicle_custom_primary_colour(vehicle: impl EntityArg) -> (i32, i32, i32) {
    ok(try_get_vehicle_custom_primary_colour(vehicle))
}

/// Like [`get_vehicle_custom_primary_colour`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleCustomPrimaryColour")]
pub fn try_get_vehicle_custom_primary_colour(vehicle: impl EntityArg) -> Result<(i32, i32, i32)> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .out_int(0)
        .out_int(0)
        .out_int(0)
        .invoke(0x1C2B9FEF, ResultKind::Void)?;
    Ok((results.int(0), results.int(1), results.int(2)))
}

/// `GetVehicleCustomSecondaryColour` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x3FF247A2).
///
/// Native `GET_VEHICLE_CUSTOM_SECONDARY_COLOUR` (`0x3FF247A2`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_custom_secondary_colour`] returns the error instead.
#[doc(alias = "GetVehicleCustomSecondaryColour")]
#[doc(alias = "GET_VEHICLE_CUSTOM_SECONDARY_COLOUR")]
#[track_caller]
pub fn get_vehicle_custom_secondary_colour(vehicle: impl EntityArg) -> (i32, i32, i32) {
    ok(try_get_vehicle_custom_secondary_colour(vehicle))
}

/// Like [`get_vehicle_custom_secondary_colour`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleCustomSecondaryColour")]
pub fn try_get_vehicle_custom_secondary_colour(vehicle: impl EntityArg) -> Result<(i32, i32, i32)> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .out_int(0)
        .out_int(0)
        .out_int(0)
        .invoke(0x3FF247A2, ResultKind::Void)?;
    Ok((results.int(0), results.int(1), results.int(2)))
}

/// `GetVehicleDashboardColour` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA0DBD08D).
///
/// Native `GET_VEHICLE_DASHBOARD_COLOUR` (`0xA0DBD08D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_dashboard_colour`] returns the error instead.
#[doc(alias = "GetVehicleDashboardColour")]
#[doc(alias = "GET_VEHICLE_DASHBOARD_COLOUR")]
#[track_caller]
pub fn get_vehicle_dashboard_colour(vehicle: impl EntityArg, color: i32) -> i32 {
    ok(try_get_vehicle_dashboard_colour(vehicle, color))
}

/// Like [`get_vehicle_dashboard_colour`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleDashboardColour")]
pub fn try_get_vehicle_dashboard_colour(vehicle: impl EntityArg, color: i32) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .out_int(color)
        .invoke(0xA0DBD08D, ResultKind::Void)?;
    Ok(results.int(0))
}

/// `GetVehicleDirtLevel` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFD15C065).
///
/// Native `GET_VEHICLE_DIRT_LEVEL` (`0xFD15C065`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_dirt_level`] returns the error instead.
#[doc(alias = "GetVehicleDirtLevel")]
#[doc(alias = "GET_VEHICLE_DIRT_LEVEL")]
#[track_caller]
pub fn get_vehicle_dirt_level(vehicle: impl EntityArg) -> f32 {
    ok(try_get_vehicle_dirt_level(vehicle))
}

/// Like [`get_vehicle_dirt_level`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleDirtLevel")]
pub fn try_get_vehicle_dirt_level(vehicle: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xFD15C065, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetVehicleDoorLockStatus` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD72CEF2).
///
/// Native `GET_VEHICLE_DOOR_LOCK_STATUS` (`0xD72CEF2`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_door_lock_status`] returns the error instead.
#[doc(alias = "GetVehicleDoorLockStatus")]
#[doc(alias = "GET_VEHICLE_DOOR_LOCK_STATUS")]
#[track_caller]
pub fn get_vehicle_door_lock_status(vehicle: impl EntityArg) -> i32 {
    ok(try_get_vehicle_door_lock_status(vehicle))
}

/// Like [`get_vehicle_door_lock_status`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleDoorLockStatus")]
pub fn try_get_vehicle_door_lock_status(vehicle: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xD72CEF2, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehicleDoorStatus` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x6E35C49C).
///
/// Native `GET_VEHICLE_DOOR_STATUS` (`0x6E35C49C`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_door_status`] returns the error instead.
#[doc(alias = "GetVehicleDoorStatus")]
#[doc(alias = "GET_VEHICLE_DOOR_STATUS")]
#[track_caller]
pub fn get_vehicle_door_status(vehicle: impl EntityArg, door_index: i32) -> i32 {
    ok(try_get_vehicle_door_status(vehicle, door_index))
}

/// Like [`get_vehicle_door_status`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleDoorStatus")]
pub fn try_get_vehicle_door_status(vehicle: impl EntityArg, door_index: i32) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(door_index))
        .invoke(0x6E35C49C, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehicleDoorsLockedForPlayer` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1DC50247).
///
/// Native `GET_VEHICLE_DOORS_LOCKED_FOR_PLAYER` (`0x1DC50247`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_doors_locked_for_player`] returns the error instead.
#[doc(alias = "GetVehicleDoorsLockedForPlayer")]
#[doc(alias = "GET_VEHICLE_DOORS_LOCKED_FOR_PLAYER")]
#[track_caller]
pub fn get_vehicle_doors_locked_for_player(vehicle: impl EntityArg) -> i32 {
    ok(try_get_vehicle_doors_locked_for_player(vehicle))
}

/// Like [`get_vehicle_doors_locked_for_player`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleDoorsLockedForPlayer")]
pub fn try_get_vehicle_doors_locked_for_player(vehicle: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x1DC50247, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehicleEngineHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8880038A).
///
/// Native `GET_VEHICLE_ENGINE_HEALTH` (`0x8880038A`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_engine_health`] returns the error instead.
#[doc(alias = "GetVehicleEngineHealth")]
#[doc(alias = "GET_VEHICLE_ENGINE_HEALTH")]
#[track_caller]
pub fn get_vehicle_engine_health(vehicle: impl EntityArg) -> f32 {
    ok(try_get_vehicle_engine_health(vehicle))
}

/// Like [`get_vehicle_engine_health`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleEngineHealth")]
pub fn try_get_vehicle_engine_health(vehicle: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x8880038A, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetVehicleExtraColours` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x80E4659B).
///
/// Native `GET_VEHICLE_EXTRA_COLOURS` (`0x80E4659B`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_extra_colours`] returns the error instead.
#[doc(alias = "GetVehicleExtraColours")]
#[doc(alias = "GET_VEHICLE_EXTRA_COLOURS")]
#[track_caller]
pub fn get_vehicle_extra_colours(vehicle: impl EntityArg) -> (i32, i32) {
    ok(try_get_vehicle_extra_colours(vehicle))
}

/// Like [`get_vehicle_extra_colours`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleExtraColours")]
pub fn try_get_vehicle_extra_colours(vehicle: impl EntityArg) -> Result<(i32, i32)> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .out_int(0)
        .out_int(0)
        .invoke(0x80E4659B, ResultKind::Void)?;
    Ok((results.int(0), results.int(1)))
}

/// `GetVehicleFlightNozzlePosition` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xAD40AD55).
///
/// Native `GET_VEHICLE_FLIGHT_NOZZLE_POSITION` (`0xAD40AD55`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_flight_nozzle_position`] returns the error instead.
#[doc(alias = "GetVehicleFlightNozzlePosition")]
#[doc(alias = "GET_VEHICLE_FLIGHT_NOZZLE_POSITION")]
#[track_caller]
pub fn get_vehicle_flight_nozzle_position(vehicle: impl EntityArg) -> f32 {
    ok(try_get_vehicle_flight_nozzle_position(vehicle))
}

/// Like [`get_vehicle_flight_nozzle_position`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleFlightNozzlePosition")]
pub fn try_get_vehicle_flight_nozzle_position(vehicle: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xAD40AD55, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetVehicleHandbrake` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x483B013C).
///
/// Native `GET_VEHICLE_HANDBRAKE` (`0x483B013C`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_handbrake`] returns the error instead.
#[doc(alias = "GetVehicleHandbrake")]
#[doc(alias = "GET_VEHICLE_HANDBRAKE")]
#[track_caller]
pub fn get_vehicle_handbrake(vehicle: impl EntityArg) -> bool {
    ok(try_get_vehicle_handbrake(vehicle))
}

/// Like [`get_vehicle_handbrake`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleHandbrake")]
pub fn try_get_vehicle_handbrake(vehicle: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x483B013C, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `GetVehicleHeadlightsColour` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD7147656).
///
/// Native `GET_VEHICLE_HEADLIGHTS_COLOUR` (`0xD7147656`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_headlights_colour`] returns the error instead.
#[doc(alias = "GetVehicleHeadlightsColour")]
#[doc(alias = "GET_VEHICLE_HEADLIGHTS_COLOUR")]
#[track_caller]
pub fn get_vehicle_headlights_colour(vehicle: impl EntityArg) -> i32 {
    ok(try_get_vehicle_headlights_colour(vehicle))
}

/// Like [`get_vehicle_headlights_colour`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleHeadlightsColour")]
pub fn try_get_vehicle_headlights_colour(vehicle: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xD7147656, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehicleHomingLockonState` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFBDE9FD8).
///
/// Native `GET_VEHICLE_HOMING_LOCKON_STATE` (`0xFBDE9FD8`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_homing_lockon_state`] returns the error instead.
#[doc(alias = "GetVehicleHomingLockonState")]
#[doc(alias = "GET_VEHICLE_HOMING_LOCKON_STATE")]
#[track_caller]
pub fn get_vehicle_homing_lockon_state(vehicle: impl EntityArg) -> i32 {
    ok(try_get_vehicle_homing_lockon_state(vehicle))
}

/// Like [`get_vehicle_homing_lockon_state`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleHomingLockonState")]
pub fn try_get_vehicle_homing_lockon_state(vehicle: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xFBDE9FD8, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehicleHornType` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xDEA49773).
///
/// Native `GET_VEHICLE_HORN_TYPE` (`0xDEA49773`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_horn_type`] returns the error instead.
#[doc(alias = "GetVehicleHornType")]
#[doc(alias = "GET_VEHICLE_HORN_TYPE")]
#[track_caller]
pub fn get_vehicle_horn_type(vehicle: impl EntityArg) -> u32 {
    ok(try_get_vehicle_horn_type(vehicle))
}

/// Like [`get_vehicle_horn_type`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleHornType")]
pub fn try_get_vehicle_horn_type(vehicle: impl EntityArg) -> Result<u32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xDEA49773, ResultKind::Int)?;
    Ok(results.int(0) as u32)
}

/// `GetVehicleInteriorColour` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xCCFF3B6E).
///
/// Native `GET_VEHICLE_INTERIOR_COLOUR` (`0xCCFF3B6E`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_interior_colour`] returns the error instead.
#[doc(alias = "GetVehicleInteriorColour")]
#[doc(alias = "GET_VEHICLE_INTERIOR_COLOUR")]
#[track_caller]
pub fn get_vehicle_interior_colour(vehicle: impl EntityArg, color: i32) -> i32 {
    ok(try_get_vehicle_interior_colour(vehicle, color))
}

/// Like [`get_vehicle_interior_colour`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleInteriorColour")]
pub fn try_get_vehicle_interior_colour(vehicle: impl EntityArg, color: i32) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .out_int(color)
        .invoke(0xCCFF3B6E, ResultKind::Void)?;
    Ok(results.int(0))
}

/// `GetVehicleLightsState` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x7C278621).
///
/// Native `GET_VEHICLE_LIGHTS_STATE` (`0x7C278621`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_lights_state`] returns the error instead.
#[doc(alias = "GetVehicleLightsState")]
#[doc(alias = "GET_VEHICLE_LIGHTS_STATE")]
#[track_caller]
pub fn get_vehicle_lights_state(vehicle: impl EntityArg) -> (bool, bool, bool) {
    ok(try_get_vehicle_lights_state(vehicle))
}

/// Like [`get_vehicle_lights_state`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleLightsState")]
pub fn try_get_vehicle_lights_state(vehicle: impl EntityArg) -> Result<(bool, bool, bool)> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .out_int(0)
        .out_int(0)
        .invoke(0x7C278621, ResultKind::Int)?;
    Ok((results.bool(0), results.bool(1), results.bool(2)))
}

/// `GetVehicleLivery` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xEC82A51D).
///
/// Native `GET_VEHICLE_LIVERY` (`0xEC82A51D`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_livery`] returns the error instead.
#[doc(alias = "GetVehicleLivery")]
#[doc(alias = "GET_VEHICLE_LIVERY")]
#[track_caller]
pub fn get_vehicle_livery(vehicle: impl EntityArg) -> i32 {
    ok(try_get_vehicle_livery(vehicle))
}

/// Like [`get_vehicle_livery`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleLivery")]
pub fn try_get_vehicle_livery(vehicle: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xEC82A51D, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehicleLockOnTarget` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x4A557117).
///
/// Native `GET_VEHICLE_LOCK_ON_TARGET` (`0x4A557117`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_lock_on_target`] returns the error instead.
#[doc(alias = "GetVehicleLockOnTarget")]
#[doc(alias = "GET_VEHICLE_LOCK_ON_TARGET")]
#[track_caller]
pub fn get_vehicle_lock_on_target(vehicle: impl EntityArg) -> i32 {
    ok(try_get_vehicle_lock_on_target(vehicle))
}

/// Like [`get_vehicle_lock_on_target`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleLockOnTarget")]
pub fn try_get_vehicle_lock_on_target(vehicle: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x4A557117, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehicleNeonColour` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD9319DCB).
///
/// Native `GET_VEHICLE_NEON_COLOUR` (`0xD9319DCB`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_neon_colour`] returns the error instead.
#[doc(alias = "GetVehicleNeonColour")]
#[doc(alias = "GET_VEHICLE_NEON_COLOUR")]
#[track_caller]
pub fn get_vehicle_neon_colour(vehicle: impl EntityArg) -> (i32, i32, i32) {
    ok(try_get_vehicle_neon_colour(vehicle))
}

/// Like [`get_vehicle_neon_colour`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleNeonColour")]
pub fn try_get_vehicle_neon_colour(vehicle: impl EntityArg) -> Result<(i32, i32, i32)> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .out_int(0)
        .out_int(0)
        .out_int(0)
        .invoke(0xD9319DCB, ResultKind::Void)?;
    Ok((results.int(0), results.int(1), results.int(2)))
}

/// `GetVehicleNeonEnabled` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x684BDBF2).
///
/// Native `GET_VEHICLE_NEON_ENABLED` (`0x684BDBF2`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_neon_enabled`] returns the error instead.
#[doc(alias = "GetVehicleNeonEnabled")]
#[doc(alias = "GET_VEHICLE_NEON_ENABLED")]
#[track_caller]
pub fn get_vehicle_neon_enabled(vehicle: impl EntityArg, neon_index: i32) -> bool {
    ok(try_get_vehicle_neon_enabled(vehicle, neon_index))
}

/// Like [`get_vehicle_neon_enabled`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleNeonEnabled")]
pub fn try_get_vehicle_neon_enabled(vehicle: impl EntityArg, neon_index: i32) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(neon_index))
        .invoke(0x684BDBF2, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `GetVehicleNumberPlateText` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xE8522D58).
///
/// Native `GET_VEHICLE_NUMBER_PLATE_TEXT` (`0xE8522D58`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_number_plate_text`] returns the error instead.
#[doc(alias = "GetVehicleNumberPlateText")]
#[doc(alias = "GET_VEHICLE_NUMBER_PLATE_TEXT")]
#[track_caller]
pub fn get_vehicle_number_plate_text(vehicle: impl EntityArg) -> Option<String> {
    ok(try_get_vehicle_number_plate_text(vehicle))
}

/// Like [`get_vehicle_number_plate_text`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleNumberPlateText")]
pub fn try_get_vehicle_number_plate_text(vehicle: impl EntityArg) -> Result<Option<String>> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xE8522D58, ResultKind::String)?;
    Ok(results.string())
}

/// `GetVehicleNumberPlateTextIndex` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x499747B6).
///
/// Native `GET_VEHICLE_NUMBER_PLATE_TEXT_INDEX` (`0x499747B6`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_number_plate_text_index`] returns the error instead.
#[doc(alias = "GetVehicleNumberPlateTextIndex")]
#[doc(alias = "GET_VEHICLE_NUMBER_PLATE_TEXT_INDEX")]
#[track_caller]
pub fn get_vehicle_number_plate_text_index(vehicle: impl EntityArg) -> i32 {
    ok(try_get_vehicle_number_plate_text_index(vehicle))
}

/// Like [`get_vehicle_number_plate_text_index`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleNumberPlateTextIndex")]
pub fn try_get_vehicle_number_plate_text_index(vehicle: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x499747B6, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehiclePedIsIn` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xAFE92319).
///
/// Native `GET_VEHICLE_PED_IS_IN` (`0xAFE92319`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_ped_is_in`] returns the error instead.
#[doc(alias = "GetVehiclePedIsIn")]
#[doc(alias = "GET_VEHICLE_PED_IS_IN")]
#[track_caller]
pub fn get_vehicle_ped_is_in(ped: impl EntityArg, last_vehicle: bool) -> i32 {
    ok(try_get_vehicle_ped_is_in(ped, last_vehicle))
}

/// Like [`get_vehicle_ped_is_in`], but returns the error instead of panicking.
#[doc(alias = "GetVehiclePedIsIn")]
pub fn try_get_vehicle_ped_is_in(ped: impl EntityArg, last_vehicle: bool) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .bool(last_vehicle)
        .invoke(0xAFE92319, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehiclePetrolTankHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xE41595CE).
///
/// Native `GET_VEHICLE_PETROL_TANK_HEALTH` (`0xE41595CE`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_petrol_tank_health`] returns the error instead.
#[doc(alias = "GetVehiclePetrolTankHealth")]
#[doc(alias = "GET_VEHICLE_PETROL_TANK_HEALTH")]
#[track_caller]
pub fn get_vehicle_petrol_tank_health(vehicle: impl EntityArg) -> f32 {
    ok(try_get_vehicle_petrol_tank_health(vehicle))
}

/// Like [`get_vehicle_petrol_tank_health`], but returns the error instead of panicking.
#[doc(alias = "GetVehiclePetrolTankHealth")]
pub fn try_get_vehicle_petrol_tank_health(vehicle: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xE41595CE, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetVehicleRadioStationIndex` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x57037960).
///
/// Native `GET_VEHICLE_RADIO_STATION_INDEX` (`0x57037960`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_radio_station_index`] returns the error instead.
#[doc(alias = "GetVehicleRadioStationIndex")]
#[doc(alias = "GET_VEHICLE_RADIO_STATION_INDEX")]
#[track_caller]
pub fn get_vehicle_radio_station_index(vehicle: impl EntityArg) -> i32 {
    ok(try_get_vehicle_radio_station_index(vehicle))
}

/// Like [`get_vehicle_radio_station_index`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleRadioStationIndex")]
pub fn try_get_vehicle_radio_station_index(vehicle: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x57037960, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehicleRoofLivery` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x872CF42).
///
/// Native `GET_VEHICLE_ROOF_LIVERY` (`0x872CF42`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_roof_livery`] returns the error instead.
#[doc(alias = "GetVehicleRoofLivery")]
#[doc(alias = "GET_VEHICLE_ROOF_LIVERY")]
#[track_caller]
pub fn get_vehicle_roof_livery(vehicle: impl EntityArg) -> i32 {
    ok(try_get_vehicle_roof_livery(vehicle))
}

/// Like [`get_vehicle_roof_livery`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleRoofLivery")]
pub fn try_get_vehicle_roof_livery(vehicle: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x872CF42, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehicleSteeringAngle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1382FCEA).
///
/// Native `GET_VEHICLE_STEERING_ANGLE` (`0x1382FCEA`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_steering_angle`] returns the error instead.
#[doc(alias = "GetVehicleSteeringAngle")]
#[doc(alias = "GET_VEHICLE_STEERING_ANGLE")]
#[track_caller]
pub fn get_vehicle_steering_angle(vehicle: impl EntityArg) -> f32 {
    ok(try_get_vehicle_steering_angle(vehicle))
}

/// Like [`get_vehicle_steering_angle`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleSteeringAngle")]
pub fn try_get_vehicle_steering_angle(vehicle: impl EntityArg) -> Result<f32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x1382FCEA, ResultKind::Float)?;
    Ok(results.float(0))
}

/// `GetVehicleTotalRepairs` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9963D5F9).
///
/// Native `GET_VEHICLE_TOTAL_REPAIRS` (`0x9963D5F9`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_total_repairs`] returns the error instead.
#[doc(alias = "GetVehicleTotalRepairs")]
#[doc(alias = "GET_VEHICLE_TOTAL_REPAIRS")]
#[track_caller]
pub fn get_vehicle_total_repairs(vehicle: impl EntityArg) -> i32 {
    ok(try_get_vehicle_total_repairs(vehicle))
}

/// Like [`get_vehicle_total_repairs`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleTotalRepairs")]
pub fn try_get_vehicle_total_repairs(vehicle: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x9963D5F9, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehicleType` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA273060E).
///
/// Native `GET_VEHICLE_TYPE` (`0xA273060E`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_type`] returns the error instead.
#[doc(alias = "GetVehicleType")]
#[doc(alias = "GET_VEHICLE_TYPE")]
#[track_caller]
pub fn get_vehicle_type(vehicle: impl EntityArg) -> Option<String> {
    ok(try_get_vehicle_type(vehicle))
}

/// Like [`get_vehicle_type`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleType")]
pub fn try_get_vehicle_type(vehicle: impl EntityArg) -> Result<Option<String>> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xA273060E, ResultKind::String)?;
    Ok(results.string())
}

/// `GetVehicleTyreSmokeColor` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x75280015).
///
/// Native `GET_VEHICLE_TYRE_SMOKE_COLOR` (`0x75280015`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_tyre_smoke_color`] returns the error instead.
#[doc(alias = "GetVehicleTyreSmokeColor")]
#[doc(alias = "GET_VEHICLE_TYRE_SMOKE_COLOR")]
#[track_caller]
pub fn get_vehicle_tyre_smoke_color(vehicle: impl EntityArg) -> (i32, i32, i32) {
    ok(try_get_vehicle_tyre_smoke_color(vehicle))
}

/// Like [`get_vehicle_tyre_smoke_color`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleTyreSmokeColor")]
pub fn try_get_vehicle_tyre_smoke_color(vehicle: impl EntityArg) -> Result<(i32, i32, i32)> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .out_int(0)
        .out_int(0)
        .out_int(0)
        .invoke(0x75280015, ResultKind::Void)?;
    Ok((results.int(0), results.int(1), results.int(2)))
}

/// `GetVehicleWheelType` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xDA58D7AE).
///
/// Native `GET_VEHICLE_WHEEL_TYPE` (`0xDA58D7AE`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_wheel_type`] returns the error instead.
#[doc(alias = "GetVehicleWheelType")]
#[doc(alias = "GET_VEHICLE_WHEEL_TYPE")]
#[track_caller]
pub fn get_vehicle_wheel_type(vehicle: impl EntityArg) -> i32 {
    ok(try_get_vehicle_wheel_type(vehicle))
}

/// Like [`get_vehicle_wheel_type`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleWheelType")]
pub fn try_get_vehicle_wheel_type(vehicle: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xDA58D7AE, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GetVehicleWindowTint` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x13D53892).
///
/// Native `GET_VEHICLE_WINDOW_TINT` (`0x13D53892`). Panics if the native fails, as Lua
/// raises an error; [`try_get_vehicle_window_tint`] returns the error instead.
#[doc(alias = "GetVehicleWindowTint")]
#[doc(alias = "GET_VEHICLE_WINDOW_TINT")]
#[track_caller]
pub fn get_vehicle_window_tint(vehicle: impl EntityArg) -> i32 {
    ok(try_get_vehicle_window_tint(vehicle))
}

/// Like [`get_vehicle_window_tint`], but returns the error instead of panicking.
#[doc(alias = "GetVehicleWindowTint")]
pub fn try_get_vehicle_window_tint(vehicle: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x13D53892, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `GiveWeaponComponentToPed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x3E1E286D).
///
/// Native `GIVE_WEAPON_COMPONENT_TO_PED` (`0x3E1E286D`). Panics if the native fails, as Lua
/// raises an error; [`try_give_weapon_component_to_ped`] returns the error instead.
#[doc(alias = "GiveWeaponComponentToPed")]
#[doc(alias = "GIVE_WEAPON_COMPONENT_TO_PED")]
#[track_caller]
pub fn give_weapon_component_to_ped(ped: impl EntityArg, weapon_hash: impl HashArg, component_hash: impl HashArg) {
    ok(try_give_weapon_component_to_ped(ped, weapon_hash, component_hash))
}

/// Like [`give_weapon_component_to_ped`], but returns the error instead of panicking.
#[doc(alias = "GiveWeaponComponentToPed")]
pub fn try_give_weapon_component_to_ped(ped: impl EntityArg, weapon_hash: impl HashArg, component_hash: impl HashArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(weapon_hash.to_hash() as i32))
        .int(i64::from(component_hash.to_hash() as i32))
        .invoke(0x3E1E286D, ResultKind::Void)?;
    Ok(())
}

/// `GiveWeaponToPed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC4D88A85).
///
/// Native `GIVE_WEAPON_TO_PED` (`0xC4D88A85`). Panics if the native fails, as Lua
/// raises an error; [`try_give_weapon_to_ped`] returns the error instead.
#[doc(alias = "GiveWeaponToPed")]
#[doc(alias = "GIVE_WEAPON_TO_PED")]
#[track_caller]
pub fn give_weapon_to_ped(ped: impl EntityArg, weapon_hash: impl HashArg, ammo_count: i32, is_hidden: bool, b_force_in_hand: bool) {
    ok(try_give_weapon_to_ped(ped, weapon_hash, ammo_count, is_hidden, b_force_in_hand))
}

/// Like [`give_weapon_to_ped`], but returns the error instead of panicking.
#[doc(alias = "GiveWeaponToPed")]
pub fn try_give_weapon_to_ped(ped: impl EntityArg, weapon_hash: impl HashArg, ammo_count: i32, is_hidden: bool, b_force_in_hand: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(weapon_hash.to_hash() as i32))
        .int(i64::from(ammo_count))
        .bool(is_hidden)
        .bool(b_force_in_hand)
        .invoke(0xC4D88A85, ResultKind::Void)?;
    Ok(())
}

/// `HasEntityBeenMarkedAsNoLongerNeeded` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9C9A3BE0).
///
/// Native `HAS_ENTITY_BEEN_MARKED_AS_NO_LONGER_NEEDED` (`0x9C9A3BE0`). Panics if the native fails, as Lua
/// raises an error; [`try_has_entity_been_marked_as_no_longer_needed`] returns the error instead.
#[doc(alias = "HasEntityBeenMarkedAsNoLongerNeeded")]
#[doc(alias = "HAS_ENTITY_BEEN_MARKED_AS_NO_LONGER_NEEDED")]
#[track_caller]
pub fn has_entity_been_marked_as_no_longer_needed(vehicle: impl EntityArg) -> bool {
    ok(try_has_entity_been_marked_as_no_longer_needed(vehicle))
}

/// Like [`has_entity_been_marked_as_no_longer_needed`], but returns the error instead of panicking.
#[doc(alias = "HasEntityBeenMarkedAsNoLongerNeeded")]
pub fn try_has_entity_been_marked_as_no_longer_needed(vehicle: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x9C9A3BE0, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `HasVehicleBeenDamagedByBullets` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB8AF3137).
///
/// Native `HAS_VEHICLE_BEEN_DAMAGED_BY_BULLETS` (`0xB8AF3137`). Panics if the native fails, as Lua
/// raises an error; [`try_has_vehicle_been_damaged_by_bullets`] returns the error instead.
#[doc(alias = "HasVehicleBeenDamagedByBullets")]
#[doc(alias = "HAS_VEHICLE_BEEN_DAMAGED_BY_BULLETS")]
#[track_caller]
pub fn has_vehicle_been_damaged_by_bullets(vehicle: impl EntityArg) -> bool {
    ok(try_has_vehicle_been_damaged_by_bullets(vehicle))
}

/// Like [`has_vehicle_been_damaged_by_bullets`], but returns the error instead of panicking.
#[doc(alias = "HasVehicleBeenDamagedByBullets")]
pub fn try_has_vehicle_been_damaged_by_bullets(vehicle: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xB8AF3137, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `HasVehicleBeenOwnedByPlayer` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xE4E83A5B).
///
/// Native `HAS_VEHICLE_BEEN_OWNED_BY_PLAYER` (`0xE4E83A5B`). Panics if the native fails, as Lua
/// raises an error; [`try_has_vehicle_been_owned_by_player`] returns the error instead.
#[doc(alias = "HasVehicleBeenOwnedByPlayer")]
#[doc(alias = "HAS_VEHICLE_BEEN_OWNED_BY_PLAYER")]
#[track_caller]
pub fn has_vehicle_been_owned_by_player(vehicle: impl EntityArg) -> bool {
    ok(try_has_vehicle_been_owned_by_player(vehicle))
}

/// Like [`has_vehicle_been_owned_by_player`], but returns the error instead of panicking.
#[doc(alias = "HasVehicleBeenOwnedByPlayer")]
pub fn try_has_vehicle_been_owned_by_player(vehicle: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xE4E83A5B, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsAceAllowed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x7EBB9929).
///
/// Native `IS_ACE_ALLOWED` (`0x7EBB9929`). Panics if the native fails, as Lua
/// raises an error; [`try_is_ace_allowed`] returns the error instead.
#[doc(alias = "IsAceAllowed")]
#[doc(alias = "IS_ACE_ALLOWED")]
#[track_caller]
pub fn is_ace_allowed(object: impl StrArg) -> bool {
    ok(try_is_ace_allowed(object))
}

/// Like [`is_ace_allowed`], but returns the error instead of panicking.
#[doc(alias = "IsAceAllowed")]
pub fn try_is_ace_allowed(object: impl StrArg) -> Result<bool> {
    let object = object.to_str_arg();
    let results = NativeCall::new()
        .str_opt(object.as_deref())
        .invoke(0x7EBB9929, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsBoatAnchoredAndFrozen` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD5C39EE6).
///
/// Native `IS_BOAT_ANCHORED_AND_FROZEN` (`0xD5C39EE6`). Panics if the native fails, as Lua
/// raises an error; [`try_is_boat_anchored_and_frozen`] returns the error instead.
#[doc(alias = "IsBoatAnchoredAndFrozen")]
#[doc(alias = "IS_BOAT_ANCHORED_AND_FROZEN")]
#[track_caller]
pub fn is_boat_anchored_and_frozen(vehicle: impl EntityArg) -> bool {
    ok(try_is_boat_anchored_and_frozen(vehicle))
}

/// Like [`is_boat_anchored_and_frozen`], but returns the error instead of panicking.
#[doc(alias = "IsBoatAnchoredAndFrozen")]
pub fn try_is_boat_anchored_and_frozen(vehicle: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xD5C39EE6, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsBoatWrecked` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9049DB44).
///
/// Native `IS_BOAT_WRECKED` (`0x9049DB44`). Panics if the native fails, as Lua
/// raises an error; [`try_is_boat_wrecked`] returns the error instead.
#[doc(alias = "IsBoatWrecked")]
#[doc(alias = "IS_BOAT_WRECKED")]
#[track_caller]
pub fn is_boat_wrecked(vehicle: impl EntityArg) -> bool {
    ok(try_is_boat_wrecked(vehicle))
}

/// Like [`is_boat_wrecked`], but returns the error instead of panicking.
#[doc(alias = "IsBoatWrecked")]
pub fn try_is_boat_wrecked(vehicle: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x9049DB44, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsColshapeCircle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xAAEB581A).
///
/// Native `IS_COLSHAPE_CIRCLE` (`0xAAEB581A`). Panics if the native fails, as Lua
/// raises an error; [`try_is_colshape_circle`] returns the error instead.
#[doc(alias = "IsColshapeCircle")]
#[doc(alias = "IS_COLSHAPE_CIRCLE")]
#[track_caller]
pub fn is_colshape_circle(col_shape_id: i32) -> bool {
    ok(try_is_colshape_circle(col_shape_id))
}

/// Like [`is_colshape_circle`], but returns the error instead of panicking.
#[doc(alias = "IsColshapeCircle")]
pub fn try_is_colshape_circle(col_shape_id: i32) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .invoke(0xAAEB581A, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsColshapeCuboid` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x80A7B8DF).
///
/// Native `IS_COLSHAPE_CUBOID` (`0x80A7B8DF`). Panics if the native fails, as Lua
/// raises an error; [`try_is_colshape_cuboid`] returns the error instead.
#[doc(alias = "IsColshapeCuboid")]
#[doc(alias = "IS_COLSHAPE_CUBOID")]
#[track_caller]
pub fn is_colshape_cuboid(col_shape_id: i32) -> bool {
    ok(try_is_colshape_cuboid(col_shape_id))
}

/// Like [`is_colshape_cuboid`], but returns the error instead of panicking.
#[doc(alias = "IsColshapeCuboid")]
pub fn try_is_colshape_cuboid(col_shape_id: i32) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .invoke(0x80A7B8DF, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsColshapeCylinder` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA9CC9F3D).
///
/// Native `IS_COLSHAPE_CYLINDER` (`0xA9CC9F3D`). Panics if the native fails, as Lua
/// raises an error; [`try_is_colshape_cylinder`] returns the error instead.
#[doc(alias = "IsColshapeCylinder")]
#[doc(alias = "IS_COLSHAPE_CYLINDER")]
#[track_caller]
pub fn is_colshape_cylinder(col_shape_id: i32) -> bool {
    ok(try_is_colshape_cylinder(col_shape_id))
}

/// Like [`is_colshape_cylinder`], but returns the error instead of panicking.
#[doc(alias = "IsColshapeCylinder")]
pub fn try_is_colshape_cylinder(col_shape_id: i32) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .invoke(0xA9CC9F3D, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsColshapeEntityTypeSet` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB5B22C62).
///
/// Native `IS_COLSHAPE_ENTITY_TYPE_SET` (`0xB5B22C62`). Panics if the native fails, as Lua
/// raises an error; [`try_is_colshape_entity_type_set`] returns the error instead.
#[doc(alias = "IsColshapeEntityTypeSet")]
#[doc(alias = "IS_COLSHAPE_ENTITY_TYPE_SET")]
#[track_caller]
pub fn is_colshape_entity_type_set(col_shape_id: i32, entity_type: i32) -> bool {
    ok(try_is_colshape_entity_type_set(col_shape_id, entity_type))
}

/// Like [`is_colshape_entity_type_set`], but returns the error instead of panicking.
#[doc(alias = "IsColshapeEntityTypeSet")]
pub fn try_is_colshape_entity_type_set(col_shape_id: i32, entity_type: i32) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .int(i64::from(entity_type))
        .invoke(0xB5B22C62, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsColshapePolygon` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x91E01B1E).
///
/// Native `IS_COLSHAPE_POLYGON` (`0x91E01B1E`). Panics if the native fails, as Lua
/// raises an error; [`try_is_colshape_polygon`] returns the error instead.
#[doc(alias = "IsColshapePolygon")]
#[doc(alias = "IS_COLSHAPE_POLYGON")]
#[track_caller]
pub fn is_colshape_polygon(col_shape_id: i32) -> bool {
    ok(try_is_colshape_polygon(col_shape_id))
}

/// Like [`is_colshape_polygon`], but returns the error instead of panicking.
#[doc(alias = "IsColshapePolygon")]
pub fn try_is_colshape_polygon(col_shape_id: i32) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .invoke(0x91E01B1E, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsColshapeRectangle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xAE0F25EA).
///
/// Native `IS_COLSHAPE_RECTANGLE` (`0xAE0F25EA`). Panics if the native fails, as Lua
/// raises an error; [`try_is_colshape_rectangle`] returns the error instead.
#[doc(alias = "IsColshapeRectangle")]
#[doc(alias = "IS_COLSHAPE_RECTANGLE")]
#[track_caller]
pub fn is_colshape_rectangle(col_shape_id: i32) -> bool {
    ok(try_is_colshape_rectangle(col_shape_id))
}

/// Like [`is_colshape_rectangle`], but returns the error instead of panicking.
#[doc(alias = "IsColshapeRectangle")]
pub fn try_is_colshape_rectangle(col_shape_id: i32) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .invoke(0xAE0F25EA, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsColshapeSphere` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC53E0758).
///
/// Native `IS_COLSHAPE_SPHERE` (`0xC53E0758`). Panics if the native fails, as Lua
/// raises an error; [`try_is_colshape_sphere`] returns the error instead.
#[doc(alias = "IsColshapeSphere")]
#[doc(alias = "IS_COLSHAPE_SPHERE")]
#[track_caller]
pub fn is_colshape_sphere(col_shape_id: i32) -> bool {
    ok(try_is_colshape_sphere(col_shape_id))
}

/// Like [`is_colshape_sphere`], but returns the error instead of panicking.
#[doc(alias = "IsColshapeSphere")]
pub fn try_is_colshape_sphere(col_shape_id: i32) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .invoke(0xC53E0758, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsDuplicityVersion` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xCF24C52E).
///
/// Native `IS_DUPLICITY_VERSION` (`0xCF24C52E`). Panics if the native fails, as Lua
/// raises an error; [`try_is_duplicity_version`] returns the error instead.
#[doc(alias = "IsDuplicityVersion")]
#[doc(alias = "IS_DUPLICITY_VERSION")]
#[track_caller]
pub fn is_duplicity_version() -> bool {
    ok(try_is_duplicity_version())
}

/// Like [`is_duplicity_version`], but returns the error instead of panicking.
#[doc(alias = "IsDuplicityVersion")]
pub fn try_is_duplicity_version() -> Result<bool> {
    let results = NativeCall::new()
        .invoke(0xCF24C52E, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsEntityPositionFrozen` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xEDBE6ADD).
///
/// Native `IS_ENTITY_POSITION_FROZEN` (`0xEDBE6ADD`). Panics if the native fails, as Lua
/// raises an error; [`try_is_entity_position_frozen`] returns the error instead.
#[doc(alias = "IsEntityPositionFrozen")]
#[doc(alias = "IS_ENTITY_POSITION_FROZEN")]
#[track_caller]
pub fn is_entity_position_frozen(entity: impl EntityArg) -> bool {
    ok(try_is_entity_position_frozen(entity))
}

/// Like [`is_entity_position_frozen`], but returns the error instead of panicking.
#[doc(alias = "IsEntityPositionFrozen")]
pub fn try_is_entity_position_frozen(entity: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0xEDBE6ADD, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsEntityVisible` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x120B4ED5).
///
/// Native `IS_ENTITY_VISIBLE` (`0x120B4ED5`). Panics if the native fails, as Lua
/// raises an error; [`try_is_entity_visible`] returns the error instead.
#[doc(alias = "IsEntityVisible")]
#[doc(alias = "IS_ENTITY_VISIBLE")]
#[track_caller]
pub fn is_entity_visible(entity: impl EntityArg) -> bool {
    ok(try_is_entity_visible(entity))
}

/// Like [`is_entity_visible`], but returns the error instead of panicking.
#[doc(alias = "IsEntityVisible")]
pub fn try_is_entity_visible(entity: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x120B4ED5, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsFlashLightOn` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x76876154).
///
/// Native `IS_FLASH_LIGHT_ON` (`0x76876154`). Panics if the native fails, as Lua
/// raises an error; [`try_is_flash_light_on`] returns the error instead.
#[doc(alias = "IsFlashLightOn")]
#[doc(alias = "IS_FLASH_LIGHT_ON")]
#[track_caller]
pub fn is_flash_light_on(ped: impl EntityArg) -> bool {
    ok(try_is_flash_light_on(ped))
}

/// Like [`is_flash_light_on`], but returns the error instead of panicking.
#[doc(alias = "IsFlashLightOn")]
pub fn try_is_flash_light_on(ped: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x76876154, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsHeliTailBoomBreakable` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x23E46BD7).
///
/// Native `IS_HELI_TAIL_BOOM_BREAKABLE` (`0x23E46BD7`). Panics if the native fails, as Lua
/// raises an error; [`try_is_heli_tail_boom_breakable`] returns the error instead.
#[doc(alias = "IsHeliTailBoomBreakable")]
#[doc(alias = "IS_HELI_TAIL_BOOM_BREAKABLE")]
#[track_caller]
pub fn is_heli_tail_boom_breakable(heli: impl EntityArg) -> bool {
    ok(try_is_heli_tail_boom_breakable(heli))
}

/// Like [`is_heli_tail_boom_breakable`], but returns the error instead of panicking.
#[doc(alias = "IsHeliTailBoomBreakable")]
pub fn try_is_heli_tail_boom_breakable(heli: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0x23E46BD7, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsHeliTailBoomBroken` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x2C59F987).
///
/// Native `IS_HELI_TAIL_BOOM_BROKEN` (`0x2C59F987`). Panics if the native fails, as Lua
/// raises an error; [`try_is_heli_tail_boom_broken`] returns the error instead.
#[doc(alias = "IsHeliTailBoomBroken")]
#[doc(alias = "IS_HELI_TAIL_BOOM_BROKEN")]
#[track_caller]
pub fn is_heli_tail_boom_broken(heli: impl EntityArg) -> bool {
    ok(try_is_heli_tail_boom_broken(heli))
}

/// Like [`is_heli_tail_boom_broken`], but returns the error instead of panicking.
#[doc(alias = "IsHeliTailBoomBroken")]
pub fn try_is_heli_tail_boom_broken(heli: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(heli.to_handle()))
        .invoke(0x2C59F987, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPedAPlayer` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x404794CA).
///
/// Native `IS_PED_A_PLAYER` (`0x404794CA`). Panics if the native fails, as Lua
/// raises an error; [`try_is_ped_a_player`] returns the error instead.
#[doc(alias = "IsPedAPlayer")]
#[doc(alias = "IS_PED_A_PLAYER")]
#[track_caller]
pub fn is_ped_a_player(ped: impl EntityArg) -> bool {
    ok(try_is_ped_a_player(ped))
}

/// Like [`is_ped_a_player`], but returns the error instead of panicking.
#[doc(alias = "IsPedAPlayer")]
pub fn try_is_ped_a_player(ped: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x404794CA, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPedHandcuffed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x25865633).
///
/// Native `IS_PED_HANDCUFFED` (`0x25865633`). Panics if the native fails, as Lua
/// raises an error; [`try_is_ped_handcuffed`] returns the error instead.
#[doc(alias = "IsPedHandcuffed")]
#[doc(alias = "IS_PED_HANDCUFFED")]
#[track_caller]
pub fn is_ped_handcuffed(ped: impl EntityArg) -> bool {
    ok(try_is_ped_handcuffed(ped))
}

/// Like [`is_ped_handcuffed`], but returns the error instead of panicking.
#[doc(alias = "IsPedHandcuffed")]
pub fn try_is_ped_handcuffed(ped: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x25865633, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPedInAnyVehicle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x3B0171EE).
///
/// Native `IS_PED_IN_ANY_VEHICLE` (`0x3B0171EE`). Panics if the native fails, as Lua
/// raises an error; [`try_is_ped_in_any_vehicle`] returns the error instead.
#[doc(alias = "IsPedInAnyVehicle")]
#[doc(alias = "IS_PED_IN_ANY_VEHICLE")]
#[track_caller]
pub fn is_ped_in_any_vehicle(ped: impl EntityArg) -> bool {
    ok(try_is_ped_in_any_vehicle(ped))
}

/// Like [`is_ped_in_any_vehicle`], but returns the error instead of panicking.
#[doc(alias = "IsPedInAnyVehicle")]
pub fn try_is_ped_in_any_vehicle(ped: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x3B0171EE, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPedInVehicle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x7DA6BC83).
///
/// Native `IS_PED_IN_VEHICLE` (`0x7DA6BC83`). Panics if the native fails, as Lua
/// raises an error; [`try_is_ped_in_vehicle`] returns the error instead.
#[doc(alias = "IsPedInVehicle")]
#[doc(alias = "IS_PED_IN_VEHICLE")]
#[track_caller]
pub fn is_ped_in_vehicle(ped: impl EntityArg, vehicle: impl EntityArg) -> bool {
    ok(try_is_ped_in_vehicle(ped, vehicle))
}

/// Like [`is_ped_in_vehicle`], but returns the error instead of panicking.
#[doc(alias = "IsPedInVehicle")]
pub fn try_is_ped_in_vehicle(ped: impl EntityArg, vehicle: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x7DA6BC83, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPedOnMount` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x43103006).
///
/// Native `IS_PED_ON_MOUNT` (`0x43103006`). Panics if the native fails, as Lua
/// raises an error; [`try_is_ped_on_mount`] returns the error instead.
#[doc(alias = "IsPedOnMount")]
#[doc(alias = "IS_PED_ON_MOUNT")]
#[track_caller]
pub fn is_ped_on_mount(ped: impl EntityArg) -> bool {
    ok(try_is_ped_on_mount(ped))
}

/// Like [`is_ped_on_mount`], but returns the error instead of panicking.
#[doc(alias = "IsPedOnMount")]
pub fn try_is_ped_on_mount(ped: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x43103006, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPedRagdoll` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC833BBE1).
///
/// Native `IS_PED_RAGDOLL` (`0xC833BBE1`). Panics if the native fails, as Lua
/// raises an error; [`try_is_ped_ragdoll`] returns the error instead.
#[doc(alias = "IsPedRagdoll")]
#[doc(alias = "IS_PED_RAGDOLL")]
#[track_caller]
pub fn is_ped_ragdoll(ped: impl EntityArg) -> bool {
    ok(try_is_ped_ragdoll(ped))
}

/// Like [`is_ped_ragdoll`], but returns the error instead of panicking.
#[doc(alias = "IsPedRagdoll")]
pub fn try_is_ped_ragdoll(ped: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0xC833BBE1, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPedStrafing` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xEFEED13C).
///
/// Native `IS_PED_STRAFING` (`0xEFEED13C`). Panics if the native fails, as Lua
/// raises an error; [`try_is_ped_strafing`] returns the error instead.
#[doc(alias = "IsPedStrafing")]
#[doc(alias = "IS_PED_STRAFING")]
#[track_caller]
pub fn is_ped_strafing(ped: impl EntityArg) -> bool {
    ok(try_is_ped_strafing(ped))
}

/// Like [`is_ped_strafing`], but returns the error instead of panicking.
#[doc(alias = "IsPedStrafing")]
pub fn try_is_ped_strafing(ped: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0xEFEED13C, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPedUsingActionMode` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x5AE7EDA2).
///
/// Native `IS_PED_USING_ACTION_MODE` (`0x5AE7EDA2`). Panics if the native fails, as Lua
/// raises an error; [`try_is_ped_using_action_mode`] returns the error instead.
#[doc(alias = "IsPedUsingActionMode")]
#[doc(alias = "IS_PED_USING_ACTION_MODE")]
#[track_caller]
pub fn is_ped_using_action_mode(ped: impl EntityArg) -> bool {
    ok(try_is_ped_using_action_mode(ped))
}

/// Like [`is_ped_using_action_mode`], but returns the error instead of panicking.
#[doc(alias = "IsPedUsingActionMode")]
pub fn try_is_ped_using_action_mode(ped: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0x5AE7EDA2, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPlayerAceAllowed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xDEDAE23D).
///
/// Native `IS_PLAYER_ACE_ALLOWED` (`0xDEDAE23D`). Panics if the native fails, as Lua
/// raises an error; [`try_is_player_ace_allowed`] returns the error instead.
#[doc(alias = "IsPlayerAceAllowed")]
#[doc(alias = "IS_PLAYER_ACE_ALLOWED")]
#[track_caller]
pub fn is_player_ace_allowed(player_src: impl StrArg, object: impl StrArg) -> bool {
    ok(try_is_player_ace_allowed(player_src, object))
}

/// Like [`is_player_ace_allowed`], but returns the error instead of panicking.
#[doc(alias = "IsPlayerAceAllowed")]
pub fn try_is_player_ace_allowed(player_src: impl StrArg, object: impl StrArg) -> Result<bool> {
    let player_src = player_src.to_str_arg();
    let object = object.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .str_opt(object.as_deref())
        .invoke(0xDEDAE23D, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPlayerCommerceInfoLoaded` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xBEFE93F4).
///
/// Native `IS_PLAYER_COMMERCE_INFO_LOADED` (`0xBEFE93F4`). Panics if the native fails, as Lua
/// raises an error; [`try_is_player_commerce_info_loaded`] returns the error instead.
#[doc(alias = "IsPlayerCommerceInfoLoaded")]
#[doc(alias = "IS_PLAYER_COMMERCE_INFO_LOADED")]
#[track_caller]
pub fn is_player_commerce_info_loaded(player_src: impl StrArg) -> bool {
    ok(try_is_player_commerce_info_loaded(player_src))
}

/// Like [`is_player_commerce_info_loaded`], but returns the error instead of panicking.
#[doc(alias = "IsPlayerCommerceInfoLoaded")]
pub fn try_is_player_commerce_info_loaded(player_src: impl StrArg) -> Result<bool> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0xBEFE93F4, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPlayerCommerceInfoLoadedExt` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1D14F4FE).
///
/// Native `IS_PLAYER_COMMERCE_INFO_LOADED_EXT` (`0x1D14F4FE`). Panics if the native fails, as Lua
/// raises an error; [`try_is_player_commerce_info_loaded_ext`] returns the error instead.
#[doc(alias = "IsPlayerCommerceInfoLoadedExt")]
#[doc(alias = "IS_PLAYER_COMMERCE_INFO_LOADED_EXT")]
#[track_caller]
pub fn is_player_commerce_info_loaded_ext(player_src: impl StrArg) -> bool {
    ok(try_is_player_commerce_info_loaded_ext(player_src))
}

/// Like [`is_player_commerce_info_loaded_ext`], but returns the error instead of panicking.
#[doc(alias = "IsPlayerCommerceInfoLoadedExt")]
pub fn try_is_player_commerce_info_loaded_ext(player_src: impl StrArg) -> Result<bool> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x1D14F4FE, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPlayerEvadingWantedLevel` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x89A3881A).
///
/// Native `IS_PLAYER_EVADING_WANTED_LEVEL` (`0x89A3881A`). Panics if the native fails, as Lua
/// raises an error; [`try_is_player_evading_wanted_level`] returns the error instead.
#[doc(alias = "IsPlayerEvadingWantedLevel")]
#[doc(alias = "IS_PLAYER_EVADING_WANTED_LEVEL")]
#[track_caller]
pub fn is_player_evading_wanted_level(player_src: impl StrArg) -> bool {
    ok(try_is_player_evading_wanted_level(player_src))
}

/// Like [`is_player_evading_wanted_level`], but returns the error instead of panicking.
#[doc(alias = "IsPlayerEvadingWantedLevel")]
pub fn try_is_player_evading_wanted_level(player_src: impl StrArg) -> Result<bool> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x89A3881A, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPlayerInFreeCamMode` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1F14F2AC).
///
/// Native `IS_PLAYER_IN_FREE_CAM_MODE` (`0x1F14F2AC`). Panics if the native fails, as Lua
/// raises an error; [`try_is_player_in_free_cam_mode`] returns the error instead.
#[doc(alias = "IsPlayerInFreeCamMode")]
#[doc(alias = "IS_PLAYER_IN_FREE_CAM_MODE")]
#[track_caller]
pub fn is_player_in_free_cam_mode(player_src: impl StrArg) -> bool {
    ok(try_is_player_in_free_cam_mode(player_src))
}

/// Like [`is_player_in_free_cam_mode`], but returns the error instead of panicking.
#[doc(alias = "IsPlayerInFreeCamMode")]
pub fn try_is_player_in_free_cam_mode(player_src: impl StrArg) -> Result<bool> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x1F14F2AC, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPlayerUsingSuperJump` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC7D2C20C).
///
/// Native `IS_PLAYER_USING_SUPER_JUMP` (`0xC7D2C20C`). Panics if the native fails, as Lua
/// raises an error; [`try_is_player_using_super_jump`] returns the error instead.
#[doc(alias = "IsPlayerUsingSuperJump")]
#[doc(alias = "IS_PLAYER_USING_SUPER_JUMP")]
#[track_caller]
pub fn is_player_using_super_jump(player_src: impl StrArg) -> bool {
    ok(try_is_player_using_super_jump(player_src))
}

/// Like [`is_player_using_super_jump`], but returns the error instead of panicking.
#[doc(alias = "IsPlayerUsingSuperJump")]
pub fn try_is_player_using_super_jump(player_src: impl StrArg) -> Result<bool> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0xC7D2C20C, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPointInsideColshape` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x324DCFA6).
///
/// Native `IS_POINT_INSIDE_COLSHAPE` (`0x324DCFA6`). Panics if the native fails, as Lua
/// raises an error; [`try_is_point_inside_colshape`] returns the error instead.
#[doc(alias = "IsPointInsideColshape")]
#[doc(alias = "IS_POINT_INSIDE_COLSHAPE")]
#[track_caller]
pub fn is_point_inside_colshape(col_shape_id: i32, x: f32, y: f32, z: f32) -> bool {
    ok(try_is_point_inside_colshape(col_shape_id, x, y, z))
}

/// Like [`is_point_inside_colshape`], but returns the error instead of panicking.
#[doc(alias = "IsPointInsideColshape")]
pub fn try_is_point_inside_colshape(col_shape_id: i32, x: f32, y: f32, z: f32) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(col_shape_id))
        .float(x)
        .float(y)
        .float(z)
        .invoke(0x324DCFA6, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsPrincipalAceAllowed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x37CF52CE).
///
/// Native `IS_PRINCIPAL_ACE_ALLOWED` (`0x37CF52CE`). Panics if the native fails, as Lua
/// raises an error; [`try_is_principal_ace_allowed`] returns the error instead.
#[doc(alias = "IsPrincipalAceAllowed")]
#[doc(alias = "IS_PRINCIPAL_ACE_ALLOWED")]
#[track_caller]
pub fn is_principal_ace_allowed(principal: impl StrArg, object: impl StrArg) -> bool {
    ok(try_is_principal_ace_allowed(principal, object))
}

/// Like [`is_principal_ace_allowed`], but returns the error instead of panicking.
#[doc(alias = "IsPrincipalAceAllowed")]
pub fn try_is_principal_ace_allowed(principal: impl StrArg, object: impl StrArg) -> Result<bool> {
    let principal = principal.to_str_arg();
    let object = object.to_str_arg();
    let results = NativeCall::new()
        .str_opt(principal.as_deref())
        .str_opt(object.as_deref())
        .invoke(0x37CF52CE, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsTrainCaboose` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFA9336E5).
///
/// Native `IS_TRAIN_CABOOSE` (`0xFA9336E5`). Panics if the native fails, as Lua
/// raises an error; [`try_is_train_caboose`] returns the error instead.
#[doc(alias = "IsTrainCaboose")]
#[doc(alias = "IS_TRAIN_CABOOSE")]
#[track_caller]
pub fn is_train_caboose(train: impl EntityArg) -> bool {
    ok(try_is_train_caboose(train))
}

/// Like [`is_train_caboose`], but returns the error instead of panicking.
#[doc(alias = "IsTrainCaboose")]
pub fn try_is_train_caboose(train: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(train.to_handle()))
        .invoke(0xFA9336E5, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsVehicleEngineStarting` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xBB340D04).
///
/// Native `IS_VEHICLE_ENGINE_STARTING` (`0xBB340D04`). Panics if the native fails, as Lua
/// raises an error; [`try_is_vehicle_engine_starting`] returns the error instead.
#[doc(alias = "IsVehicleEngineStarting")]
#[doc(alias = "IS_VEHICLE_ENGINE_STARTING")]
#[track_caller]
pub fn is_vehicle_engine_starting(vehicle: impl EntityArg) -> bool {
    ok(try_is_vehicle_engine_starting(vehicle))
}

/// Like [`is_vehicle_engine_starting`], but returns the error instead of panicking.
#[doc(alias = "IsVehicleEngineStarting")]
pub fn try_is_vehicle_engine_starting(vehicle: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xBB340D04, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsVehicleExtraTurnedOn` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x42098B5).
///
/// Native `IS_VEHICLE_EXTRA_TURNED_ON` (`0x42098B5`). Panics if the native fails, as Lua
/// raises an error; [`try_is_vehicle_extra_turned_on`] returns the error instead.
#[doc(alias = "IsVehicleExtraTurnedOn")]
#[doc(alias = "IS_VEHICLE_EXTRA_TURNED_ON")]
#[track_caller]
pub fn is_vehicle_extra_turned_on(vehicle: impl EntityArg, extra_id: i32) -> bool {
    ok(try_is_vehicle_extra_turned_on(vehicle, extra_id))
}

/// Like [`is_vehicle_extra_turned_on`], but returns the error instead of panicking.
#[doc(alias = "IsVehicleExtraTurnedOn")]
pub fn try_is_vehicle_extra_turned_on(vehicle: impl EntityArg, extra_id: i32) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(extra_id))
        .invoke(0x42098B5, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsVehicleSirenOn` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x25EB5873).
///
/// Native `IS_VEHICLE_SIREN_ON` (`0x25EB5873`). Panics if the native fails, as Lua
/// raises an error; [`try_is_vehicle_siren_on`] returns the error instead.
#[doc(alias = "IsVehicleSirenOn")]
#[doc(alias = "IS_VEHICLE_SIREN_ON")]
#[track_caller]
pub fn is_vehicle_siren_on(vehicle: impl EntityArg) -> bool {
    ok(try_is_vehicle_siren_on(vehicle))
}

/// Like [`is_vehicle_siren_on`], but returns the error instead of panicking.
#[doc(alias = "IsVehicleSirenOn")]
pub fn try_is_vehicle_siren_on(vehicle: impl EntityArg) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0x25EB5873, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsVehicleTyreBurst` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x48C80210).
///
/// Native `IS_VEHICLE_TYRE_BURST` (`0x48C80210`). Panics if the native fails, as Lua
/// raises an error; [`try_is_vehicle_tyre_burst`] returns the error instead.
#[doc(alias = "IsVehicleTyreBurst")]
#[doc(alias = "IS_VEHICLE_TYRE_BURST")]
#[track_caller]
pub fn is_vehicle_tyre_burst(vehicle: impl EntityArg, wheel_id: i32, completely: bool) -> bool {
    ok(try_is_vehicle_tyre_burst(vehicle, wheel_id, completely))
}

/// Like [`is_vehicle_tyre_burst`], but returns the error instead of panicking.
#[doc(alias = "IsVehicleTyreBurst")]
pub fn try_is_vehicle_tyre_burst(vehicle: impl EntityArg, wheel_id: i32, completely: bool) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(wheel_id))
        .bool(completely)
        .invoke(0x48C80210, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `IsVehicleWindowIntact` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xAC4EF23D).
///
/// Native `IS_VEHICLE_WINDOW_INTACT` (`0xAC4EF23D`). Panics if the native fails, as Lua
/// raises an error; [`try_is_vehicle_window_intact`] returns the error instead.
#[doc(alias = "IsVehicleWindowIntact")]
#[doc(alias = "IS_VEHICLE_WINDOW_INTACT")]
#[track_caller]
pub fn is_vehicle_window_intact(vehicle: impl EntityArg, window_index: i32) -> bool {
    ok(try_is_vehicle_window_intact(vehicle, window_index))
}

/// Like [`is_vehicle_window_intact`], but returns the error instead of panicking.
#[doc(alias = "IsVehicleWindowIntact")]
pub fn try_is_vehicle_window_intact(vehicle: impl EntityArg, window_index: i32) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(window_index))
        .invoke(0xAC4EF23D, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `LoadPlayerCommerceData` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA8F63EAB).
///
/// Native `LOAD_PLAYER_COMMERCE_DATA` (`0xA8F63EAB`). Panics if the native fails, as Lua
/// raises an error; [`try_load_player_commerce_data`] returns the error instead.
#[doc(alias = "LoadPlayerCommerceData")]
#[doc(alias = "LOAD_PLAYER_COMMERCE_DATA")]
#[track_caller]
pub fn load_player_commerce_data(player_src: impl StrArg) {
    ok(try_load_player_commerce_data(player_src))
}

/// Like [`load_player_commerce_data`], but returns the error instead of panicking.
#[doc(alias = "LoadPlayerCommerceData")]
pub fn try_load_player_commerce_data(player_src: impl StrArg) -> Result<()> {
    let player_src = player_src.to_str_arg();
    NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0xA8F63EAB, ResultKind::Void)?;
    Ok(())
}

/// `LoadPlayerCommerceDataExt` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x7995539E).
///
/// Native `LOAD_PLAYER_COMMERCE_DATA_EXT` (`0x7995539E`). Panics if the native fails, as Lua
/// raises an error; [`try_load_player_commerce_data_ext`] returns the error instead.
#[doc(alias = "LoadPlayerCommerceDataExt")]
#[doc(alias = "LOAD_PLAYER_COMMERCE_DATA_EXT")]
#[track_caller]
pub fn load_player_commerce_data_ext(player_src: impl StrArg) {
    ok(try_load_player_commerce_data_ext(player_src))
}

/// Like [`load_player_commerce_data_ext`], but returns the error instead of panicking.
#[doc(alias = "LoadPlayerCommerceDataExt")]
pub fn try_load_player_commerce_data_ext(player_src: impl StrArg) -> Result<()> {
    let player_src = player_src.to_str_arg();
    NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0x7995539E, ResultKind::Void)?;
    Ok(())
}

/// `LoadResourceFile` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x76A9EE1F).
///
/// Native `LOAD_RESOURCE_FILE` (`0x76A9EE1F`). Panics if the native fails, as Lua
/// raises an error; [`try_load_resource_file`] returns the error instead.
#[doc(alias = "LoadResourceFile")]
#[doc(alias = "LOAD_RESOURCE_FILE")]
#[track_caller]
pub fn load_resource_file(resource_name: impl StrArg, file_name: impl StrArg) -> Option<String> {
    ok(try_load_resource_file(resource_name, file_name))
}

/// Like [`load_resource_file`], but returns the error instead of panicking.
#[doc(alias = "LoadResourceFile")]
pub fn try_load_resource_file(resource_name: impl StrArg, file_name: impl StrArg) -> Result<Option<String>> {
    let resource_name = resource_name.to_str_arg();
    let file_name = file_name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(resource_name.as_deref())
        .str_opt(file_name.as_deref())
        .invoke(0x76A9EE1F, ResultKind::String)?;
    Ok(results.string())
}

/// `MumbleCreateChannel` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x262663C5).
///
/// Native `MUMBLE_CREATE_CHANNEL` (`0x262663C5`). Panics if the native fails, as Lua
/// raises an error; [`try_mumble_create_channel`] returns the error instead.
#[doc(alias = "MumbleCreateChannel")]
#[doc(alias = "MUMBLE_CREATE_CHANNEL")]
#[track_caller]
pub fn mumble_create_channel(id: i32) {
    ok(try_mumble_create_channel(id))
}

/// Like [`mumble_create_channel`], but returns the error instead of panicking.
#[doc(alias = "MumbleCreateChannel")]
pub fn try_mumble_create_channel(id: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(id))
        .invoke(0x262663C5, ResultKind::Void)?;
    Ok(())
}

/// `MumbleIsPlayerMuted` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1D5D50C2).
///
/// Native `MUMBLE_IS_PLAYER_MUTED` (`0x1D5D50C2`). Panics if the native fails, as Lua
/// raises an error; [`try_mumble_is_player_muted`] returns the error instead.
#[doc(alias = "MumbleIsPlayerMuted")]
#[doc(alias = "MUMBLE_IS_PLAYER_MUTED")]
#[track_caller]
pub fn mumble_is_player_muted(player_src: i32) -> bool {
    ok(try_mumble_is_player_muted(player_src))
}

/// Like [`mumble_is_player_muted`], but returns the error instead of panicking.
#[doc(alias = "MumbleIsPlayerMuted")]
pub fn try_mumble_is_player_muted(player_src: i32) -> Result<bool> {
    let results = NativeCall::new()
        .int(i64::from(player_src))
        .invoke(0x1D5D50C2, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `MumbleSetPlayerMuted` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xCC6C2EB1).
///
/// Native `MUMBLE_SET_PLAYER_MUTED` (`0xCC6C2EB1`). Panics if the native fails, as Lua
/// raises an error; [`try_mumble_set_player_muted`] returns the error instead.
#[doc(alias = "MumbleSetPlayerMuted")]
#[doc(alias = "MUMBLE_SET_PLAYER_MUTED")]
#[track_caller]
pub fn mumble_set_player_muted(player_src: i32, toggle: bool) {
    ok(try_mumble_set_player_muted(player_src, toggle))
}

/// Like [`mumble_set_player_muted`], but returns the error instead of panicking.
#[doc(alias = "MumbleSetPlayerMuted")]
pub fn try_mumble_set_player_muted(player_src: i32, toggle: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(player_src))
        .bool(toggle)
        .invoke(0xCC6C2EB1, ResultKind::Void)?;
    Ok(())
}

/// `NetworkGetEntityFromNetworkId` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x5B912C3F).
///
/// Native `NETWORK_GET_ENTITY_FROM_NETWORK_ID` (`0x5B912C3F`). Panics if the native fails, as Lua
/// raises an error; [`try_network_get_entity_from_network_id`] returns the error instead.
#[doc(alias = "NetworkGetEntityFromNetworkId")]
#[doc(alias = "NETWORK_GET_ENTITY_FROM_NETWORK_ID")]
#[track_caller]
pub fn network_get_entity_from_network_id(net_id: i32) -> i32 {
    ok(try_network_get_entity_from_network_id(net_id))
}

/// Like [`network_get_entity_from_network_id`], but returns the error instead of panicking.
#[doc(alias = "NetworkGetEntityFromNetworkId")]
pub fn try_network_get_entity_from_network_id(net_id: i32) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(net_id))
        .invoke(0x5B912C3F, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `NetworkGetEntityOwner` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x526FEE31).
///
/// Native `NETWORK_GET_ENTITY_OWNER` (`0x526FEE31`). Panics if the native fails, as Lua
/// raises an error; [`try_network_get_entity_owner`] returns the error instead.
#[doc(alias = "NetworkGetEntityOwner")]
#[doc(alias = "NETWORK_GET_ENTITY_OWNER")]
#[track_caller]
pub fn network_get_entity_owner(entity: impl EntityArg) -> i32 {
    ok(try_network_get_entity_owner(entity))
}

/// Like [`network_get_entity_owner`], but returns the error instead of panicking.
#[doc(alias = "NetworkGetEntityOwner")]
pub fn try_network_get_entity_owner(entity: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x526FEE31, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `NetworkGetFirstEntityOwner` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1E546224).
///
/// Native `NETWORK_GET_FIRST_ENTITY_OWNER` (`0x1E546224`). Panics if the native fails, as Lua
/// raises an error; [`try_network_get_first_entity_owner`] returns the error instead.
#[doc(alias = "NetworkGetFirstEntityOwner")]
#[doc(alias = "NETWORK_GET_FIRST_ENTITY_OWNER")]
#[track_caller]
pub fn network_get_first_entity_owner(entity: impl EntityArg) -> i32 {
    ok(try_network_get_first_entity_owner(entity))
}

/// Like [`network_get_first_entity_owner`], but returns the error instead of panicking.
#[doc(alias = "NetworkGetFirstEntityOwner")]
pub fn try_network_get_first_entity_owner(entity: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x1E546224, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `NetworkGetNetworkIdFromEntity` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9E35DAB6).
///
/// Native `NETWORK_GET_NETWORK_ID_FROM_ENTITY` (`0x9E35DAB6`). Panics if the native fails, as Lua
/// raises an error; [`try_network_get_network_id_from_entity`] returns the error instead.
#[doc(alias = "NetworkGetNetworkIdFromEntity")]
#[doc(alias = "NETWORK_GET_NETWORK_ID_FROM_ENTITY")]
#[track_caller]
pub fn network_get_network_id_from_entity(entity: impl EntityArg) -> i32 {
    ok(try_network_get_network_id_from_entity(entity))
}

/// Like [`network_get_network_id_from_entity`], but returns the error instead of panicking.
#[doc(alias = "NetworkGetNetworkIdFromEntity")]
pub fn try_network_get_network_id_from_entity(entity: impl EntityArg) -> Result<i32> {
    let results = NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .invoke(0x9E35DAB6, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `NetworkGetVoiceProximityOverrideForPlayer` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFFEEF513).
///
/// Native `NETWORK_GET_VOICE_PROXIMITY_OVERRIDE_FOR_PLAYER` (`0xFFEEF513`). Panics if the native fails, as Lua
/// raises an error; [`try_network_get_voice_proximity_override_for_player`] returns the error instead.
#[doc(alias = "NetworkGetVoiceProximityOverrideForPlayer")]
#[doc(alias = "NETWORK_GET_VOICE_PROXIMITY_OVERRIDE_FOR_PLAYER")]
#[track_caller]
pub fn network_get_voice_proximity_override_for_player(player_src: impl StrArg) -> Vector3 {
    ok(try_network_get_voice_proximity_override_for_player(player_src))
}

/// Like [`network_get_voice_proximity_override_for_player`], but returns the error instead of panicking.
#[doc(alias = "NetworkGetVoiceProximityOverrideForPlayer")]
pub fn try_network_get_voice_proximity_override_for_player(player_src: impl StrArg) -> Result<Vector3> {
    let player_src = player_src.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .invoke(0xFFEEF513, ResultKind::Vector3)?;
    Ok(results.vector3(0))
}

/// `PerformHttpRequestInternal` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8E8CC653).
///
/// Native `PERFORM_HTTP_REQUEST_INTERNAL` (`0x8E8CC653`). Panics if the native fails, as Lua
/// raises an error; [`try_perform_http_request_internal`] returns the error instead.
#[doc(alias = "PerformHttpRequestInternal")]
#[doc(alias = "PERFORM_HTTP_REQUEST_INTERNAL")]
#[track_caller]
pub fn perform_http_request_internal(request_data: impl AsRef<[u8]>) -> i32 {
    ok(try_perform_http_request_internal(request_data))
}

/// Like [`perform_http_request_internal`], but returns the error instead of panicking.
#[doc(alias = "PerformHttpRequestInternal")]
pub fn try_perform_http_request_internal(request_data: impl AsRef<[u8]>) -> Result<i32> {
    let request_data = request_data.as_ref();
    let results = NativeCall::new()
        .bytes(request_data)
        .int(request_data.len() as i64)
        .invoke(0x8E8CC653, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `PerformHttpRequestInternalEx` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x6B171E87).
///
/// Native `PERFORM_HTTP_REQUEST_INTERNAL_EX` (`0x6B171E87`). Panics if the native fails, as Lua
/// raises an error; [`try_perform_http_request_internal_ex`] returns the error instead.
#[doc(alias = "PerformHttpRequestInternalEx")]
#[doc(alias = "PERFORM_HTTP_REQUEST_INTERNAL_EX")]
#[track_caller]
pub fn perform_http_request_internal_ex(request_data: &(impl Serialize + ?Sized)) -> i32 {
    ok(try_perform_http_request_internal_ex(request_data))
}

/// Like [`perform_http_request_internal_ex`], but returns the error instead of panicking.
#[doc(alias = "PerformHttpRequestInternalEx")]
pub fn try_perform_http_request_internal_ex(request_data: &(impl Serialize + ?Sized)) -> Result<i32> {
    let request_data = msgpack::pack(request_data)?;
    let results = NativeCall::new()
        .bytes(&request_data)
        .int(request_data.len() as i64)
        .invoke(0x6B171E87, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `PrintStructuredTrace` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x90892DED).
///
/// Native `PRINT_STRUCTURED_TRACE` (`0x90892DED`). Panics if the native fails, as Lua
/// raises an error; [`try_print_structured_trace`] returns the error instead.
#[doc(alias = "PrintStructuredTrace")]
#[doc(alias = "PRINT_STRUCTURED_TRACE")]
#[track_caller]
pub fn print_structured_trace(json_string: impl StrArg) {
    ok(try_print_structured_trace(json_string))
}

/// Like [`print_structured_trace`], but returns the error instead of panicking.
#[doc(alias = "PrintStructuredTrace")]
pub fn try_print_structured_trace(json_string: impl StrArg) -> Result<()> {
    let json_string = json_string.to_str_arg();
    NativeCall::new()
        .str_opt(json_string.as_deref())
        .invoke(0x90892DED, ResultKind::Void)?;
    Ok(())
}

/// `ProfilerEnterScope` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC795A4A9).
///
/// Native `PROFILER_ENTER_SCOPE` (`0xC795A4A9`). Panics if the native fails, as Lua
/// raises an error; [`try_profiler_enter_scope`] returns the error instead.
#[doc(alias = "ProfilerEnterScope")]
#[doc(alias = "PROFILER_ENTER_SCOPE")]
#[track_caller]
pub fn profiler_enter_scope(scope_name: impl StrArg) {
    ok(try_profiler_enter_scope(scope_name))
}

/// Like [`profiler_enter_scope`], but returns the error instead of panicking.
#[doc(alias = "ProfilerEnterScope")]
pub fn try_profiler_enter_scope(scope_name: impl StrArg) -> Result<()> {
    let scope_name = scope_name.to_str_arg();
    NativeCall::new()
        .str_opt(scope_name.as_deref())
        .invoke(0xC795A4A9, ResultKind::Void)?;
    Ok(())
}

/// `ProfilerExitScope` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB39CA35C).
///
/// Native `PROFILER_EXIT_SCOPE` (`0xB39CA35C`). Panics if the native fails, as Lua
/// raises an error; [`try_profiler_exit_scope`] returns the error instead.
#[doc(alias = "ProfilerExitScope")]
#[doc(alias = "PROFILER_EXIT_SCOPE")]
#[track_caller]
pub fn profiler_exit_scope() {
    ok(try_profiler_exit_scope())
}

/// Like [`profiler_exit_scope`], but returns the error instead of panicking.
#[doc(alias = "ProfilerExitScope")]
pub fn try_profiler_exit_scope() -> Result<()> {
    NativeCall::new()
        .invoke(0xB39CA35C, ResultKind::Void)?;
    Ok(())
}

/// `ProfilerIsRecording` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xF8B7D7BB).
///
/// Native `PROFILER_IS_RECORDING` (`0xF8B7D7BB`). Panics if the native fails, as Lua
/// raises an error; [`try_profiler_is_recording`] returns the error instead.
#[doc(alias = "ProfilerIsRecording")]
#[doc(alias = "PROFILER_IS_RECORDING")]
#[track_caller]
pub fn profiler_is_recording() -> bool {
    ok(try_profiler_is_recording())
}

/// Like [`profiler_is_recording`], but returns the error instead of panicking.
#[doc(alias = "ProfilerIsRecording")]
pub fn try_profiler_is_recording() -> Result<bool> {
    let results = NativeCall::new()
        .invoke(0xF8B7D7BB, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `RegisterCommand` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x5FA79B0F).
///
/// Native `REGISTER_COMMAND` (`0x5FA79B0F`). Panics if the native fails, as Lua
/// raises an error; [`try_register_command`] returns the error instead.
#[doc(alias = "RegisterCommand")]
#[doc(alias = "REGISTER_COMMAND")]
#[track_caller]
pub fn register_command(command_name: impl StrArg, handler: impl FuncArg, restricted: bool) {
    ok(try_register_command(command_name, handler, restricted))
}

/// Like [`register_command`], but returns the error instead of panicking.
#[doc(alias = "RegisterCommand")]
pub fn try_register_command(command_name: impl StrArg, handler: impl FuncArg, restricted: bool) -> Result<()> {
    let command_name = command_name.to_str_arg();
    let handler = handler.to_ref_string();
    NativeCall::new()
        .str_opt(command_name.as_deref())
        .str(&handler)
        .bool(restricted)
        .invoke(0x5FA79B0F, ResultKind::Void)?;
    Ok(())
}

/// `RegisterConsoleListener` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x281B5448).
///
/// Native `REGISTER_CONSOLE_LISTENER` (`0x281B5448`). Panics if the native fails, as Lua
/// raises an error; [`try_register_console_listener`] returns the error instead.
#[doc(alias = "RegisterConsoleListener")]
#[doc(alias = "REGISTER_CONSOLE_LISTENER")]
#[track_caller]
pub fn register_console_listener(listener: impl FuncArg) {
    ok(try_register_console_listener(listener))
}

/// Like [`register_console_listener`], but returns the error instead of panicking.
#[doc(alias = "RegisterConsoleListener")]
pub fn try_register_console_listener(listener: impl FuncArg) -> Result<()> {
    let listener = listener.to_ref_string();
    NativeCall::new()
        .str(&listener)
        .invoke(0x281B5448, ResultKind::Void)?;
    Ok(())
}

/// `RegisterResourceAsEventHandler` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD233A168).
///
/// Native `REGISTER_RESOURCE_AS_EVENT_HANDLER` (`0xD233A168`). Panics if the native fails, as Lua
/// raises an error; [`try_register_resource_as_event_handler`] returns the error instead.
#[doc(alias = "RegisterResourceAsEventHandler")]
#[doc(alias = "REGISTER_RESOURCE_AS_EVENT_HANDLER")]
#[track_caller]
pub fn register_resource_as_event_handler(event_name: impl StrArg) {
    ok(try_register_resource_as_event_handler(event_name))
}

/// Like [`register_resource_as_event_handler`], but returns the error instead of panicking.
#[doc(alias = "RegisterResourceAsEventHandler")]
pub fn try_register_resource_as_event_handler(event_name: impl StrArg) -> Result<()> {
    let event_name = event_name.to_str_arg();
    NativeCall::new()
        .str_opt(event_name.as_deref())
        .invoke(0xD233A168, ResultKind::Void)?;
    Ok(())
}

/// `RegisterResourceAsset` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9862B266).
///
/// Native `REGISTER_RESOURCE_ASSET` (`0x9862B266`). Panics if the native fails, as Lua
/// raises an error; [`try_register_resource_asset`] returns the error instead.
#[doc(alias = "RegisterResourceAsset")]
#[doc(alias = "REGISTER_RESOURCE_ASSET")]
#[track_caller]
pub fn register_resource_asset(resource_name: impl StrArg, file_name: impl StrArg) -> Option<String> {
    ok(try_register_resource_asset(resource_name, file_name))
}

/// Like [`register_resource_asset`], but returns the error instead of panicking.
#[doc(alias = "RegisterResourceAsset")]
pub fn try_register_resource_asset(resource_name: impl StrArg, file_name: impl StrArg) -> Result<Option<String>> {
    let resource_name = resource_name.to_str_arg();
    let file_name = file_name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(resource_name.as_deref())
        .str_opt(file_name.as_deref())
        .invoke(0x9862B266, ResultKind::String)?;
    Ok(results.string())
}

/// `RegisterResourceBuildTaskFactory` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x285B43CA).
///
/// Native `REGISTER_RESOURCE_BUILD_TASK_FACTORY` (`0x285B43CA`). Panics if the native fails, as Lua
/// raises an error; [`try_register_resource_build_task_factory`] returns the error instead.
#[doc(alias = "RegisterResourceBuildTaskFactory")]
#[doc(alias = "REGISTER_RESOURCE_BUILD_TASK_FACTORY")]
#[track_caller]
pub fn register_resource_build_task_factory(factory_id: impl StrArg, factory_fn: impl FuncArg) {
    ok(try_register_resource_build_task_factory(factory_id, factory_fn))
}

/// Like [`register_resource_build_task_factory`], but returns the error instead of panicking.
#[doc(alias = "RegisterResourceBuildTaskFactory")]
pub fn try_register_resource_build_task_factory(factory_id: impl StrArg, factory_fn: impl FuncArg) -> Result<()> {
    let factory_id = factory_id.to_str_arg();
    let factory_fn = factory_fn.to_ref_string();
    NativeCall::new()
        .str_opt(factory_id.as_deref())
        .str(&factory_fn)
        .invoke(0x285B43CA, ResultKind::Void)?;
    Ok(())
}

/// `RemoveAllPedWeapons` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA44CE817).
///
/// Native `REMOVE_ALL_PED_WEAPONS` (`0xA44CE817`). Panics if the native fails, as Lua
/// raises an error; [`try_remove_all_ped_weapons`] returns the error instead.
#[doc(alias = "RemoveAllPedWeapons")]
#[doc(alias = "REMOVE_ALL_PED_WEAPONS")]
#[track_caller]
pub fn remove_all_ped_weapons(ped: impl EntityArg, p1: bool) {
    ok(try_remove_all_ped_weapons(ped, p1))
}

/// Like [`remove_all_ped_weapons`], but returns the error instead of panicking.
#[doc(alias = "RemoveAllPedWeapons")]
pub fn try_remove_all_ped_weapons(ped: impl EntityArg, p1: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .bool(p1)
        .invoke(0xA44CE817, ResultKind::Void)?;
    Ok(())
}

/// `RemoveBlip` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD8C3C1CD).
///
/// Native `REMOVE_BLIP` (`0xD8C3C1CD`). Panics if the native fails, as Lua
/// raises an error; [`try_remove_blip`] returns the error instead.
#[doc(alias = "RemoveBlip")]
#[doc(alias = "REMOVE_BLIP")]
#[track_caller]
pub fn remove_blip(blip: i32) -> i32 {
    ok(try_remove_blip(blip))
}

/// Like [`remove_blip`], but returns the error instead of panicking.
#[doc(alias = "RemoveBlip")]
pub fn try_remove_blip(blip: i32) -> Result<i32> {
    let results = NativeCall::new()
        .out_int(blip)
        .invoke(0xD8C3C1CD, ResultKind::Void)?;
    Ok(results.int(0))
}

/// `RemoveConvarChangeListener` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xEAC49841).
///
/// Native `REMOVE_CONVAR_CHANGE_LISTENER` (`0xEAC49841`). Panics if the native fails, as Lua
/// raises an error; [`try_remove_convar_change_listener`] returns the error instead.
#[doc(alias = "RemoveConvarChangeListener")]
#[doc(alias = "REMOVE_CONVAR_CHANGE_LISTENER")]
#[track_caller]
pub fn remove_convar_change_listener(cookie: i32) {
    ok(try_remove_convar_change_listener(cookie))
}

/// Like [`remove_convar_change_listener`], but returns the error instead of panicking.
#[doc(alias = "RemoveConvarChangeListener")]
pub fn try_remove_convar_change_listener(cookie: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(cookie))
        .invoke(0xEAC49841, ResultKind::Void)?;
    Ok(())
}

/// `RemoveStateBagChangeHandler` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD36BE661).
///
/// Native `REMOVE_STATE_BAG_CHANGE_HANDLER` (`0xD36BE661`). Panics if the native fails, as Lua
/// raises an error; [`try_remove_state_bag_change_handler`] returns the error instead.
#[doc(alias = "RemoveStateBagChangeHandler")]
#[doc(alias = "REMOVE_STATE_BAG_CHANGE_HANDLER")]
#[track_caller]
pub fn remove_state_bag_change_handler(cookie: i32) {
    ok(try_remove_state_bag_change_handler(cookie))
}

/// Like [`remove_state_bag_change_handler`], but returns the error instead of panicking.
#[doc(alias = "RemoveStateBagChangeHandler")]
pub fn try_remove_state_bag_change_handler(cookie: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(cookie))
        .invoke(0xD36BE661, ResultKind::Void)?;
    Ok(())
}

/// `RemoveWeaponComponentFromPed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x412AA00D).
///
/// Native `REMOVE_WEAPON_COMPONENT_FROM_PED` (`0x412AA00D`). Panics if the native fails, as Lua
/// raises an error; [`try_remove_weapon_component_from_ped`] returns the error instead.
#[doc(alias = "RemoveWeaponComponentFromPed")]
#[doc(alias = "REMOVE_WEAPON_COMPONENT_FROM_PED")]
#[track_caller]
pub fn remove_weapon_component_from_ped(ped: impl EntityArg, weapon_hash: impl HashArg, component_hash: impl HashArg) {
    ok(try_remove_weapon_component_from_ped(ped, weapon_hash, component_hash))
}

/// Like [`remove_weapon_component_from_ped`], but returns the error instead of panicking.
#[doc(alias = "RemoveWeaponComponentFromPed")]
pub fn try_remove_weapon_component_from_ped(ped: impl EntityArg, weapon_hash: impl HashArg, component_hash: impl HashArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(weapon_hash.to_hash() as i32))
        .int(i64::from(component_hash.to_hash() as i32))
        .invoke(0x412AA00D, ResultKind::Void)?;
    Ok(())
}

/// `RemoveWeaponFromPed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9C37F220).
///
/// Native `REMOVE_WEAPON_FROM_PED` (`0x9C37F220`). Panics if the native fails, as Lua
/// raises an error; [`try_remove_weapon_from_ped`] returns the error instead.
#[doc(alias = "RemoveWeaponFromPed")]
#[doc(alias = "REMOVE_WEAPON_FROM_PED")]
#[track_caller]
pub fn remove_weapon_from_ped(ped: impl EntityArg, weapon_hash: impl HashArg) {
    ok(try_remove_weapon_from_ped(ped, weapon_hash))
}

/// Like [`remove_weapon_from_ped`], but returns the error instead of panicking.
#[doc(alias = "RemoveWeaponFromPed")]
pub fn try_remove_weapon_from_ped(ped: impl EntityArg, weapon_hash: impl HashArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(weapon_hash.to_hash() as i32))
        .invoke(0x9C37F220, ResultKind::Void)?;
    Ok(())
}

/// `RequestPlayerCommerceSession` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x96F93CCE).
///
/// Native `REQUEST_PLAYER_COMMERCE_SESSION` (`0x96F93CCE`). Panics if the native fails, as Lua
/// raises an error; [`try_request_player_commerce_session`] returns the error instead.
#[doc(alias = "RequestPlayerCommerceSession")]
#[doc(alias = "REQUEST_PLAYER_COMMERCE_SESSION")]
#[track_caller]
pub fn request_player_commerce_session(player_src: impl StrArg, sku_id: i32) {
    ok(try_request_player_commerce_session(player_src, sku_id))
}

/// Like [`request_player_commerce_session`], but returns the error instead of panicking.
#[doc(alias = "RequestPlayerCommerceSession")]
pub fn try_request_player_commerce_session(player_src: impl StrArg, sku_id: i32) -> Result<()> {
    let player_src = player_src.to_str_arg();
    NativeCall::new()
        .str_opt(player_src.as_deref())
        .int(i64::from(sku_id))
        .invoke(0x96F93CCE, ResultKind::Void)?;
    Ok(())
}

/// `SaveResourceFile` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA09E7E7B).
///
/// Native `SAVE_RESOURCE_FILE` (`0xA09E7E7B`). Panics if the native fails, as Lua
/// raises an error; [`try_save_resource_file`] returns the error instead.
#[doc(alias = "SaveResourceFile")]
#[doc(alias = "SAVE_RESOURCE_FILE")]
#[track_caller]
pub fn save_resource_file(resource_name: impl StrArg, file_name: impl StrArg, data: impl AsRef<[u8]>) -> bool {
    ok(try_save_resource_file(resource_name, file_name, data))
}

/// Like [`save_resource_file`], but returns the error instead of panicking.
#[doc(alias = "SaveResourceFile")]
pub fn try_save_resource_file(resource_name: impl StrArg, file_name: impl StrArg, data: impl AsRef<[u8]>) -> Result<bool> {
    let resource_name = resource_name.to_str_arg();
    let file_name = file_name.to_str_arg();
    let data = data.as_ref();
    let results = NativeCall::new()
        .str_opt(resource_name.as_deref())
        .str_opt(file_name.as_deref())
        .bytes(data)
        .int(data.len() as i64)
        .invoke(0xA09E7E7B, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `ScanResourceRoot` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x636F097F).
///
/// Native `SCAN_RESOURCE_ROOT` (`0x636F097F`). Panics if the native fails, as Lua
/// raises an error; [`try_scan_resource_root`] returns the error instead.
#[doc(alias = "ScanResourceRoot")]
#[doc(alias = "SCAN_RESOURCE_ROOT")]
#[track_caller]
pub fn scan_resource_root(root_path: impl StrArg, callback: impl FuncArg) {
    ok(try_scan_resource_root(root_path, callback))
}

/// Like [`scan_resource_root`], but returns the error instead of panicking.
#[doc(alias = "ScanResourceRoot")]
pub fn try_scan_resource_root(root_path: impl StrArg, callback: impl FuncArg) -> Result<()> {
    let root_path = root_path.to_str_arg();
    let callback = callback.to_ref_string();
    NativeCall::new()
        .str_opt(root_path.as_deref())
        .str(&callback)
        .invoke(0x636F097F, ResultKind::Void)?;
    Ok(())
}

/// `ScheduleResourceTick` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB88A73AD).
///
/// Native `SCHEDULE_RESOURCE_TICK` (`0xB88A73AD`). Panics if the native fails, as Lua
/// raises an error; [`try_schedule_resource_tick`] returns the error instead.
#[doc(alias = "ScheduleResourceTick")]
#[doc(alias = "SCHEDULE_RESOURCE_TICK")]
#[track_caller]
pub fn schedule_resource_tick(resource_name: impl StrArg) {
    ok(try_schedule_resource_tick(resource_name))
}

/// Like [`schedule_resource_tick`], but returns the error instead of panicking.
#[doc(alias = "ScheduleResourceTick")]
pub fn try_schedule_resource_tick(resource_name: impl StrArg) -> Result<()> {
    let resource_name = resource_name.to_str_arg();
    NativeCall::new()
        .str_opt(resource_name.as_deref())
        .invoke(0xB88A73AD, ResultKind::Void)?;
    Ok(())
}

/// `SetBlipSprite` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8DBBB0B9).
///
/// Native `SET_BLIP_SPRITE` (`0x8DBBB0B9`). Panics if the native fails, as Lua
/// raises an error; [`try_set_blip_sprite`] returns the error instead.
#[doc(alias = "SetBlipSprite")]
#[doc(alias = "SET_BLIP_SPRITE")]
#[track_caller]
pub fn set_blip_sprite(blip: i32, sprite_id: i32) {
    ok(try_set_blip_sprite(blip, sprite_id))
}

/// Like [`set_blip_sprite`], but returns the error instead of panicking.
#[doc(alias = "SetBlipSprite")]
pub fn try_set_blip_sprite(blip: i32, sprite_id: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(blip))
        .int(i64::from(sprite_id))
        .invoke(0x8DBBB0B9, ResultKind::Void)?;
    Ok(())
}

/// `SetColshapeEntityType` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB3A4D128).
///
/// Native `SET_COLSHAPE_ENTITY_TYPE` (`0xB3A4D128`). Panics if the native fails, as Lua
/// raises an error; [`try_set_colshape_entity_type`] returns the error instead.
#[doc(alias = "SetColshapeEntityType")]
#[doc(alias = "SET_COLSHAPE_ENTITY_TYPE")]
#[track_caller]
pub fn set_colshape_entity_type(col_shape_id: i32, entity_type: i32, value: bool) {
    ok(try_set_colshape_entity_type(col_shape_id, entity_type, value))
}

/// Like [`set_colshape_entity_type`], but returns the error instead of panicking.
#[doc(alias = "SetColshapeEntityType")]
pub fn try_set_colshape_entity_type(col_shape_id: i32, entity_type: i32, value: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(col_shape_id))
        .int(i64::from(entity_type))
        .bool(value)
        .invoke(0xB3A4D128, ResultKind::Void)?;
    Ok(())
}

/// `SetConvar` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x341B16D2).
///
/// Native `SET_CONVAR` (`0x341B16D2`). Panics if the native fails, as Lua
/// raises an error; [`try_set_convar`] returns the error instead.
#[doc(alias = "SetConvar")]
#[doc(alias = "SET_CONVAR")]
#[track_caller]
pub fn set_convar(var_name: impl StrArg, value: impl StrArg) {
    ok(try_set_convar(var_name, value))
}

/// Like [`set_convar`], but returns the error instead of panicking.
#[doc(alias = "SetConvar")]
pub fn try_set_convar(var_name: impl StrArg, value: impl StrArg) -> Result<()> {
    let var_name = var_name.to_str_arg();
    let value = value.to_str_arg();
    NativeCall::new()
        .str_opt(var_name.as_deref())
        .str_opt(value.as_deref())
        .invoke(0x341B16D2, ResultKind::Void)?;
    Ok(())
}

/// `SetConvarReplicated` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xF292858C).
///
/// Native `SET_CONVAR_REPLICATED` (`0xF292858C`). Panics if the native fails, as Lua
/// raises an error; [`try_set_convar_replicated`] returns the error instead.
#[doc(alias = "SetConvarReplicated")]
#[doc(alias = "SET_CONVAR_REPLICATED")]
#[track_caller]
pub fn set_convar_replicated(var_name: impl StrArg, value: impl StrArg) {
    ok(try_set_convar_replicated(var_name, value))
}

/// Like [`set_convar_replicated`], but returns the error instead of panicking.
#[doc(alias = "SetConvarReplicated")]
pub fn try_set_convar_replicated(var_name: impl StrArg, value: impl StrArg) -> Result<()> {
    let var_name = var_name.to_str_arg();
    let value = value.to_str_arg();
    NativeCall::new()
        .str_opt(var_name.as_deref())
        .str_opt(value.as_deref())
        .invoke(0xF292858C, ResultKind::Void)?;
    Ok(())
}

/// `SetConvarServerInfo` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9338D547).
///
/// Native `SET_CONVAR_SERVER_INFO` (`0x9338D547`). Panics if the native fails, as Lua
/// raises an error; [`try_set_convar_server_info`] returns the error instead.
#[doc(alias = "SetConvarServerInfo")]
#[doc(alias = "SET_CONVAR_SERVER_INFO")]
#[track_caller]
pub fn set_convar_server_info(var_name: impl StrArg, value: impl StrArg) {
    ok(try_set_convar_server_info(var_name, value))
}

/// Like [`set_convar_server_info`], but returns the error instead of panicking.
#[doc(alias = "SetConvarServerInfo")]
pub fn try_set_convar_server_info(var_name: impl StrArg, value: impl StrArg) -> Result<()> {
    let var_name = var_name.to_str_arg();
    let value = value.to_str_arg();
    NativeCall::new()
        .str_opt(var_name.as_deref())
        .str_opt(value.as_deref())
        .invoke(0x9338D547, ResultKind::Void)?;
    Ok(())
}

/// `SetCurrentPedWeapon` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB8278882).
///
/// Native `SET_CURRENT_PED_WEAPON` (`0xB8278882`). Panics if the native fails, as Lua
/// raises an error; [`try_set_current_ped_weapon`] returns the error instead.
#[doc(alias = "SetCurrentPedWeapon")]
#[doc(alias = "SET_CURRENT_PED_WEAPON")]
#[track_caller]
pub fn set_current_ped_weapon(ped: impl EntityArg, weapon_hash: impl HashArg, b_force_in_hand: bool) {
    ok(try_set_current_ped_weapon(ped, weapon_hash, b_force_in_hand))
}

/// Like [`set_current_ped_weapon`], but returns the error instead of panicking.
#[doc(alias = "SetCurrentPedWeapon")]
pub fn try_set_current_ped_weapon(ped: impl EntityArg, weapon_hash: impl HashArg, b_force_in_hand: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(weapon_hash.to_hash() as i32))
        .bool(b_force_in_hand)
        .invoke(0xB8278882, ResultKind::Void)?;
    Ok(())
}

/// `SetEntityCoords` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xDF70B41B).
///
/// Native `SET_ENTITY_COORDS` (`0xDF70B41B`). Panics if the native fails, as Lua
/// raises an error; [`try_set_entity_coords`] returns the error instead.
#[doc(alias = "SetEntityCoords")]
#[doc(alias = "SET_ENTITY_COORDS")]
#[track_caller]
pub fn set_entity_coords(entity: impl EntityArg, x_pos: f32, y_pos: f32, z_pos: f32, alive: bool, dead_flag: bool, ragdoll_flag: bool, clear_area: bool) {
    ok(try_set_entity_coords(entity, x_pos, y_pos, z_pos, alive, dead_flag, ragdoll_flag, clear_area))
}

/// Like [`set_entity_coords`], but returns the error instead of panicking.
#[doc(alias = "SetEntityCoords")]
pub fn try_set_entity_coords(entity: impl EntityArg, x_pos: f32, y_pos: f32, z_pos: f32, alive: bool, dead_flag: bool, ragdoll_flag: bool, clear_area: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .float(x_pos)
        .float(y_pos)
        .float(z_pos)
        .bool(alive)
        .bool(dead_flag)
        .bool(ragdoll_flag)
        .bool(clear_area)
        .invoke(0xDF70B41B, ResultKind::Void)?;
    Ok(())
}

/// `SetEntityDistanceCullingRadius` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD3A183A3).
///
/// Native `SET_ENTITY_DISTANCE_CULLING_RADIUS` (`0xD3A183A3`). Panics if the native fails, as Lua
/// raises an error; [`try_set_entity_distance_culling_radius`] returns the error instead.
#[doc(alias = "SetEntityDistanceCullingRadius")]
#[doc(alias = "SET_ENTITY_DISTANCE_CULLING_RADIUS")]
#[track_caller]
pub fn set_entity_distance_culling_radius(entity: impl EntityArg, radius: f32) {
    ok(try_set_entity_distance_culling_radius(entity, radius))
}

/// Like [`set_entity_distance_culling_radius`], but returns the error instead of panicking.
#[doc(alias = "SetEntityDistanceCullingRadius")]
pub fn try_set_entity_distance_culling_radius(entity: impl EntityArg, radius: f32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .float(radius)
        .invoke(0xD3A183A3, ResultKind::Void)?;
    Ok(())
}

/// `SetEntityHeading` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xE0FF064D).
///
/// Native `SET_ENTITY_HEADING` (`0xE0FF064D`). Panics if the native fails, as Lua
/// raises an error; [`try_set_entity_heading`] returns the error instead.
#[doc(alias = "SetEntityHeading")]
#[doc(alias = "SET_ENTITY_HEADING")]
#[track_caller]
pub fn set_entity_heading(entity: impl EntityArg, heading: f32) {
    ok(try_set_entity_heading(entity, heading))
}

/// Like [`set_entity_heading`], but returns the error instead of panicking.
#[doc(alias = "SetEntityHeading")]
pub fn try_set_entity_heading(entity: impl EntityArg, heading: f32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .float(heading)
        .invoke(0xE0FF064D, ResultKind::Void)?;
    Ok(())
}

/// `SetEntityIgnoreRequestControlFilter` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9F7F8D36).
///
/// Native `SET_ENTITY_IGNORE_REQUEST_CONTROL_FILTER` (`0x9F7F8D36`). Panics if the native fails, as Lua
/// raises an error; [`try_set_entity_ignore_request_control_filter`] returns the error instead.
#[doc(alias = "SetEntityIgnoreRequestControlFilter")]
#[doc(alias = "SET_ENTITY_IGNORE_REQUEST_CONTROL_FILTER")]
#[track_caller]
pub fn set_entity_ignore_request_control_filter(entity: impl EntityArg, ignore: bool) {
    ok(try_set_entity_ignore_request_control_filter(entity, ignore))
}

/// Like [`set_entity_ignore_request_control_filter`], but returns the error instead of panicking.
#[doc(alias = "SetEntityIgnoreRequestControlFilter")]
pub fn try_set_entity_ignore_request_control_filter(entity: impl EntityArg, ignore: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .bool(ignore)
        .invoke(0x9F7F8D36, ResultKind::Void)?;
    Ok(())
}

/// `SetEntityOrphanMode` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x489E9162).
///
/// Native `SET_ENTITY_ORPHAN_MODE` (`0x489E9162`). Panics if the native fails, as Lua
/// raises an error; [`try_set_entity_orphan_mode`] returns the error instead.
#[doc(alias = "SetEntityOrphanMode")]
#[doc(alias = "SET_ENTITY_ORPHAN_MODE")]
#[track_caller]
pub fn set_entity_orphan_mode(entity: impl EntityArg, orphan_mode: i32) {
    ok(try_set_entity_orphan_mode(entity, orphan_mode))
}

/// Like [`set_entity_orphan_mode`], but returns the error instead of panicking.
#[doc(alias = "SetEntityOrphanMode")]
pub fn try_set_entity_orphan_mode(entity: impl EntityArg, orphan_mode: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .int(i64::from(orphan_mode))
        .invoke(0x489E9162, ResultKind::Void)?;
    Ok(())
}

/// `SetEntityRemoteSyncedScenesAllowed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD3FC9D88).
///
/// Native `SET_ENTITY_REMOTE_SYNCED_SCENES_ALLOWED` (`0xD3FC9D88`). Panics if the native fails, as Lua
/// raises an error; [`try_set_entity_remote_synced_scenes_allowed`] returns the error instead.
#[doc(alias = "SetEntityRemoteSyncedScenesAllowed")]
#[doc(alias = "SET_ENTITY_REMOTE_SYNCED_SCENES_ALLOWED")]
#[track_caller]
pub fn set_entity_remote_synced_scenes_allowed(entity: impl EntityArg, allow: bool) {
    ok(try_set_entity_remote_synced_scenes_allowed(entity, allow))
}

/// Like [`set_entity_remote_synced_scenes_allowed`], but returns the error instead of panicking.
#[doc(alias = "SetEntityRemoteSyncedScenesAllowed")]
pub fn try_set_entity_remote_synced_scenes_allowed(entity: impl EntityArg, allow: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .bool(allow)
        .invoke(0xD3FC9D88, ResultKind::Void)?;
    Ok(())
}

/// `SetEntityRotation` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA345EFE).
///
/// Native `SET_ENTITY_ROTATION` (`0xA345EFE`). Panics if the native fails, as Lua
/// raises an error; [`try_set_entity_rotation`] returns the error instead.
#[doc(alias = "SetEntityRotation")]
#[doc(alias = "SET_ENTITY_ROTATION")]
#[track_caller]
pub fn set_entity_rotation(entity: impl EntityArg, pitch: f32, roll: f32, yaw: f32, rotation_order: i32, b_dead_check: bool) {
    ok(try_set_entity_rotation(entity, pitch, roll, yaw, rotation_order, b_dead_check))
}

/// Like [`set_entity_rotation`], but returns the error instead of panicking.
#[doc(alias = "SetEntityRotation")]
pub fn try_set_entity_rotation(entity: impl EntityArg, pitch: f32, roll: f32, yaw: f32, rotation_order: i32, b_dead_check: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .float(pitch)
        .float(roll)
        .float(yaw)
        .int(i64::from(rotation_order))
        .bool(b_dead_check)
        .invoke(0xA345EFE, ResultKind::Void)?;
    Ok(())
}

/// `SetEntityRoutingBucket` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x635E5289).
///
/// Native `SET_ENTITY_ROUTING_BUCKET` (`0x635E5289`). Panics if the native fails, as Lua
/// raises an error; [`try_set_entity_routing_bucket`] returns the error instead.
#[doc(alias = "SetEntityRoutingBucket")]
#[doc(alias = "SET_ENTITY_ROUTING_BUCKET")]
#[track_caller]
pub fn set_entity_routing_bucket(entity: impl EntityArg, bucket: i32) {
    ok(try_set_entity_routing_bucket(entity, bucket))
}

/// Like [`set_entity_routing_bucket`], but returns the error instead of panicking.
#[doc(alias = "SetEntityRoutingBucket")]
pub fn try_set_entity_routing_bucket(entity: impl EntityArg, bucket: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .int(i64::from(bucket))
        .invoke(0x635E5289, ResultKind::Void)?;
    Ok(())
}

/// `SetEntityVelocity` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFF5A1988).
///
/// Native `SET_ENTITY_VELOCITY` (`0xFF5A1988`). Panics if the native fails, as Lua
/// raises an error; [`try_set_entity_velocity`] returns the error instead.
#[doc(alias = "SetEntityVelocity")]
#[doc(alias = "SET_ENTITY_VELOCITY")]
#[track_caller]
pub fn set_entity_velocity(entity: impl EntityArg, x: f32, y: f32, z: f32) {
    ok(try_set_entity_velocity(entity, x, y, z))
}

/// Like [`set_entity_velocity`], but returns the error instead of panicking.
#[doc(alias = "SetEntityVelocity")]
pub fn try_set_entity_velocity(entity: impl EntityArg, x: f32, y: f32, z: f32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .float(x)
        .float(y)
        .float(z)
        .invoke(0xFF5A1988, ResultKind::Void)?;
    Ok(())
}

/// `SetGameType` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xF90B7469).
///
/// Native `SET_GAME_TYPE` (`0xF90B7469`). Panics if the native fails, as Lua
/// raises an error; [`try_set_game_type`] returns the error instead.
#[doc(alias = "SetGameType")]
#[doc(alias = "SET_GAME_TYPE")]
#[track_caller]
pub fn set_game_type(gametype_name: impl StrArg) {
    ok(try_set_game_type(gametype_name))
}

/// Like [`set_game_type`], but returns the error instead of panicking.
#[doc(alias = "SetGameType")]
pub fn try_set_game_type(gametype_name: impl StrArg) -> Result<()> {
    let gametype_name = gametype_name.to_str_arg();
    NativeCall::new()
        .str_opt(gametype_name.as_deref())
        .invoke(0xF90B7469, ResultKind::Void)?;
    Ok(())
}

/// `SetHttpHandler` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xF5C6330C).
///
/// Native `SET_HTTP_HANDLER` (`0xF5C6330C`). Panics if the native fails, as Lua
/// raises an error; [`try_set_http_handler`] returns the error instead.
#[doc(alias = "SetHttpHandler")]
#[doc(alias = "SET_HTTP_HANDLER")]
#[track_caller]
pub fn set_http_handler(handler: impl FuncArg) {
    ok(try_set_http_handler(handler))
}

/// Like [`set_http_handler`], but returns the error instead of panicking.
#[doc(alias = "SetHttpHandler")]
pub fn try_set_http_handler(handler: impl FuncArg) -> Result<()> {
    let handler = handler.to_ref_string();
    NativeCall::new()
        .str(&handler)
        .invoke(0xF5C6330C, ResultKind::Void)?;
    Ok(())
}

/// `SetMapName` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB7BA82DC).
///
/// Native `SET_MAP_NAME` (`0xB7BA82DC`). Panics if the native fails, as Lua
/// raises an error; [`try_set_map_name`] returns the error instead.
#[doc(alias = "SetMapName")]
#[doc(alias = "SET_MAP_NAME")]
#[track_caller]
pub fn set_map_name(map_name: impl StrArg) {
    ok(try_set_map_name(map_name))
}

/// Like [`set_map_name`], but returns the error instead of panicking.
#[doc(alias = "SetMapName")]
pub fn try_set_map_name(map_name: impl StrArg) -> Result<()> {
    let map_name = map_name.to_str_arg();
    NativeCall::new()
        .str_opt(map_name.as_deref())
        .invoke(0xB7BA82DC, ResultKind::Void)?;
    Ok(())
}

/// `SetPedAmmo` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xBF90DF1A).
///
/// Native `SET_PED_AMMO` (`0xBF90DF1A`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_ammo`] returns the error instead.
#[doc(alias = "SetPedAmmo")]
#[doc(alias = "SET_PED_AMMO")]
#[track_caller]
pub fn set_ped_ammo(ped: impl EntityArg, weapon_hash: impl HashArg, ammo: i32) {
    ok(try_set_ped_ammo(ped, weapon_hash, ammo))
}

/// Like [`set_ped_ammo`], but returns the error instead of panicking.
#[doc(alias = "SetPedAmmo")]
pub fn try_set_ped_ammo(ped: impl EntityArg, weapon_hash: impl HashArg, ammo: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(weapon_hash.to_hash() as i32))
        .int(i64::from(ammo))
        .invoke(0xBF90DF1A, ResultKind::Void)?;
    Ok(())
}

/// `SetPedArmour` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x4E3A0CC4).
///
/// Native `SET_PED_ARMOUR` (`0x4E3A0CC4`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_armour`] returns the error instead.
#[doc(alias = "SetPedArmour")]
#[doc(alias = "SET_PED_ARMOUR")]
#[track_caller]
pub fn set_ped_armour(ped: impl EntityArg, amount: i32) {
    ok(try_set_ped_armour(ped, amount))
}

/// Like [`set_ped_armour`], but returns the error instead of panicking.
#[doc(alias = "SetPedArmour")]
pub fn try_set_ped_armour(ped: impl EntityArg, amount: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(amount))
        .invoke(0x4E3A0CC4, ResultKind::Void)?;
    Ok(())
}

/// `SetPedCanRagdoll` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xCF1384C4).
///
/// Native `SET_PED_CAN_RAGDOLL` (`0xCF1384C4`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_can_ragdoll`] returns the error instead.
#[doc(alias = "SetPedCanRagdoll")]
#[doc(alias = "SET_PED_CAN_RAGDOLL")]
#[track_caller]
pub fn set_ped_can_ragdoll(ped: impl EntityArg, toggle: bool) {
    ok(try_set_ped_can_ragdoll(ped, toggle))
}

/// Like [`set_ped_can_ragdoll`], but returns the error instead of panicking.
#[doc(alias = "SetPedCanRagdoll")]
pub fn try_set_ped_can_ragdoll(ped: impl EntityArg, toggle: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .bool(toggle)
        .invoke(0xCF1384C4, ResultKind::Void)?;
    Ok(())
}

/// `SetPedComponentVariation` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD4F7B05C).
///
/// Native `SET_PED_COMPONENT_VARIATION` (`0xD4F7B05C`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_component_variation`] returns the error instead.
#[doc(alias = "SetPedComponentVariation")]
#[doc(alias = "SET_PED_COMPONENT_VARIATION")]
#[track_caller]
pub fn set_ped_component_variation(ped: impl EntityArg, component_id: i32, drawable_id: i32, texture_id: i32, palette_id: i32) {
    ok(try_set_ped_component_variation(ped, component_id, drawable_id, texture_id, palette_id))
}

/// Like [`set_ped_component_variation`], but returns the error instead of panicking.
#[doc(alias = "SetPedComponentVariation")]
pub fn try_set_ped_component_variation(ped: impl EntityArg, component_id: i32, drawable_id: i32, texture_id: i32, palette_id: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(component_id))
        .int(i64::from(drawable_id))
        .int(i64::from(texture_id))
        .int(i64::from(palette_id))
        .invoke(0xD4F7B05C, ResultKind::Void)?;
    Ok(())
}

/// `SetPedConfigFlag` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9CFBE10D).
///
/// Native `SET_PED_CONFIG_FLAG` (`0x9CFBE10D`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_config_flag`] returns the error instead.
#[doc(alias = "SetPedConfigFlag")]
#[doc(alias = "SET_PED_CONFIG_FLAG")]
#[track_caller]
pub fn set_ped_config_flag(ped: impl EntityArg, flag_id: i32, value: bool) {
    ok(try_set_ped_config_flag(ped, flag_id, value))
}

/// Like [`set_ped_config_flag`], but returns the error instead of panicking.
#[doc(alias = "SetPedConfigFlag")]
pub fn try_set_ped_config_flag(ped: impl EntityArg, flag_id: i32, value: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(flag_id))
        .bool(value)
        .invoke(0x9CFBE10D, ResultKind::Void)?;
    Ok(())
}

/// `SetPedDefaultComponentVariation` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC866A984).
///
/// Native `SET_PED_DEFAULT_COMPONENT_VARIATION` (`0xC866A984`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_default_component_variation`] returns the error instead.
#[doc(alias = "SetPedDefaultComponentVariation")]
#[doc(alias = "SET_PED_DEFAULT_COMPONENT_VARIATION")]
#[track_caller]
pub fn set_ped_default_component_variation(ped: impl EntityArg) {
    ok(try_set_ped_default_component_variation(ped))
}

/// Like [`set_ped_default_component_variation`], but returns the error instead of panicking.
#[doc(alias = "SetPedDefaultComponentVariation")]
pub fn try_set_ped_default_component_variation(ped: impl EntityArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0xC866A984, ResultKind::Void)?;
    Ok(())
}

/// `SetPedEyeColor` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xEC09DB1B).
///
/// Native `_SET_PED_EYE_COLOR` (`0xEC09DB1B`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_eye_color`] returns the error instead.
#[doc(alias = "SetPedEyeColor")]
#[doc(alias = "_SET_PED_EYE_COLOR")]
#[track_caller]
pub fn set_ped_eye_color(ped: impl EntityArg, index: i32) {
    ok(try_set_ped_eye_color(ped, index))
}

/// Like [`set_ped_eye_color`], but returns the error instead of panicking.
#[doc(alias = "SetPedEyeColor")]
pub fn try_set_ped_eye_color(ped: impl EntityArg, index: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(index))
        .invoke(0xEC09DB1B, ResultKind::Void)?;
    Ok(())
}

/// `SetPedFaceFeature` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x6C8D4458).
///
/// Native `_SET_PED_FACE_FEATURE` (`0x6C8D4458`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_face_feature`] returns the error instead.
#[doc(alias = "SetPedFaceFeature")]
#[doc(alias = "_SET_PED_FACE_FEATURE")]
#[track_caller]
pub fn set_ped_face_feature(ped: impl EntityArg, index: i32, scale: f32) {
    ok(try_set_ped_face_feature(ped, index, scale))
}

/// Like [`set_ped_face_feature`], but returns the error instead of panicking.
#[doc(alias = "SetPedFaceFeature")]
pub fn try_set_ped_face_feature(ped: impl EntityArg, index: i32, scale: f32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(index))
        .float(scale)
        .invoke(0x6C8D4458, ResultKind::Void)?;
    Ok(())
}

/// `SetPedHairTint` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA23FE32C).
///
/// Native `SET_PED_HAIR_TINT` (`0xA23FE32C`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_hair_tint`] returns the error instead.
#[doc(alias = "SetPedHairTint")]
#[doc(alias = "SET_PED_HAIR_TINT")]
#[track_caller]
pub fn set_ped_hair_tint(ped: impl EntityArg, color_id: i32, highlight_color_id: i32) {
    ok(try_set_ped_hair_tint(ped, color_id, highlight_color_id))
}

/// Like [`set_ped_hair_tint`], but returns the error instead of panicking.
#[doc(alias = "SetPedHairTint")]
pub fn try_set_ped_hair_tint(ped: impl EntityArg, color_id: i32, highlight_color_id: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(color_id))
        .int(i64::from(highlight_color_id))
        .invoke(0xA23FE32C, ResultKind::Void)?;
    Ok(())
}

#[doc(hidden)]
pub use self::set_ped_hair_tint as set_ped_hair_color;
#[doc(hidden)]
pub use self::try_set_ped_hair_tint as try_set_ped_hair_color;

/// `SetPedHeadBlendData` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x60746B88).
///
/// Native `SET_PED_HEAD_BLEND_DATA` (`0x60746B88`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_head_blend_data`] returns the error instead.
#[doc(alias = "SetPedHeadBlendData")]
#[doc(alias = "SET_PED_HEAD_BLEND_DATA")]
#[track_caller]
pub fn set_ped_head_blend_data(ped: impl EntityArg, shape_first_id: i32, shape_second_id: i32, shape_third_id: i32, skin_first_id: i32, skin_second_id: i32, skin_third_id: i32, shape_mix: f32, skin_mix: f32, third_mix: f32, is_parent: bool) {
    ok(try_set_ped_head_blend_data(ped, shape_first_id, shape_second_id, shape_third_id, skin_first_id, skin_second_id, skin_third_id, shape_mix, skin_mix, third_mix, is_parent))
}

/// Like [`set_ped_head_blend_data`], but returns the error instead of panicking.
#[doc(alias = "SetPedHeadBlendData")]
pub fn try_set_ped_head_blend_data(ped: impl EntityArg, shape_first_id: i32, shape_second_id: i32, shape_third_id: i32, skin_first_id: i32, skin_second_id: i32, skin_third_id: i32, shape_mix: f32, skin_mix: f32, third_mix: f32, is_parent: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(shape_first_id))
        .int(i64::from(shape_second_id))
        .int(i64::from(shape_third_id))
        .int(i64::from(skin_first_id))
        .int(i64::from(skin_second_id))
        .int(i64::from(skin_third_id))
        .float(shape_mix)
        .float(skin_mix)
        .float(third_mix)
        .bool(is_parent)
        .invoke(0x60746B88, ResultKind::Void)?;
    Ok(())
}

/// `SetPedHeadOverlay` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD28DBA90).
///
/// Native `SET_PED_HEAD_OVERLAY` (`0xD28DBA90`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_head_overlay`] returns the error instead.
#[doc(alias = "SetPedHeadOverlay")]
#[doc(alias = "SET_PED_HEAD_OVERLAY")]
#[track_caller]
pub fn set_ped_head_overlay(ped: impl EntityArg, overlay_id: i32, index: i32, opacity: f32) {
    ok(try_set_ped_head_overlay(ped, overlay_id, index, opacity))
}

/// Like [`set_ped_head_overlay`], but returns the error instead of panicking.
#[doc(alias = "SetPedHeadOverlay")]
pub fn try_set_ped_head_overlay(ped: impl EntityArg, overlay_id: i32, index: i32, opacity: f32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(overlay_id))
        .int(i64::from(index))
        .float(opacity)
        .invoke(0xD28DBA90, ResultKind::Void)?;
    Ok(())
}

/// `SetPedHeadOverlayColor` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x78935A27).
///
/// Native `_SET_PED_HEAD_OVERLAY_COLOR` (`0x78935A27`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_head_overlay_color`] returns the error instead.
#[doc(alias = "SetPedHeadOverlayColor")]
#[doc(alias = "_SET_PED_HEAD_OVERLAY_COLOR")]
#[track_caller]
pub fn set_ped_head_overlay_color(ped: impl EntityArg, overlay_id: i32, color_type: i32, color_id: i32, second_color_id: i32) {
    ok(try_set_ped_head_overlay_color(ped, overlay_id, color_type, color_id, second_color_id))
}

/// Like [`set_ped_head_overlay_color`], but returns the error instead of panicking.
#[doc(alias = "SetPedHeadOverlayColor")]
pub fn try_set_ped_head_overlay_color(ped: impl EntityArg, overlay_id: i32, color_type: i32, color_id: i32, second_color_id: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(overlay_id))
        .int(i64::from(color_type))
        .int(i64::from(color_id))
        .int(i64::from(second_color_id))
        .invoke(0x78935A27, ResultKind::Void)?;
    Ok(())
}

/// `SetPedIntoVehicle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x7500C79).
///
/// Native `SET_PED_INTO_VEHICLE` (`0x7500C79`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_into_vehicle`] returns the error instead.
#[doc(alias = "SetPedIntoVehicle")]
#[doc(alias = "SET_PED_INTO_VEHICLE")]
#[track_caller]
pub fn set_ped_into_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, seat_index: i32) {
    ok(try_set_ped_into_vehicle(ped, vehicle, seat_index))
}

/// Like [`set_ped_into_vehicle`], but returns the error instead of panicking.
#[doc(alias = "SetPedIntoVehicle")]
pub fn try_set_ped_into_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, seat_index: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(seat_index))
        .invoke(0x7500C79, ResultKind::Void)?;
    Ok(())
}

/// `SetPedPropIndex` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x829F2E2).
///
/// Native `SET_PED_PROP_INDEX` (`0x829F2E2`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_prop_index`] returns the error instead.
#[doc(alias = "SetPedPropIndex")]
#[doc(alias = "SET_PED_PROP_INDEX")]
#[track_caller]
pub fn set_ped_prop_index(ped: impl EntityArg, component_id: i32, drawable_id: i32, texture_id: i32, attach: bool) {
    ok(try_set_ped_prop_index(ped, component_id, drawable_id, texture_id, attach))
}

/// Like [`set_ped_prop_index`], but returns the error instead of panicking.
#[doc(alias = "SetPedPropIndex")]
pub fn try_set_ped_prop_index(ped: impl EntityArg, component_id: i32, drawable_id: i32, texture_id: i32, attach: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(component_id))
        .int(i64::from(drawable_id))
        .int(i64::from(texture_id))
        .bool(attach)
        .invoke(0x829F2E2, ResultKind::Void)?;
    Ok(())
}

/// `SetPedRandomComponentVariation` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x4111BA46).
///
/// Native `SET_PED_RANDOM_COMPONENT_VARIATION` (`0x4111BA46`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_random_component_variation`] returns the error instead.
#[doc(alias = "SetPedRandomComponentVariation")]
#[doc(alias = "SET_PED_RANDOM_COMPONENT_VARIATION")]
#[track_caller]
pub fn set_ped_random_component_variation(ped: impl EntityArg, p1: i32) {
    ok(try_set_ped_random_component_variation(ped, p1))
}

/// Like [`set_ped_random_component_variation`], but returns the error instead of panicking.
#[doc(alias = "SetPedRandomComponentVariation")]
pub fn try_set_ped_random_component_variation(ped: impl EntityArg, p1: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(p1))
        .invoke(0x4111BA46, ResultKind::Void)?;
    Ok(())
}

/// `SetPedRandomProps` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xE3318E0E).
///
/// Native `SET_PED_RANDOM_PROPS` (`0xE3318E0E`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_random_props`] returns the error instead.
#[doc(alias = "SetPedRandomProps")]
#[doc(alias = "SET_PED_RANDOM_PROPS")]
#[track_caller]
pub fn set_ped_random_props(ped: impl EntityArg) {
    ok(try_set_ped_random_props(ped))
}

/// Like [`set_ped_random_props`], but returns the error instead of panicking.
#[doc(alias = "SetPedRandomProps")]
pub fn try_set_ped_random_props(ped: impl EntityArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .invoke(0xE3318E0E, ResultKind::Void)?;
    Ok(())
}

/// `SetPedResetFlag` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xCFF6FF66).
///
/// Native `SET_PED_RESET_FLAG` (`0xCFF6FF66`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_reset_flag`] returns the error instead.
#[doc(alias = "SetPedResetFlag")]
#[doc(alias = "SET_PED_RESET_FLAG")]
#[track_caller]
pub fn set_ped_reset_flag(ped: impl EntityArg, flag_id: i32, do_reset: bool) {
    ok(try_set_ped_reset_flag(ped, flag_id, do_reset))
}

/// Like [`set_ped_reset_flag`], but returns the error instead of panicking.
#[doc(alias = "SetPedResetFlag")]
pub fn try_set_ped_reset_flag(ped: impl EntityArg, flag_id: i32, do_reset: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(flag_id))
        .bool(do_reset)
        .invoke(0xCFF6FF66, ResultKind::Void)?;
    Ok(())
}

/// `SetPedToRagdoll` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x83CB5052).
///
/// Native `SET_PED_TO_RAGDOLL` (`0x83CB5052`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_to_ragdoll`] returns the error instead.
#[doc(alias = "SetPedToRagdoll")]
#[doc(alias = "SET_PED_TO_RAGDOLL")]
#[track_caller]
pub fn set_ped_to_ragdoll(ped: impl EntityArg, min_time: i32, max_time: i32, ragdoll_type: i32, b_abort_if_injured: bool, b_abort_if_dead: bool, b_force_script_control: bool) {
    ok(try_set_ped_to_ragdoll(ped, min_time, max_time, ragdoll_type, b_abort_if_injured, b_abort_if_dead, b_force_script_control))
}

/// Like [`set_ped_to_ragdoll`], but returns the error instead of panicking.
#[doc(alias = "SetPedToRagdoll")]
pub fn try_set_ped_to_ragdoll(ped: impl EntityArg, min_time: i32, max_time: i32, ragdoll_type: i32, b_abort_if_injured: bool, b_abort_if_dead: bool, b_force_script_control: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(min_time))
        .int(i64::from(max_time))
        .int(i64::from(ragdoll_type))
        .bool(b_abort_if_injured)
        .bool(b_abort_if_dead)
        .bool(b_force_script_control)
        .invoke(0x83CB5052, ResultKind::Void)?;
    Ok(())
}

/// `SetPedToRagdollWithFall` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xFA12E286).
///
/// Native `SET_PED_TO_RAGDOLL_WITH_FALL` (`0xFA12E286`). Panics if the native fails, as Lua
/// raises an error; [`try_set_ped_to_ragdoll_with_fall`] returns the error instead.
#[doc(alias = "SetPedToRagdollWithFall")]
#[doc(alias = "SET_PED_TO_RAGDOLL_WITH_FALL")]
#[track_caller]
pub fn set_ped_to_ragdoll_with_fall(ped: impl EntityArg, min_time: i32, max_time: i32, n_fall_type: i32, dir_x: f32, dir_y: f32, dir_z: f32, f_ground_height: f32, grab1_x: f32, grab1_y: f32, grab1_z: f32, grab2_x: f32, grab2_y: f32, grab2_z: f32) {
    ok(try_set_ped_to_ragdoll_with_fall(ped, min_time, max_time, n_fall_type, dir_x, dir_y, dir_z, f_ground_height, grab1_x, grab1_y, grab1_z, grab2_x, grab2_y, grab2_z))
}

/// Like [`set_ped_to_ragdoll_with_fall`], but returns the error instead of panicking.
#[doc(alias = "SetPedToRagdollWithFall")]
pub fn try_set_ped_to_ragdoll_with_fall(ped: impl EntityArg, min_time: i32, max_time: i32, n_fall_type: i32, dir_x: f32, dir_y: f32, dir_z: f32, f_ground_height: f32, grab1_x: f32, grab1_y: f32, grab1_z: f32, grab2_x: f32, grab2_y: f32, grab2_z: f32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(min_time))
        .int(i64::from(max_time))
        .int(i64::from(n_fall_type))
        .float(dir_x)
        .float(dir_y)
        .float(dir_z)
        .float(f_ground_height)
        .float(grab1_x)
        .float(grab1_y)
        .float(grab1_z)
        .float(grab2_x)
        .float(grab2_y)
        .float(grab2_z)
        .invoke(0xFA12E286, ResultKind::Void)?;
    Ok(())
}

/// `SetPlayerControl` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD17AFCD8).
///
/// Native `SET_PLAYER_CONTROL` (`0xD17AFCD8`). Panics if the native fails, as Lua
/// raises an error; [`try_set_player_control`] returns the error instead.
#[doc(alias = "SetPlayerControl")]
#[doc(alias = "SET_PLAYER_CONTROL")]
#[track_caller]
pub fn set_player_control(player: impl StrArg, b_has_control: bool, flags: i32) {
    ok(try_set_player_control(player, b_has_control, flags))
}

/// Like [`set_player_control`], but returns the error instead of panicking.
#[doc(alias = "SetPlayerControl")]
pub fn try_set_player_control(player: impl StrArg, b_has_control: bool, flags: i32) -> Result<()> {
    let player = player.to_str_arg();
    NativeCall::new()
        .str_opt(player.as_deref())
        .bool(b_has_control)
        .int(i64::from(flags))
        .invoke(0xD17AFCD8, ResultKind::Void)?;
    Ok(())
}

/// `SetPlayerCullingRadius` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8A2FBAD4).
///
/// Native `SET_PLAYER_CULLING_RADIUS` (`0x8A2FBAD4`). Panics if the native fails, as Lua
/// raises an error; [`try_set_player_culling_radius`] returns the error instead.
#[doc(alias = "SetPlayerCullingRadius")]
#[doc(alias = "SET_PLAYER_CULLING_RADIUS")]
#[track_caller]
pub fn set_player_culling_radius(player_src: impl StrArg, radius: f32) {
    ok(try_set_player_culling_radius(player_src, radius))
}

/// Like [`set_player_culling_radius`], but returns the error instead of panicking.
#[doc(alias = "SetPlayerCullingRadius")]
pub fn try_set_player_culling_radius(player_src: impl StrArg, radius: f32) -> Result<()> {
    let player_src = player_src.to_str_arg();
    NativeCall::new()
        .str_opt(player_src.as_deref())
        .float(radius)
        .invoke(0x8A2FBAD4, ResultKind::Void)?;
    Ok(())
}

/// `SetPlayerInvincible` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xDFB9A2A2).
///
/// Native `SET_PLAYER_INVINCIBLE` (`0xDFB9A2A2`). Panics if the native fails, as Lua
/// raises an error; [`try_set_player_invincible`] returns the error instead.
#[doc(alias = "SetPlayerInvincible")]
#[doc(alias = "SET_PLAYER_INVINCIBLE")]
#[track_caller]
pub fn set_player_invincible(player: impl StrArg, b_invincible: bool) {
    ok(try_set_player_invincible(player, b_invincible))
}

/// Like [`set_player_invincible`], but returns the error instead of panicking.
#[doc(alias = "SetPlayerInvincible")]
pub fn try_set_player_invincible(player: impl StrArg, b_invincible: bool) -> Result<()> {
    let player = player.to_str_arg();
    NativeCall::new()
        .str_opt(player.as_deref())
        .bool(b_invincible)
        .invoke(0xDFB9A2A2, ResultKind::Void)?;
    Ok(())
}

/// `SetPlayerModel` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x774A4C54).
///
/// Native `SET_PLAYER_MODEL` (`0x774A4C54`). Panics if the native fails, as Lua
/// raises an error; [`try_set_player_model`] returns the error instead.
#[doc(alias = "SetPlayerModel")]
#[doc(alias = "SET_PLAYER_MODEL")]
#[track_caller]
pub fn set_player_model(player: impl StrArg, model: impl HashArg) {
    ok(try_set_player_model(player, model))
}

/// Like [`set_player_model`], but returns the error instead of panicking.
#[doc(alias = "SetPlayerModel")]
pub fn try_set_player_model(player: impl StrArg, model: impl HashArg) -> Result<()> {
    let player = player.to_str_arg();
    NativeCall::new()
        .str_opt(player.as_deref())
        .int(i64::from(model.to_hash() as i32))
        .invoke(0x774A4C54, ResultKind::Void)?;
    Ok(())
}

/// `SetPlayerName` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xD9857112).
///
/// Native `SET_PLAYER_NAME` (`0xD9857112`). Panics if the native fails, as Lua
/// raises an error; [`try_set_player_name`] returns the error instead.
#[doc(alias = "SetPlayerName")]
#[doc(alias = "SET_PLAYER_NAME")]
#[track_caller]
pub fn set_player_name(player_src: impl StrArg, name: impl StrArg) -> bool {
    ok(try_set_player_name(player_src, name))
}

/// Like [`set_player_name`], but returns the error instead of panicking.
#[doc(alias = "SetPlayerName")]
pub fn try_set_player_name(player_src: impl StrArg, name: impl StrArg) -> Result<bool> {
    let player_src = player_src.to_str_arg();
    let name = name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(player_src.as_deref())
        .str_opt(name.as_deref())
        .invoke(0xD9857112, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `SetPlayerRoutingBucket` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x6504EB38).
///
/// Native `SET_PLAYER_ROUTING_BUCKET` (`0x6504EB38`). Panics if the native fails, as Lua
/// raises an error; [`try_set_player_routing_bucket`] returns the error instead.
#[doc(alias = "SetPlayerRoutingBucket")]
#[doc(alias = "SET_PLAYER_ROUTING_BUCKET")]
#[track_caller]
pub fn set_player_routing_bucket(player_src: impl StrArg, bucket: i32) {
    ok(try_set_player_routing_bucket(player_src, bucket))
}

/// Like [`set_player_routing_bucket`], but returns the error instead of panicking.
#[doc(alias = "SetPlayerRoutingBucket")]
pub fn try_set_player_routing_bucket(player_src: impl StrArg, bucket: i32) -> Result<()> {
    let player_src = player_src.to_str_arg();
    NativeCall::new()
        .str_opt(player_src.as_deref())
        .int(i64::from(bucket))
        .invoke(0x6504EB38, ResultKind::Void)?;
    Ok(())
}

/// `SetPlayerWantedLevel` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB7A0914B).
///
/// Native `SET_PLAYER_WANTED_LEVEL` (`0xB7A0914B`). Panics if the native fails, as Lua
/// raises an error; [`try_set_player_wanted_level`] returns the error instead.
#[doc(alias = "SetPlayerWantedLevel")]
#[doc(alias = "SET_PLAYER_WANTED_LEVEL")]
#[track_caller]
pub fn set_player_wanted_level(player: impl StrArg, wanted_level: i32, delayed_response: bool) {
    ok(try_set_player_wanted_level(player, wanted_level, delayed_response))
}

/// Like [`set_player_wanted_level`], but returns the error instead of panicking.
#[doc(alias = "SetPlayerWantedLevel")]
pub fn try_set_player_wanted_level(player: impl StrArg, wanted_level: i32, delayed_response: bool) -> Result<()> {
    let player = player.to_str_arg();
    NativeCall::new()
        .str_opt(player.as_deref())
        .int(i64::from(wanted_level))
        .bool(delayed_response)
        .invoke(0xB7A0914B, ResultKind::Void)?;
    Ok(())
}

/// `SetResourceKvp` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x21C7A35B).
///
/// Native `SET_RESOURCE_KVP` (`0x21C7A35B`). Panics if the native fails, as Lua
/// raises an error; [`try_set_resource_kvp`] returns the error instead.
#[doc(alias = "SetResourceKvp")]
#[doc(alias = "SET_RESOURCE_KVP")]
#[track_caller]
pub fn set_resource_kvp(key: impl StrArg, value: impl StrArg) {
    ok(try_set_resource_kvp(key, value))
}

/// Like [`set_resource_kvp`], but returns the error instead of panicking.
#[doc(alias = "SetResourceKvp")]
pub fn try_set_resource_kvp(key: impl StrArg, value: impl StrArg) -> Result<()> {
    let key = key.to_str_arg();
    let value = value.to_str_arg();
    NativeCall::new()
        .str_opt(key.as_deref())
        .str_opt(value.as_deref())
        .invoke(0x21C7A35B, ResultKind::Void)?;
    Ok(())
}

/// `SetResourceKvpFloat` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9ADD2938).
///
/// Native `SET_RESOURCE_KVP_FLOAT` (`0x9ADD2938`). Panics if the native fails, as Lua
/// raises an error; [`try_set_resource_kvp_float`] returns the error instead.
#[doc(alias = "SetResourceKvpFloat")]
#[doc(alias = "SET_RESOURCE_KVP_FLOAT")]
#[track_caller]
pub fn set_resource_kvp_float(key: impl StrArg, value: f32) {
    ok(try_set_resource_kvp_float(key, value))
}

/// Like [`set_resource_kvp_float`], but returns the error instead of panicking.
#[doc(alias = "SetResourceKvpFloat")]
pub fn try_set_resource_kvp_float(key: impl StrArg, value: f32) -> Result<()> {
    let key = key.to_str_arg();
    NativeCall::new()
        .str_opt(key.as_deref())
        .float(value)
        .invoke(0x9ADD2938, ResultKind::Void)?;
    Ok(())
}

/// `SetResourceKvpFloatNoSync` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x3517BFBE).
///
/// Native `SET_RESOURCE_KVP_FLOAT_NO_SYNC` (`0x3517BFBE`). Panics if the native fails, as Lua
/// raises an error; [`try_set_resource_kvp_float_no_sync`] returns the error instead.
#[doc(alias = "SetResourceKvpFloatNoSync")]
#[doc(alias = "SET_RESOURCE_KVP_FLOAT_NO_SYNC")]
#[track_caller]
pub fn set_resource_kvp_float_no_sync(key: impl StrArg, value: f32) {
    ok(try_set_resource_kvp_float_no_sync(key, value))
}

/// Like [`set_resource_kvp_float_no_sync`], but returns the error instead of panicking.
#[doc(alias = "SetResourceKvpFloatNoSync")]
pub fn try_set_resource_kvp_float_no_sync(key: impl StrArg, value: f32) -> Result<()> {
    let key = key.to_str_arg();
    NativeCall::new()
        .str_opt(key.as_deref())
        .float(value)
        .invoke(0x3517BFBE, ResultKind::Void)?;
    Ok(())
}

/// `SetResourceKvpInt` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x6A2B1E8).
///
/// Native `SET_RESOURCE_KVP_INT` (`0x6A2B1E8`). Panics if the native fails, as Lua
/// raises an error; [`try_set_resource_kvp_int`] returns the error instead.
#[doc(alias = "SetResourceKvpInt")]
#[doc(alias = "SET_RESOURCE_KVP_INT")]
#[track_caller]
pub fn set_resource_kvp_int(key: impl StrArg, value: i32) {
    ok(try_set_resource_kvp_int(key, value))
}

/// Like [`set_resource_kvp_int`], but returns the error instead of panicking.
#[doc(alias = "SetResourceKvpInt")]
pub fn try_set_resource_kvp_int(key: impl StrArg, value: i32) -> Result<()> {
    let key = key.to_str_arg();
    NativeCall::new()
        .str_opt(key.as_deref())
        .int(i64::from(value))
        .invoke(0x6A2B1E8, ResultKind::Void)?;
    Ok(())
}

/// `SetResourceKvpIntNoSync` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x26AEB707).
///
/// Native `SET_RESOURCE_KVP_INT_NO_SYNC` (`0x26AEB707`). Panics if the native fails, as Lua
/// raises an error; [`try_set_resource_kvp_int_no_sync`] returns the error instead.
#[doc(alias = "SetResourceKvpIntNoSync")]
#[doc(alias = "SET_RESOURCE_KVP_INT_NO_SYNC")]
#[track_caller]
pub fn set_resource_kvp_int_no_sync(key: impl StrArg, value: i32) {
    ok(try_set_resource_kvp_int_no_sync(key, value))
}

/// Like [`set_resource_kvp_int_no_sync`], but returns the error instead of panicking.
#[doc(alias = "SetResourceKvpIntNoSync")]
pub fn try_set_resource_kvp_int_no_sync(key: impl StrArg, value: i32) -> Result<()> {
    let key = key.to_str_arg();
    NativeCall::new()
        .str_opt(key.as_deref())
        .int(i64::from(value))
        .invoke(0x26AEB707, ResultKind::Void)?;
    Ok(())
}

/// `SetResourceKvpNoSync` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xCF9A2FF).
///
/// Native `SET_RESOURCE_KVP_NO_SYNC` (`0xCF9A2FF`). Panics if the native fails, as Lua
/// raises an error; [`try_set_resource_kvp_no_sync`] returns the error instead.
#[doc(alias = "SetResourceKvpNoSync")]
#[doc(alias = "SET_RESOURCE_KVP_NO_SYNC")]
#[track_caller]
pub fn set_resource_kvp_no_sync(key: impl StrArg, value: impl StrArg) {
    ok(try_set_resource_kvp_no_sync(key, value))
}

/// Like [`set_resource_kvp_no_sync`], but returns the error instead of panicking.
#[doc(alias = "SetResourceKvpNoSync")]
pub fn try_set_resource_kvp_no_sync(key: impl StrArg, value: impl StrArg) -> Result<()> {
    let key = key.to_str_arg();
    let value = value.to_str_arg();
    NativeCall::new()
        .str_opt(key.as_deref())
        .str_opt(value.as_deref())
        .invoke(0xCF9A2FF, ResultKind::Void)?;
    Ok(())
}

/// `SetRoutingBucketEntityLockdownMode` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA0F2201F).
///
/// Native `SET_ROUTING_BUCKET_ENTITY_LOCKDOWN_MODE` (`0xA0F2201F`). Panics if the native fails, as Lua
/// raises an error; [`try_set_routing_bucket_entity_lockdown_mode`] returns the error instead.
#[doc(alias = "SetRoutingBucketEntityLockdownMode")]
#[doc(alias = "SET_ROUTING_BUCKET_ENTITY_LOCKDOWN_MODE")]
#[track_caller]
pub fn set_routing_bucket_entity_lockdown_mode(bucket_id: i32, mode: impl StrArg) {
    ok(try_set_routing_bucket_entity_lockdown_mode(bucket_id, mode))
}

/// Like [`set_routing_bucket_entity_lockdown_mode`], but returns the error instead of panicking.
#[doc(alias = "SetRoutingBucketEntityLockdownMode")]
pub fn try_set_routing_bucket_entity_lockdown_mode(bucket_id: i32, mode: impl StrArg) -> Result<()> {
    let mode = mode.to_str_arg();
    NativeCall::new()
        .int(i64::from(bucket_id))
        .str_opt(mode.as_deref())
        .invoke(0xA0F2201F, ResultKind::Void)?;
    Ok(())
}

/// `SetRoutingBucketPopulationEnabled` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xCE51AC2C).
///
/// Native `SET_ROUTING_BUCKET_POPULATION_ENABLED` (`0xCE51AC2C`). Panics if the native fails, as Lua
/// raises an error; [`try_set_routing_bucket_population_enabled`] returns the error instead.
#[doc(alias = "SetRoutingBucketPopulationEnabled")]
#[doc(alias = "SET_ROUTING_BUCKET_POPULATION_ENABLED")]
#[track_caller]
pub fn set_routing_bucket_population_enabled(bucket_id: i32, mode: bool) {
    ok(try_set_routing_bucket_population_enabled(bucket_id, mode))
}

/// Like [`set_routing_bucket_population_enabled`], but returns the error instead of panicking.
#[doc(alias = "SetRoutingBucketPopulationEnabled")]
pub fn try_set_routing_bucket_population_enabled(bucket_id: i32, mode: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(bucket_id))
        .bool(mode)
        .invoke(0xCE51AC2C, ResultKind::Void)?;
    Ok(())
}

/// `SetStateBagValue` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8D50E33A).
///
/// Native `SET_STATE_BAG_VALUE` (`0x8D50E33A`). Panics if the native fails, as Lua
/// raises an error; [`try_set_state_bag_value`] returns the error instead.
#[doc(alias = "SetStateBagValue")]
#[doc(alias = "SET_STATE_BAG_VALUE")]
#[track_caller]
pub fn set_state_bag_value(bag_name: impl StrArg, key_name: impl StrArg, value_data: impl AsRef<[u8]>, replicated: bool) {
    ok(try_set_state_bag_value(bag_name, key_name, value_data, replicated))
}

/// Like [`set_state_bag_value`], but returns the error instead of panicking.
#[doc(alias = "SetStateBagValue")]
pub fn try_set_state_bag_value(bag_name: impl StrArg, key_name: impl StrArg, value_data: impl AsRef<[u8]>, replicated: bool) -> Result<()> {
    let bag_name = bag_name.to_str_arg();
    let key_name = key_name.to_str_arg();
    let value_data = value_data.as_ref();
    NativeCall::new()
        .str_opt(bag_name.as_deref())
        .str_opt(key_name.as_deref())
        .bytes(value_data)
        .int(value_data.len() as i64)
        .bool(replicated)
        .invoke(0x8D50E33A, ResultKind::Void)?;
    Ok(())
}

/// `SetVehicleAlarm` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x24877D84).
///
/// Native `SET_VEHICLE_ALARM` (`0x24877D84`). Panics if the native fails, as Lua
/// raises an error; [`try_set_vehicle_alarm`] returns the error instead.
#[doc(alias = "SetVehicleAlarm")]
#[doc(alias = "SET_VEHICLE_ALARM")]
#[track_caller]
pub fn set_vehicle_alarm(vehicle: impl EntityArg, state: bool) {
    ok(try_set_vehicle_alarm(vehicle, state))
}

/// Like [`set_vehicle_alarm`], but returns the error instead of panicking.
#[doc(alias = "SetVehicleAlarm")]
pub fn try_set_vehicle_alarm(vehicle: impl EntityArg, state: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .bool(state)
        .invoke(0x24877D84, ResultKind::Void)?;
    Ok(())
}

/// `SetVehicleBodyHealth` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x920C2517).
///
/// Native `SET_VEHICLE_BODY_HEALTH` (`0x920C2517`). Panics if the native fails, as Lua
/// raises an error; [`try_set_vehicle_body_health`] returns the error instead.
#[doc(alias = "SetVehicleBodyHealth")]
#[doc(alias = "SET_VEHICLE_BODY_HEALTH")]
#[track_caller]
pub fn set_vehicle_body_health(vehicle: impl EntityArg, value: f32) {
    ok(try_set_vehicle_body_health(vehicle, value))
}

/// Like [`set_vehicle_body_health`], but returns the error instead of panicking.
#[doc(alias = "SetVehicleBodyHealth")]
pub fn try_set_vehicle_body_health(vehicle: impl EntityArg, value: f32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .float(value)
        .invoke(0x920C2517, ResultKind::Void)?;
    Ok(())
}

/// `SetVehicleColourCombination` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xA557AEAD).
///
/// Native `SET_VEHICLE_COLOUR_COMBINATION` (`0xA557AEAD`). Panics if the native fails, as Lua
/// raises an error; [`try_set_vehicle_colour_combination`] returns the error instead.
#[doc(alias = "SetVehicleColourCombination")]
#[doc(alias = "SET_VEHICLE_COLOUR_COMBINATION")]
#[track_caller]
pub fn set_vehicle_colour_combination(vehicle: impl EntityArg, color_combination: i32) {
    ok(try_set_vehicle_colour_combination(vehicle, color_combination))
}

/// Like [`set_vehicle_colour_combination`], but returns the error instead of panicking.
#[doc(alias = "SetVehicleColourCombination")]
pub fn try_set_vehicle_colour_combination(vehicle: impl EntityArg, color_combination: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(color_combination))
        .invoke(0xA557AEAD, ResultKind::Void)?;
    Ok(())
}

/// `SetVehicleColours` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x57F24253).
///
/// Native `SET_VEHICLE_COLOURS` (`0x57F24253`). Panics if the native fails, as Lua
/// raises an error; [`try_set_vehicle_colours`] returns the error instead.
#[doc(alias = "SetVehicleColours")]
#[doc(alias = "SET_VEHICLE_COLOURS")]
#[track_caller]
pub fn set_vehicle_colours(vehicle: impl EntityArg, color_primary: i32, color_secondary: i32) {
    ok(try_set_vehicle_colours(vehicle, color_primary, color_secondary))
}

/// Like [`set_vehicle_colours`], but returns the error instead of panicking.
#[doc(alias = "SetVehicleColours")]
pub fn try_set_vehicle_colours(vehicle: impl EntityArg, color_primary: i32, color_secondary: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(color_primary))
        .int(i64::from(color_secondary))
        .invoke(0x57F24253, ResultKind::Void)?;
    Ok(())
}

/// `SetVehicleCustomPrimaryColour` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8DF9F9BC).
///
/// Native `SET_VEHICLE_CUSTOM_PRIMARY_COLOUR` (`0x8DF9F9BC`). Panics if the native fails, as Lua
/// raises an error; [`try_set_vehicle_custom_primary_colour`] returns the error instead.
#[doc(alias = "SetVehicleCustomPrimaryColour")]
#[doc(alias = "SET_VEHICLE_CUSTOM_PRIMARY_COLOUR")]
#[track_caller]
pub fn set_vehicle_custom_primary_colour(vehicle: impl EntityArg, r: i32, g: i32, b: i32) {
    ok(try_set_vehicle_custom_primary_colour(vehicle, r, g, b))
}

/// Like [`set_vehicle_custom_primary_colour`], but returns the error instead of panicking.
#[doc(alias = "SetVehicleCustomPrimaryColour")]
pub fn try_set_vehicle_custom_primary_colour(vehicle: impl EntityArg, r: i32, g: i32, b: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(r))
        .int(i64::from(g))
        .int(i64::from(b))
        .invoke(0x8DF9F9BC, ResultKind::Void)?;
    Ok(())
}

/// `SetVehicleCustomSecondaryColour` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x9D77259E).
///
/// Native `SET_VEHICLE_CUSTOM_SECONDARY_COLOUR` (`0x9D77259E`). Panics if the native fails, as Lua
/// raises an error; [`try_set_vehicle_custom_secondary_colour`] returns the error instead.
#[doc(alias = "SetVehicleCustomSecondaryColour")]
#[doc(alias = "SET_VEHICLE_CUSTOM_SECONDARY_COLOUR")]
#[track_caller]
pub fn set_vehicle_custom_secondary_colour(vehicle: impl EntityArg, r: i32, g: i32, b: i32) {
    ok(try_set_vehicle_custom_secondary_colour(vehicle, r, g, b))
}

/// Like [`set_vehicle_custom_secondary_colour`], but returns the error instead of panicking.
#[doc(alias = "SetVehicleCustomSecondaryColour")]
pub fn try_set_vehicle_custom_secondary_colour(vehicle: impl EntityArg, r: i32, g: i32, b: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(r))
        .int(i64::from(g))
        .int(i64::from(b))
        .invoke(0x9D77259E, ResultKind::Void)?;
    Ok(())
}

/// `SetVehicleDirtLevel` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x2B39128B).
///
/// Native `SET_VEHICLE_DIRT_LEVEL` (`0x2B39128B`). Panics if the native fails, as Lua
/// raises an error; [`try_set_vehicle_dirt_level`] returns the error instead.
#[doc(alias = "SetVehicleDirtLevel")]
#[doc(alias = "SET_VEHICLE_DIRT_LEVEL")]
#[track_caller]
pub fn set_vehicle_dirt_level(vehicle: impl EntityArg, dirt_level: f32) {
    ok(try_set_vehicle_dirt_level(vehicle, dirt_level))
}

/// Like [`set_vehicle_dirt_level`], but returns the error instead of panicking.
#[doc(alias = "SetVehicleDirtLevel")]
pub fn try_set_vehicle_dirt_level(vehicle: impl EntityArg, dirt_level: f32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .float(dirt_level)
        .invoke(0x2B39128B, ResultKind::Void)?;
    Ok(())
}

/// `SetVehicleDoorBroken` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8147FEA7).
///
/// Native `SET_VEHICLE_DOOR_BROKEN` (`0x8147FEA7`). Panics if the native fails, as Lua
/// raises an error; [`try_set_vehicle_door_broken`] returns the error instead.
#[doc(alias = "SetVehicleDoorBroken")]
#[doc(alias = "SET_VEHICLE_DOOR_BROKEN")]
#[track_caller]
pub fn set_vehicle_door_broken(vehicle: impl EntityArg, door_index: i32, delete_door: bool) {
    ok(try_set_vehicle_door_broken(vehicle, door_index, delete_door))
}

/// Like [`set_vehicle_door_broken`], but returns the error instead of panicking.
#[doc(alias = "SetVehicleDoorBroken")]
pub fn try_set_vehicle_door_broken(vehicle: impl EntityArg, door_index: i32, delete_door: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(door_index))
        .bool(delete_door)
        .invoke(0x8147FEA7, ResultKind::Void)?;
    Ok(())
}

/// `SetVehicleDoorsLocked` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x4CDD35D0).
///
/// Native `SET_VEHICLE_DOORS_LOCKED` (`0x4CDD35D0`). Panics if the native fails, as Lua
/// raises an error; [`try_set_vehicle_doors_locked`] returns the error instead.
#[doc(alias = "SetVehicleDoorsLocked")]
#[doc(alias = "SET_VEHICLE_DOORS_LOCKED")]
#[track_caller]
pub fn set_vehicle_doors_locked(vehicle: impl EntityArg, door_lock_status: i32) {
    ok(try_set_vehicle_doors_locked(vehicle, door_lock_status))
}

/// Like [`set_vehicle_doors_locked`], but returns the error instead of panicking.
#[doc(alias = "SetVehicleDoorsLocked")]
pub fn try_set_vehicle_doors_locked(vehicle: impl EntityArg, door_lock_status: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(door_lock_status))
        .invoke(0x4CDD35D0, ResultKind::Void)?;
    Ok(())
}

/// `SetVehicleNumberPlateText` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x400F9556).
///
/// Native `SET_VEHICLE_NUMBER_PLATE_TEXT` (`0x400F9556`). Panics if the native fails, as Lua
/// raises an error; [`try_set_vehicle_number_plate_text`] returns the error instead.
#[doc(alias = "SetVehicleNumberPlateText")]
#[doc(alias = "SET_VEHICLE_NUMBER_PLATE_TEXT")]
#[track_caller]
pub fn set_vehicle_number_plate_text(vehicle: impl EntityArg, plate_text: impl StrArg) {
    ok(try_set_vehicle_number_plate_text(vehicle, plate_text))
}

/// Like [`set_vehicle_number_plate_text`], but returns the error instead of panicking.
#[doc(alias = "SetVehicleNumberPlateText")]
pub fn try_set_vehicle_number_plate_text(vehicle: impl EntityArg, plate_text: impl StrArg) -> Result<()> {
    let plate_text = plate_text.to_str_arg();
    NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .str_opt(plate_text.as_deref())
        .invoke(0x400F9556, ResultKind::Void)?;
    Ok(())
}

/// `StartFindKvp` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xDD379006).
///
/// Native `START_FIND_KVP` (`0xDD379006`). Panics if the native fails, as Lua
/// raises an error; [`try_start_find_kvp`] returns the error instead.
#[doc(alias = "StartFindKvp")]
#[doc(alias = "START_FIND_KVP")]
#[track_caller]
pub fn start_find_kvp(prefix: impl StrArg) -> i32 {
    ok(try_start_find_kvp(prefix))
}

/// Like [`start_find_kvp`], but returns the error instead of panicking.
#[doc(alias = "StartFindKvp")]
pub fn try_start_find_kvp(prefix: impl StrArg) -> Result<i32> {
    let prefix = prefix.to_str_arg();
    let results = NativeCall::new()
        .str_opt(prefix.as_deref())
        .invoke(0xDD379006, ResultKind::Int)?;
    Ok(results.int(0))
}

/// `StartResource` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x29B440DC).
///
/// Native `START_RESOURCE` (`0x29B440DC`). Panics if the native fails, as Lua
/// raises an error; [`try_start_resource`] returns the error instead.
#[doc(alias = "StartResource")]
#[doc(alias = "START_RESOURCE")]
#[track_caller]
pub fn start_resource(resource_name: impl StrArg) -> bool {
    ok(try_start_resource(resource_name))
}

/// Like [`start_resource`], but returns the error instead of panicking.
#[doc(alias = "StartResource")]
pub fn try_start_resource(resource_name: impl StrArg) -> Result<bool> {
    let resource_name = resource_name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(resource_name.as_deref())
        .invoke(0x29B440DC, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `StateBagHasKey` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x12A330).
///
/// Native `STATE_BAG_HAS_KEY` (`0x12A330`). Panics if the native fails, as Lua
/// raises an error; [`try_state_bag_has_key`] returns the error instead.
#[doc(alias = "StateBagHasKey")]
#[doc(alias = "STATE_BAG_HAS_KEY")]
#[track_caller]
pub fn state_bag_has_key(bag_name: impl StrArg, key: impl StrArg) -> bool {
    ok(try_state_bag_has_key(bag_name, key))
}

/// Like [`state_bag_has_key`], but returns the error instead of panicking.
#[doc(alias = "StateBagHasKey")]
pub fn try_state_bag_has_key(bag_name: impl StrArg, key: impl StrArg) -> Result<bool> {
    let bag_name = bag_name.to_str_arg();
    let key = key.to_str_arg();
    let results = NativeCall::new()
        .str_opt(bag_name.as_deref())
        .str_opt(key.as_deref())
        .invoke(0x12A330, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `StopResource` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x21783161).
///
/// Native `STOP_RESOURCE` (`0x21783161`). Panics if the native fails, as Lua
/// raises an error; [`try_stop_resource`] returns the error instead.
#[doc(alias = "StopResource")]
#[doc(alias = "STOP_RESOURCE")]
#[track_caller]
pub fn stop_resource(resource_name: impl StrArg) -> bool {
    ok(try_stop_resource(resource_name))
}

/// Like [`stop_resource`], but returns the error instead of panicking.
#[doc(alias = "StopResource")]
pub fn try_stop_resource(resource_name: impl StrArg) -> Result<bool> {
    let resource_name = resource_name.to_str_arg();
    let results = NativeCall::new()
        .str_opt(resource_name.as_deref())
        .invoke(0x21783161, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `TaskCombatPed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xCB0D8932).
///
/// Native `TASK_COMBAT_PED` (`0xCB0D8932`). Panics if the native fails, as Lua
/// raises an error; [`try_task_combat_ped`] returns the error instead.
#[doc(alias = "TaskCombatPed")]
#[doc(alias = "TASK_COMBAT_PED")]
#[track_caller]
pub fn task_combat_ped(ped: impl EntityArg, target_ped: impl EntityArg, p2: i32, p3: i32) {
    ok(try_task_combat_ped(ped, target_ped, p2, p3))
}

/// Like [`task_combat_ped`], but returns the error instead of panicking.
#[doc(alias = "TaskCombatPed")]
pub fn try_task_combat_ped(ped: impl EntityArg, target_ped: impl EntityArg, p2: i32, p3: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(target_ped.to_handle()))
        .int(i64::from(p2))
        .int(i64::from(p3))
        .invoke(0xCB0D8932, ResultKind::Void)?;
    Ok(())
}

/// `TaskDriveBy` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x2B84D1C4).
///
/// Native `TASK_DRIVE_BY` (`0x2B84D1C4`). Panics if the native fails, as Lua
/// raises an error; [`try_task_drive_by`] returns the error instead.
#[doc(alias = "TaskDriveBy")]
#[doc(alias = "TASK_DRIVE_BY")]
#[track_caller]
pub fn task_drive_by(driver_ped: impl EntityArg, target_ped: impl EntityArg, target_vehicle: impl EntityArg, target_x: f32, target_y: f32, target_z: f32, distance_to_shoot: f32, ped_accuracy: i32, p8: bool, firing_pattern: impl HashArg) {
    ok(try_task_drive_by(driver_ped, target_ped, target_vehicle, target_x, target_y, target_z, distance_to_shoot, ped_accuracy, p8, firing_pattern))
}

/// Like [`task_drive_by`], but returns the error instead of panicking.
#[doc(alias = "TaskDriveBy")]
pub fn try_task_drive_by(driver_ped: impl EntityArg, target_ped: impl EntityArg, target_vehicle: impl EntityArg, target_x: f32, target_y: f32, target_z: f32, distance_to_shoot: f32, ped_accuracy: i32, p8: bool, firing_pattern: impl HashArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(driver_ped.to_handle()))
        .int(i64::from(target_ped.to_handle()))
        .int(i64::from(target_vehicle.to_handle()))
        .float(target_x)
        .float(target_y)
        .float(target_z)
        .float(distance_to_shoot)
        .int(i64::from(ped_accuracy))
        .bool(p8)
        .int(i64::from(firing_pattern.to_hash() as i32))
        .invoke(0x2B84D1C4, ResultKind::Void)?;
    Ok(())
}

/// `TaskEnterVehicle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xB8689B4E).
///
/// Native `TASK_ENTER_VEHICLE` (`0xB8689B4E`). Panics if the native fails, as Lua
/// raises an error; [`try_task_enter_vehicle`] returns the error instead.
#[doc(alias = "TaskEnterVehicle")]
#[doc(alias = "TASK_ENTER_VEHICLE")]
#[track_caller]
pub fn task_enter_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, timeout: i32, seat_index: i32, speed: f32, flag: i32, p6: i32) {
    ok(try_task_enter_vehicle(ped, vehicle, timeout, seat_index, speed, flag, p6))
}

/// Like [`task_enter_vehicle`], but returns the error instead of panicking.
#[doc(alias = "TaskEnterVehicle")]
pub fn try_task_enter_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, timeout: i32, seat_index: i32, speed: f32, flag: i32, p6: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(timeout))
        .int(i64::from(seat_index))
        .float(speed)
        .int(i64::from(flag))
        .int(i64::from(p6))
        .invoke(0xB8689B4E, ResultKind::Void)?;
    Ok(())
}

/// `TaskEveryoneLeaveVehicle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xC1971F30).
///
/// Native `TASK_EVERYONE_LEAVE_VEHICLE` (`0xC1971F30`). Panics if the native fails, as Lua
/// raises an error; [`try_task_everyone_leave_vehicle`] returns the error instead.
#[doc(alias = "TaskEveryoneLeaveVehicle")]
#[doc(alias = "TASK_EVERYONE_LEAVE_VEHICLE")]
#[track_caller]
pub fn task_everyone_leave_vehicle(vehicle: impl EntityArg) {
    ok(try_task_everyone_leave_vehicle(vehicle))
}

/// Like [`task_everyone_leave_vehicle`], but returns the error instead of panicking.
#[doc(alias = "TaskEveryoneLeaveVehicle")]
pub fn try_task_everyone_leave_vehicle(vehicle: impl EntityArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(vehicle.to_handle()))
        .invoke(0xC1971F30, ResultKind::Void)?;
    Ok(())
}

/// `TaskGoStraightToCoord` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x80A9E7A7).
///
/// Native `TASK_GO_STRAIGHT_TO_COORD` (`0x80A9E7A7`). Panics if the native fails, as Lua
/// raises an error; [`try_task_go_straight_to_coord`] returns the error instead.
#[doc(alias = "TaskGoStraightToCoord")]
#[doc(alias = "TASK_GO_STRAIGHT_TO_COORD")]
#[track_caller]
pub fn task_go_straight_to_coord(ped: impl EntityArg, x: f32, y: f32, z: f32, speed: f32, timeout: i32, target_heading: f32, distance_to_slide: f32) {
    ok(try_task_go_straight_to_coord(ped, x, y, z, speed, timeout, target_heading, distance_to_slide))
}

/// Like [`task_go_straight_to_coord`], but returns the error instead of panicking.
#[doc(alias = "TaskGoStraightToCoord")]
pub fn try_task_go_straight_to_coord(ped: impl EntityArg, x: f32, y: f32, z: f32, speed: f32, timeout: i32, target_heading: f32, distance_to_slide: f32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .float(x)
        .float(y)
        .float(z)
        .float(speed)
        .int(i64::from(timeout))
        .float(target_heading)
        .float(distance_to_slide)
        .invoke(0x80A9E7A7, ResultKind::Void)?;
    Ok(())
}

/// `TaskGoToCoordAnyMeans` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xF91DF93B).
///
/// Native `TASK_GO_TO_COORD_ANY_MEANS` (`0xF91DF93B`). Panics if the native fails, as Lua
/// raises an error; [`try_task_go_to_coord_any_means`] returns the error instead.
#[doc(alias = "TaskGoToCoordAnyMeans")]
#[doc(alias = "TASK_GO_TO_COORD_ANY_MEANS")]
#[track_caller]
pub fn task_go_to_coord_any_means(ped: impl EntityArg, x: f32, y: f32, z: f32, f_move_blend_ratio: f32, vehicle: impl EntityArg, b_use_long_range_vehicle_pathing: bool, driving_flags: i32, f_max_range_to_shoot_targets: f32) {
    ok(try_task_go_to_coord_any_means(ped, x, y, z, f_move_blend_ratio, vehicle, b_use_long_range_vehicle_pathing, driving_flags, f_max_range_to_shoot_targets))
}

/// Like [`task_go_to_coord_any_means`], but returns the error instead of panicking.
#[doc(alias = "TaskGoToCoordAnyMeans")]
pub fn try_task_go_to_coord_any_means(ped: impl EntityArg, x: f32, y: f32, z: f32, f_move_blend_ratio: f32, vehicle: impl EntityArg, b_use_long_range_vehicle_pathing: bool, driving_flags: i32, f_max_range_to_shoot_targets: f32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .float(x)
        .float(y)
        .float(z)
        .float(f_move_blend_ratio)
        .int(i64::from(vehicle.to_handle()))
        .bool(b_use_long_range_vehicle_pathing)
        .int(i64::from(driving_flags))
        .float(f_max_range_to_shoot_targets)
        .invoke(0xF91DF93B, ResultKind::Void)?;
    Ok(())
}

/// `TaskGoToEntity` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x374827C2).
///
/// Native `TASK_GO_TO_ENTITY` (`0x374827C2`). Panics if the native fails, as Lua
/// raises an error; [`try_task_go_to_entity`] returns the error instead.
#[doc(alias = "TaskGoToEntity")]
#[doc(alias = "TASK_GO_TO_ENTITY")]
#[track_caller]
pub fn task_go_to_entity(entity: impl EntityArg, target: impl EntityArg, duration: i32, distance: f32, speed: f32, p5: f32, p6: i32) {
    ok(try_task_go_to_entity(entity, target, duration, distance, speed, p5, p6))
}

/// Like [`task_go_to_entity`], but returns the error instead of panicking.
#[doc(alias = "TaskGoToEntity")]
pub fn try_task_go_to_entity(entity: impl EntityArg, target: impl EntityArg, duration: i32, distance: f32, speed: f32, p5: f32, p6: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .int(i64::from(target.to_handle()))
        .int(i64::from(duration))
        .float(distance)
        .float(speed)
        .float(p5)
        .int(i64::from(p6))
        .invoke(0x374827C2, ResultKind::Void)?;
    Ok(())
}

/// `TaskHandsUp` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8DCC19C5).
///
/// Native `TASK_HANDS_UP` (`0x8DCC19C5`). Panics if the native fails, as Lua
/// raises an error; [`try_task_hands_up`] returns the error instead.
#[doc(alias = "TaskHandsUp")]
#[doc(alias = "TASK_HANDS_UP")]
#[track_caller]
pub fn task_hands_up(ped: impl EntityArg, duration: i32, facing_ped: impl EntityArg, p3: i32, p4: bool) {
    ok(try_task_hands_up(ped, duration, facing_ped, p3, p4))
}

/// Like [`task_hands_up`], but returns the error instead of panicking.
#[doc(alias = "TaskHandsUp")]
pub fn try_task_hands_up(ped: impl EntityArg, duration: i32, facing_ped: impl EntityArg, p3: i32, p4: bool) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(duration))
        .int(i64::from(facing_ped.to_handle()))
        .int(i64::from(p3))
        .bool(p4)
        .invoke(0x8DCC19C5, ResultKind::Void)?;
    Ok(())
}

/// `TaskLeaveAnyVehicle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xDBDD79FA).
///
/// Native `TASK_LEAVE_ANY_VEHICLE` (`0xDBDD79FA`). Panics if the native fails, as Lua
/// raises an error; [`try_task_leave_any_vehicle`] returns the error instead.
#[doc(alias = "TaskLeaveAnyVehicle")]
#[doc(alias = "TASK_LEAVE_ANY_VEHICLE")]
#[track_caller]
pub fn task_leave_any_vehicle(ped: impl EntityArg, p1: i32, flags: i32) {
    ok(try_task_leave_any_vehicle(ped, p1, flags))
}

/// Like [`task_leave_any_vehicle`], but returns the error instead of panicking.
#[doc(alias = "TaskLeaveAnyVehicle")]
pub fn try_task_leave_any_vehicle(ped: impl EntityArg, p1: i32, flags: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(p1))
        .int(i64::from(flags))
        .invoke(0xDBDD79FA, ResultKind::Void)?;
    Ok(())
}

/// `TaskLeaveVehicle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x7B1141C6).
///
/// Native `TASK_LEAVE_VEHICLE` (`0x7B1141C6`). Panics if the native fails, as Lua
/// raises an error; [`try_task_leave_vehicle`] returns the error instead.
#[doc(alias = "TaskLeaveVehicle")]
#[doc(alias = "TASK_LEAVE_VEHICLE")]
#[track_caller]
pub fn task_leave_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, flags: i32) {
    ok(try_task_leave_vehicle(ped, vehicle, flags))
}

/// Like [`task_leave_vehicle`], but returns the error instead of panicking.
#[doc(alias = "TaskLeaveVehicle")]
pub fn try_task_leave_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, flags: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(flags))
        .invoke(0x7B1141C6, ResultKind::Void)?;
    Ok(())
}

/// `TaskPlayAnim` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x5AB552C6).
///
/// Native `TASK_PLAY_ANIM` (`0x5AB552C6`). Panics if the native fails, as Lua
/// raises an error; [`try_task_play_anim`] returns the error instead.
#[doc(alias = "TaskPlayAnim")]
#[doc(alias = "TASK_PLAY_ANIM")]
#[track_caller]
pub fn task_play_anim(ped: impl EntityArg, anim_dictionary: impl StrArg, animation_name: impl StrArg, blend_in_speed: f32, blend_out_speed: f32, duration: i32, flag: i32, playback_rate: f32, lock_x: bool, lock_y: bool, lock_z: bool) {
    ok(try_task_play_anim(ped, anim_dictionary, animation_name, blend_in_speed, blend_out_speed, duration, flag, playback_rate, lock_x, lock_y, lock_z))
}

/// Like [`task_play_anim`], but returns the error instead of panicking.
#[doc(alias = "TaskPlayAnim")]
pub fn try_task_play_anim(ped: impl EntityArg, anim_dictionary: impl StrArg, animation_name: impl StrArg, blend_in_speed: f32, blend_out_speed: f32, duration: i32, flag: i32, playback_rate: f32, lock_x: bool, lock_y: bool, lock_z: bool) -> Result<()> {
    let anim_dictionary = anim_dictionary.to_str_arg();
    let animation_name = animation_name.to_str_arg();
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .str_opt(anim_dictionary.as_deref())
        .str_opt(animation_name.as_deref())
        .float(blend_in_speed)
        .float(blend_out_speed)
        .int(i64::from(duration))
        .int(i64::from(flag))
        .float(playback_rate)
        .bool(lock_x)
        .bool(lock_y)
        .bool(lock_z)
        .invoke(0x5AB552C6, ResultKind::Void)?;
    Ok(())
}

/// `TaskPlayAnimAdvanced` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x3DDEB0E6).
///
/// Native `TASK_PLAY_ANIM_ADVANCED` (`0x3DDEB0E6`). Panics if the native fails, as Lua
/// raises an error; [`try_task_play_anim_advanced`] returns the error instead.
#[doc(alias = "TaskPlayAnimAdvanced")]
#[doc(alias = "TASK_PLAY_ANIM_ADVANCED")]
#[track_caller]
pub fn task_play_anim_advanced(ped: impl EntityArg, anim_dictionary: impl StrArg, animation_name: impl StrArg, pos_x: f32, pos_y: f32, pos_z: f32, rot_x: f32, rot_y: f32, rot_z: f32, blend_in_speed: f32, blend_out_speed: f32, duration: i32, flag: i32, anim_time: f32, p14: i32, p15: i32) {
    ok(try_task_play_anim_advanced(ped, anim_dictionary, animation_name, pos_x, pos_y, pos_z, rot_x, rot_y, rot_z, blend_in_speed, blend_out_speed, duration, flag, anim_time, p14, p15))
}

/// Like [`task_play_anim_advanced`], but returns the error instead of panicking.
#[doc(alias = "TaskPlayAnimAdvanced")]
pub fn try_task_play_anim_advanced(ped: impl EntityArg, anim_dictionary: impl StrArg, animation_name: impl StrArg, pos_x: f32, pos_y: f32, pos_z: f32, rot_x: f32, rot_y: f32, rot_z: f32, blend_in_speed: f32, blend_out_speed: f32, duration: i32, flag: i32, anim_time: f32, p14: i32, p15: i32) -> Result<()> {
    let anim_dictionary = anim_dictionary.to_str_arg();
    let animation_name = animation_name.to_str_arg();
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .str_opt(anim_dictionary.as_deref())
        .str_opt(animation_name.as_deref())
        .float(pos_x)
        .float(pos_y)
        .float(pos_z)
        .float(rot_x)
        .float(rot_y)
        .float(rot_z)
        .float(blend_in_speed)
        .float(blend_out_speed)
        .int(i64::from(duration))
        .int(i64::from(flag))
        .float(anim_time)
        .int(i64::from(p14))
        .int(i64::from(p15))
        .invoke(0x3DDEB0E6, ResultKind::Void)?;
    Ok(())
}

/// `TaskReactAndFleePed` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x8A632BD8).
///
/// Native `TASK_REACT_AND_FLEE_PED` (`0x8A632BD8`). Panics if the native fails, as Lua
/// raises an error; [`try_task_react_and_flee_ped`] returns the error instead.
#[doc(alias = "TaskReactAndFleePed")]
#[doc(alias = "TASK_REACT_AND_FLEE_PED")]
#[track_caller]
pub fn task_react_and_flee_ped(ped: impl EntityArg, flee_target: impl EntityArg) {
    ok(try_task_react_and_flee_ped(ped, flee_target))
}

/// Like [`task_react_and_flee_ped`], but returns the error instead of panicking.
#[doc(alias = "TaskReactAndFleePed")]
pub fn try_task_react_and_flee_ped(ped: impl EntityArg, flee_target: impl EntityArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(flee_target.to_handle()))
        .invoke(0x8A632BD8, ResultKind::Void)?;
    Ok(())
}

/// `TaskShootAtCoord` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x601C22E3).
///
/// Native `TASK_SHOOT_AT_COORD` (`0x601C22E3`). Panics if the native fails, as Lua
/// raises an error; [`try_task_shoot_at_coord`] returns the error instead.
#[doc(alias = "TaskShootAtCoord")]
#[doc(alias = "TASK_SHOOT_AT_COORD")]
#[track_caller]
pub fn task_shoot_at_coord(ped: impl EntityArg, x: f32, y: f32, z: f32, duration: i32, firing_pattern: impl HashArg) {
    ok(try_task_shoot_at_coord(ped, x, y, z, duration, firing_pattern))
}

/// Like [`task_shoot_at_coord`], but returns the error instead of panicking.
#[doc(alias = "TaskShootAtCoord")]
pub fn try_task_shoot_at_coord(ped: impl EntityArg, x: f32, y: f32, z: f32, duration: i32, firing_pattern: impl HashArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .float(x)
        .float(y)
        .float(z)
        .int(i64::from(duration))
        .int(i64::from(firing_pattern.to_hash() as i32))
        .invoke(0x601C22E3, ResultKind::Void)?;
    Ok(())
}

/// `TaskShootAtEntity` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0xAC0631C9).
///
/// Native `TASK_SHOOT_AT_ENTITY` (`0xAC0631C9`). Panics if the native fails, as Lua
/// raises an error; [`try_task_shoot_at_entity`] returns the error instead.
#[doc(alias = "TaskShootAtEntity")]
#[doc(alias = "TASK_SHOOT_AT_ENTITY")]
#[track_caller]
pub fn task_shoot_at_entity(entity: impl EntityArg, target: impl EntityArg, duration: i32, firing_pattern: impl HashArg) {
    ok(try_task_shoot_at_entity(entity, target, duration, firing_pattern))
}

/// Like [`task_shoot_at_entity`], but returns the error instead of panicking.
#[doc(alias = "TaskShootAtEntity")]
pub fn try_task_shoot_at_entity(entity: impl EntityArg, target: impl EntityArg, duration: i32, firing_pattern: impl HashArg) -> Result<()> {
    NativeCall::new()
        .int(i64::from(entity.to_handle()))
        .int(i64::from(target.to_handle()))
        .int(i64::from(duration))
        .int(i64::from(firing_pattern.to_hash() as i32))
        .invoke(0xAC0631C9, ResultKind::Void)?;
    Ok(())
}

/// `TaskWarpPedIntoVehicle` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x65D4A35D).
///
/// Native `TASK_WARP_PED_INTO_VEHICLE` (`0x65D4A35D`). Panics if the native fails, as Lua
/// raises an error; [`try_task_warp_ped_into_vehicle`] returns the error instead.
#[doc(alias = "TaskWarpPedIntoVehicle")]
#[doc(alias = "TASK_WARP_PED_INTO_VEHICLE")]
#[track_caller]
pub fn task_warp_ped_into_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, seat_index: i32) {
    ok(try_task_warp_ped_into_vehicle(ped, vehicle, seat_index))
}

/// Like [`task_warp_ped_into_vehicle`], but returns the error instead of panicking.
#[doc(alias = "TaskWarpPedIntoVehicle")]
pub fn try_task_warp_ped_into_vehicle(ped: impl EntityArg, vehicle: impl EntityArg, seat_index: i32) -> Result<()> {
    NativeCall::new()
        .int(i64::from(ped.to_handle()))
        .int(i64::from(vehicle.to_handle()))
        .int(i64::from(seat_index))
        .invoke(0x65D4A35D, ResultKind::Void)?;
    Ok(())
}

/// `TempBanPlayer` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x1E35DBBA).
///
/// Native `TEMP_BAN_PLAYER` (`0x1E35DBBA`). Panics if the native fails, as Lua
/// raises an error; [`try_temp_ban_player`] returns the error instead.
#[doc(alias = "TempBanPlayer")]
#[doc(alias = "TEMP_BAN_PLAYER")]
#[track_caller]
pub fn temp_ban_player(player_src: impl StrArg, reason: impl StrArg) {
    ok(try_temp_ban_player(player_src, reason))
}

/// Like [`temp_ban_player`], but returns the error instead of panicking.
#[doc(alias = "TempBanPlayer")]
pub fn try_temp_ban_player(player_src: impl StrArg, reason: impl StrArg) -> Result<()> {
    let player_src = player_src.to_str_arg();
    let reason = reason.to_str_arg();
    NativeCall::new()
        .str_opt(player_src.as_deref())
        .str_opt(reason.as_deref())
        .invoke(0x1E35DBBA, ResultKind::Void)?;
    Ok(())
}

/// `TriggerClientEventInternal` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x2F7A49E6).
///
/// Native `TRIGGER_CLIENT_EVENT_INTERNAL` (`0x2F7A49E6`). Panics if the native fails, as Lua
/// raises an error; [`try_trigger_client_event_internal`] returns the error instead.
#[doc(alias = "TriggerClientEventInternal")]
#[doc(alias = "TRIGGER_CLIENT_EVENT_INTERNAL")]
#[track_caller]
pub fn trigger_client_event_internal(event_name: impl StrArg, event_target: impl StrArg, event_payload: impl AsRef<[u8]>) {
    ok(try_trigger_client_event_internal(event_name, event_target, event_payload))
}

/// Like [`trigger_client_event_internal`], but returns the error instead of panicking.
#[doc(alias = "TriggerClientEventInternal")]
pub fn try_trigger_client_event_internal(event_name: impl StrArg, event_target: impl StrArg, event_payload: impl AsRef<[u8]>) -> Result<()> {
    let event_name = event_name.to_str_arg();
    let event_target = event_target.to_str_arg();
    let event_payload = event_payload.as_ref();
    NativeCall::new()
        .str_opt(event_name.as_deref())
        .str_opt(event_target.as_deref())
        .bytes(event_payload)
        .int(event_payload.len() as i64)
        .invoke(0x2F7A49E6, ResultKind::Void)?;
    Ok(())
}

/// `TriggerEventInternal` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x91310870).
///
/// Native `TRIGGER_EVENT_INTERNAL` (`0x91310870`). Panics if the native fails, as Lua
/// raises an error; [`try_trigger_event_internal`] returns the error instead.
#[doc(alias = "TriggerEventInternal")]
#[doc(alias = "TRIGGER_EVENT_INTERNAL")]
#[track_caller]
pub fn trigger_event_internal(event_name: impl StrArg, event_payload: impl AsRef<[u8]>) {
    ok(try_trigger_event_internal(event_name, event_payload))
}

/// Like [`trigger_event_internal`], but returns the error instead of panicking.
#[doc(alias = "TriggerEventInternal")]
pub fn try_trigger_event_internal(event_name: impl StrArg, event_payload: impl AsRef<[u8]>) -> Result<()> {
    let event_name = event_name.to_str_arg();
    let event_payload = event_payload.as_ref();
    NativeCall::new()
        .str_opt(event_name.as_deref())
        .bytes(event_payload)
        .int(event_payload.len() as i64)
        .invoke(0x91310870, ResultKind::Void)?;
    Ok(())
}

/// `TriggerLatentClientEventInternal` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x70B35890).
///
/// Native `TRIGGER_LATENT_CLIENT_EVENT_INTERNAL` (`0x70B35890`). Panics if the native fails, as Lua
/// raises an error; [`try_trigger_latent_client_event_internal`] returns the error instead.
#[doc(alias = "TriggerLatentClientEventInternal")]
#[doc(alias = "TRIGGER_LATENT_CLIENT_EVENT_INTERNAL")]
#[track_caller]
pub fn trigger_latent_client_event_internal(event_name: impl StrArg, event_target: impl StrArg, event_payload: impl AsRef<[u8]>, bps: i32) {
    ok(try_trigger_latent_client_event_internal(event_name, event_target, event_payload, bps))
}

/// Like [`trigger_latent_client_event_internal`], but returns the error instead of panicking.
#[doc(alias = "TriggerLatentClientEventInternal")]
pub fn try_trigger_latent_client_event_internal(event_name: impl StrArg, event_target: impl StrArg, event_payload: impl AsRef<[u8]>, bps: i32) -> Result<()> {
    let event_name = event_name.to_str_arg();
    let event_target = event_target.to_str_arg();
    let event_payload = event_payload.as_ref();
    NativeCall::new()
        .str_opt(event_name.as_deref())
        .str_opt(event_target.as_deref())
        .bytes(event_payload)
        .int(event_payload.len() as i64)
        .int(i64::from(bps))
        .invoke(0x70B35890, ResultKind::Void)?;
    Ok(())
}

/// `VerifyPasswordHash` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x2E310ACD).
///
/// Native `VERIFY_PASSWORD_HASH` (`0x2E310ACD`). Panics if the native fails, as Lua
/// raises an error; [`try_verify_password_hash`] returns the error instead.
#[doc(alias = "VerifyPasswordHash")]
#[doc(alias = "VERIFY_PASSWORD_HASH")]
#[track_caller]
pub fn verify_password_hash(password: impl StrArg, hash: impl StrArg) -> bool {
    ok(try_verify_password_hash(password, hash))
}

/// Like [`verify_password_hash`], but returns the error instead of panicking.
#[doc(alias = "VerifyPasswordHash")]
pub fn try_verify_password_hash(password: impl StrArg, hash: impl StrArg) -> Result<bool> {
    let password = password.to_str_arg();
    let hash = hash.to_str_arg();
    let results = NativeCall::new()
        .str_opt(password.as_deref())
        .str_opt(hash.as_deref())
        .invoke(0x2E310ACD, ResultKind::Int)?;
    Ok(results.bool(0))
}

/// `WasEventCanceled` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x58382A19).
///
/// Native `WAS_EVENT_CANCELED` (`0x58382A19`). Panics if the native fails, as Lua
/// raises an error; [`try_was_event_canceled`] returns the error instead.
#[doc(alias = "WasEventCanceled")]
#[doc(alias = "WAS_EVENT_CANCELED")]
#[track_caller]
pub fn was_event_canceled() -> bool {
    ok(try_was_event_canceled())
}

/// Like [`was_event_canceled`], but returns the error instead of panicking.
#[doc(alias = "WasEventCanceled")]
pub fn try_was_event_canceled() -> Result<bool> {
    let results = NativeCall::new()
        .invoke(0x58382A19, ResultKind::Int)?;
    Ok(results.bool(0))
}
