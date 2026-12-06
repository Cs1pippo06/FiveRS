//! Natives of the `server` API set.
//!
//! Written by `native-gen` (tools/native-gen) from the Cfx.re native
//! declarations. Do not edit: run the generator again.
//!
//! Each native has a function that panics if the native fails, as Lua
//! raises an error, and a `try_` function that returns the error. The
//! parameters and results are those of the Lua functions; the Lua name
//! of each function is a search alias of the documentation.

// The descriptions come from the native documentation, which is not
// written for rustdoc.
#![allow(rustdoc::all)]
#![allow(clippy::doc_lazy_continuation, clippy::doc_overindented_list_items)]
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


/// Adds a rectangular blip for the specified coordinates/area.
///
/// It is recommended to use [SET_BLIP_ROTATION](#\_0xF87683CDF73C3F6E) and [SET_BLIP_COLOUR](#\_0x03D7FB09E75D6B7E) to make the blip not rotate along with the camera.
///
/// By default, the blip will show as a *regular* blip with the specified color/sprite if it is outside of the minimap view.
///
/// (Native name is *likely* to actually be ADD_BLIP_FOR_AREA, but due to the usual reasons this can't be confirmed)
///
/// # Parameters
///
/// - `x`: The X coordinate of the center of the blip.
/// - `y`: The Y coordinate of the center of the blip.
/// - `z`: The Z coordinate of the center of the blip.
/// - `width`: The width of the blip.
/// - `height`: The height of the blip.
///
/// # Returns
///
/// A handle to the blip.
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

/// Creates a blip for the specified coordinates. You can use `SET_BLIP_` natives to change the blip.
///
/// # Parameters
///
/// - `x`: The X coordinate to create the blip on.
/// - `y`: The Y coordinate.
/// - `z`: The Z coordinate.
///
/// # Returns
///
/// A blip handle.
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

/// Create a blip that by default is red (enemy), you can use [SET_BLIP_AS_FRIENDLY](#\_0xC6F43D0E) to make it blue (friend).\
/// Can be used for objects, vehicles and peds.
///
/// Example of enemy:
/// ![enemy](https://i.imgur.com/LIizV6S.png)
/// Example of friend:
/// ![friend](https://i.imgur.com/XrCuvZP.png)
///
/// # Parameters
///
/// - `entity`: The entity handle to create the blip.
///
/// # Returns
///
/// A blip handle.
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

/// Create a blip with a radius for the specified coordinates (it doesnt create the blip sprite, so you need to use [AddBlipCoords](#\_0xC6F43D0E))
///
/// Example image:
/// ![example](https://i.imgur.com/fDCmHVD.png)
///
/// # Parameters
///
/// - `pos_x`: The x position of the blip (you can also send a vector3 instead of the bulk coordinates)
/// - `pos_y`: The y position of the blip (you can also send a vector3 instead of the bulk coordinates)
/// - `pos_z`: The z position of the blip (you can also send a vector3 instead of the bulk coordinates)
/// - `radius`: The number that defines the radius of the blip circle
///
/// # Returns
///
/// The blip handle that can be manipulated with every `SetBlip` natives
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

/// Adds a listener for Console Variable changes.
///
/// The function called expects to match the following signature:
///
/// ```text
/// function ConVarChangeListener(conVarName: string, reserved: any);
/// ```
///
/// *   **conVarName**: The ConVar that changed.
/// *   **reserved**: Currently unused.
///
/// # Parameters
///
/// - `con_var_filter`: The Console Variable to listen for, this can be a pattern like "test:\*", or null for any
/// - `handler`: The handler function.
///
/// # Returns
///
/// A cookie to remove the change handler.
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

/// Applies an Item from a PedDecorationCollection to a ped. These include tattoos and shirt decals.
/// collection - PedDecorationCollection filename hash
/// overlay - Item name hash
/// Example:
/// Entry inside "mpbeach_overlays.xml" -
/// <Item>
///   <uvPos x="0.500000" y="0.500000" />
///   <scale x="0.600000" y="0.500000" />
///   <rotation value="0.000000" />
///   <nameHash>FM_Hair_Fuzz</nameHash>
///   <txdHash>mp_hair_fuzz</txdHash>
///   <txtHash>mp_hair_fuzz</txtHash>
///   <zone>ZONE_HEAD</zone>
///   <type>TYPE_TATTOO</type>
///   <faction>FM</faction>
///   <garment>All</garment>
///   <gender>GENDER_DONTCARE</gender>
///   <award />
///   <awardLevel />
/// </Item>
/// Code:
/// PED::_0x5F5D1665E352A839(PLAYER::PLAYER_PED_ID(), MISC::GET_HASH_KEY("mpbeach_overlays"), MISC::GET_HASH_KEY("fm_hair_fuzz"))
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

/// Adds a handler for changes to a state bag.
///
/// The function called expects to match the following signature:
///
/// ```text
/// function StateBagChangeHandler(bagName: string, key: string, value: any, reserved: number, replicated: boolean);
/// ```
///
/// *   **bagName**: The internal bag ID for the state bag which changed. This is usually `player:Source`, `entity:NetID`
///     or `localEntity:Handle`.
/// *   **key**: The changed key.
/// *   **value**: The new value stored at key. The old value is still stored in the state bag at the time this callback executes.
/// *   **reserved**: Currently unused.
/// *   **replicated**: Whether the set is meant to be replicated.
///
/// At this time, the change handler can't opt to reject changes.
///
/// If bagName refers to an entity, use [GET_ENTITY_FROM_STATE_BAG_NAME](#\_0x4BDF1867) to get the entity handle
/// If bagName refers to a player, use [GET_PLAYER_FROM_STATE_BAG_NAME](#\_0xA56135E0) to get the player handle
///
/// # Parameters
///
/// - `key_filter`: The key to check for, or null for no filter.
/// - `bag_filter`: The bag ID to check for such as `entity:65535`, or null for no filter.
/// - `handler`: The handler function.
///
/// # Returns
///
/// A cookie to remove the change handler.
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

/// cpp
/// enum eApplyForceTypes {
///     APPLY_TYPE_FORCE = 0,
///     APPLY_TYPE_IMPULSE = 1,
///     APPLY_TYPE_EXTERNAL_FORCE = 2,
///     APPLY_TYPE_EXTERNAL_IMPULSE = 3,
///     APPLY_TYPE_TORQUE = 4,
///     APPLY_TYPE_ANGULAR_IMPULSE = 5
/// }
///
/// # Parameters
///
/// - `entity`: The entity handle
/// - `force_type`: The force type
/// - `x`: The x component of the force to apply
/// - `y`: The y component of the force to apply
/// - `z`: The z component of the force to apply
/// - `off_x`: Offset from center of entity (X)
/// - `off_y`: Offset from center of entity (Y)
/// - `off_z`: Offset from center of entity (Z)
/// - `n_component`: Component of the entity to apply the force too. Only matters for breakable or articulated (ragdoll) physics. 0 means the root or parent component
/// - `b_local_force`: Specifies whether the force vector passed in is in local or world coordinates. `true` means the force will get automatically transformed into world space before being applied
/// - `b_local_offset`: Specifies whether the offset passed in is in local or world coordinates
/// - `b_scale_by_mass`: Specifies whether to scale the force by mass
/// - `b_play_audio`: Specifies whether to play audio events related to the force being applied. The audio will depend on the entity type. Currently vehicles are the only entity types supported, and will play a suspension squeal depending on the magnitude of the force
/// - `b_scale_by_time_warp`: Specifies whether to scale the force by time warp. Default is `true`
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

/// > This native is deprecated and may be removed in a future version. Use the [Tebex API](https://docs.tebex.io/) instead.
///
/// Returns whether or not the specified player has enough information to start a commerce session for.
///
/// # Parameters
///
/// - `player_src`: The player handle
///
/// # Returns
///
/// True or false.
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

/// Cancels the currently executing event.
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

/// CLEAR_PED_PROP
///
/// # Parameters
///
/// - `ped`: The ped handle.
/// - `prop_id`: The prop id you want to clear from the ped. Refer to [SET_PED_PROP_INDEX](#\_0x93376B65A266EB5F).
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

/// CLEAR_PED_SECONDARY_TASK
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

/// Clear a ped's tasks. Stop animations and other tasks created by scripts.
///
/// # Parameters
///
/// - `ped`: Ped id. Use PlayerPedId() for your own character.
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

/// Immediately stops the pedestrian from whatever it's doing. The difference between this and [CLEAR_PED_TASKS](#\_0xE1EF3C1216AFF2CD) is that this one teleports the ped but does not change the position of the ped.
///
/// # Parameters
///
/// - `ped`: Ped id.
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

/// This executes at the same as speed as PLAYER::SET_PLAYER_WANTED_LEVEL(player, 0, false);
/// PLAYER::GET_PLAYER_WANTED_LEVEL(player); executes in less than half the time. Which means that it's worth first checking if the wanted level needs to be cleared before clearing. However, this is mostly about good code practice and can important in other situations. The difference in time in this example is negligible.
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

/// Creates a 2D circular collision shape at the specified position.
///
/// # Parameters
///
/// - `x`: Center X coordinate.
/// - `y`: Center Y coordinate.
/// - `radius`: Circle radius.
///
/// # Returns
///
/// The collision shape ID, or -1 on failure.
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

/// Creates an axis-aligned box collision shape at the specified 3D position.
///
/// # Parameters
///
/// - `x`: Center X coordinate.
/// - `y`: Center Y coordinate.
/// - `z`: Center Z coordinate.
/// - `width`: Total width.
/// - `depth`: Total depth.
/// - `height`: Total height.
///
/// # Returns
///
/// The collision shape ID, or -1 on failure.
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

/// Creates a vertical cylinder collision shape at the specified 3D position.
///
/// # Parameters
///
/// - `x`: Center X coordinate.
/// - `y`: Center Y coordinate.
/// - `z`: Center Z coordinate.
/// - `radius`: Cylinder radius.
/// - `height`: Total height.
///
/// # Returns
///
/// The collision shape ID, or -1 on failure.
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

/// Creates a polygon collision shape defined by a set of 2D points extruded between `minZ` and `maxZ`. Requires at least 3 points.
///
/// When an entity enters or leaves a collision shape, the `onColshapeEnter` and `onColshapeExit` events are triggered. Both events are called with the entity handle that triggered them and the collision shape ID.
///
/// # Parameters
///
/// - `min_z`: Minimum Z height of the polygon.
/// - `max_z`: Maximum Z height of the polygon.
/// - `points`: An array of interleaved x, y point pairs (e.g., `{x1, y1, x2, y2, x3, y3, ...}`). Must contain at least 3 pairs.
///
/// # Returns
///
/// The collision shape ID, or -1 on failure.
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

/// Creates a rotated rectangle collision shape at the specified 3D position.
///
/// When an entity enters or leaves a collision shape, the `onColshapeEnter` and `onColshapeExit` events are triggered. Both events are called with the entity handle that triggered them and the collision shape ID.
///
/// # Parameters
///
/// - `x`: Center X coordinate.
/// - `y`: Center Y coordinate.
/// - `z`: Center Z coordinate.
/// - `width`: Total width.
/// - `depth`: Total depth.
/// - `heading`: Rotation heading in radians.
///
/// # Returns
///
/// The collision shape ID, or -1 on failure.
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

/// Creates a spherical collision shape at the specified 3D position.
///
/// When an entity enters or leaves a collision shape, the `onColshapeEnter` and `onColshapeExit` events are triggered. Both events are called with the entity handle that triggered them and the collision shape ID.
///
/// # Parameters
///
/// - `x`: Center X coordinate.
/// - `y`: Center Y coordinate.
/// - `z`: Center Z coordinate.
/// - `radius`: Sphere radius.
///
/// # Returns
///
/// The collision shape ID, or -1 on failure.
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

/// Creates an object (prop) with the specified model at the specified position, offset on the Z axis by the radius of the object's model.
/// This object will initially be owned by the creating script as a mission entity, and the model should be loaded already (e.g. using REQUEST_MODEL).
///
/// # Parameters
///
/// - `model_hash`: The model to spawn.
/// - `x`: Spawn coordinate X component.
/// - `y`: Spawn coordinate Y component.
/// - `z`: Spawn coordinate Z component, 'ground level'.
/// - `is_network`: Whether to create a network object for the object. If false, the object exists only locally.
/// - `net_mission_entity`: Whether to register the object as pinned to the script host in the R\* network model.
/// - `door_flag`: False to create a door archetype (archetype flag bit 26 set) as a door. Required to be set to true to create door models in network mode.
///
/// # Returns
///
/// A script handle (fwScriptGuid index) for the object, or `0` if the object failed to be created.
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

/// Creates an object (prop) with the specified model centered at the specified position.
/// This object will initially be owned by the creating script as a mission entity, and the model should be loaded already (e.g. using REQUEST_MODEL).
///
/// # Parameters
///
/// - `model_hash`: The model to spawn.
/// - `x`: Spawn coordinate X component.
/// - `y`: Spawn coordinate Y component.
/// - `z`: Spawn coordinate Z component.
/// - `is_network`: Whether to create a network object for the object. If false, the object exists only locally.
/// - `net_mission_entity`: Whether to register the object as pinned to the script host in the R\* network model.
/// - `door_flag`: False to create a door archetype (archetype flag bit 26 set) as a door. Required to be set to true to create door models in network mode.
///
/// # Returns
///
/// A script handle (fwScriptGuid index) for the object, or `0` if the object failed to be created.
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

/// Creates a ped (biped character, pedestrian, actor) with the specified model at the specified position and heading.
/// This ped will initially be owned by the creating script as a mission entity, and the model should be loaded already
/// (e.g. using REQUEST_MODEL).
///
/// # Parameters
///
/// - `ped_type`: Unused. Peds get set to CIVMALE/CIVFEMALE/etc. no matter the value specified.
/// - `model_hash`: The model of ped to spawn.
/// - `x`: Spawn coordinate X component.
/// - `y`: Spawn coordinate Y component.
/// - `z`: Spawn coordinate Z component.
/// - `heading`: Heading to face towards, in degrees.
/// - `is_network`: Whether to create a network object for the ped. If false, the ped exists only locally.
/// - `b_script_host_ped`: Whether to register the ped as pinned to the script host in the R\* network model.
///
/// # Returns
///
/// A script handle (fwScriptGuid index) for the ped, or `0` if the ped failed to be created.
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

/// CREATE_PED_INSIDE_VEHICLE
///
/// # Parameters
///
/// - `ped_type`: See [`CREATE_PED`](#\_0xD49F9B0955C367DE)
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

/// Creates a vehicle with the specified model at the specified position. This vehicle will initially be owned by the creating
/// script as a mission entity, and the model should be loaded already (e.g. using REQUEST_MODEL).
///
/// ```text
/// NativeDB Added Parameter 8: BOOL p7
/// ```
///
/// # Parameters
///
/// - `model_hash`: The model of vehicle to spawn.
/// - `x`: Spawn coordinate X component.
/// - `y`: Spawn coordinate Y component.
/// - `z`: Spawn coordinate Z component.
/// - `heading`: Heading to face towards, in degrees.
/// - `is_network`: Whether to create a network object for the vehicle. If false, the vehicle exists only locally.
/// - `net_mission_entity`: Whether to register the vehicle as pinned to the script host in the R\* network model.
///
/// # Returns
///
/// A script handle (fwScriptGuid index) for the vehicle, or `0` if the vehicle failed to be created.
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

/// Equivalent to CREATE_VEHICLE, but it uses 'server setter' logic (like the former CREATE_AUTOMOBILE) as a workaround for
/// reliability concerns regarding entity creation RPC.
///
/// Unlike CREATE_AUTOMOBILE, this supports other vehicle types as well.
///
/// # Parameters
///
/// - `model_hash`: The model of vehicle to spawn.
/// - `type_`: The appropriate vehicle type for the model info. Can be one of `automobile`, `bike`, `boat`, `heli`, `plane`, `submarine`, `trailer`, and (potentially), `train`. This should be the same type as the `type` field in `vehicles.meta`.
/// - `x`: Spawn coordinate X component.
/// - `y`: Spawn coordinate Y component.
/// - `z`: Spawn coordinate Z component.
/// - `heading`: Heading to face towards, in degrees.
///
/// # Returns
///
/// A script handle for the vehicle, or 0 if the vehicle failed to be created.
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

/// Deletes the collision shape with the given ID.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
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

/// Deletes the specified entity.
///
/// **NOTE**: For trains this will only work if called on the train engine, it will not work on its carriages.
///
/// # Parameters
///
/// - `entity`: The entity to delete.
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

/// DELETE_FUNCTION_REFERENCE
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

/// DELETE_RESOURCE_KVP
///
/// # Parameters
///
/// - `key`: The key to delete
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

/// Nonsynchronous [DELETE_RESOURCE_KVP](#\_0x7389B5DF) operation; see [FLUSH_RESOURCE_KVP](#\_0x5240DA5A).
///
/// # Parameters
///
/// - `key`: The key to delete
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

/// Deletes the specified `entity` and any carriage its attached to, or that is attached to it.
///
/// # Parameters
///
/// - `entity`: The carriage to delete.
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

/// DOES_BOAT_SINK_WHEN_WRECKED
///
/// # Parameters
///
/// - `vehicle`: The target vehicle.
///
/// # Returns
///
/// Returns whether or not the boat sinks when wrecked.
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

/// Returns whether a collision shape with the given ID exists.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
///
/// # Returns
///
/// Returns true if the collision shape exists, false otherwise.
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

/// DOES_ENTITY_EXIST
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

/// Returns whether or not the player exists
///
/// # Returns
///
/// True if the player exists, false otherwise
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

/// > This native is deprecated and may be removed in a future version. Use [`DOES_PLAYER_OWN_SKU_EXT`](#\_0xDEF0480B) instead.
///
/// Requests whether or not the player owns the specified SKU.
///
/// # Parameters
///
/// - `player_src`: The player handle
/// - `sku_id`: The ID of the SKU.
///
/// # Returns
///
/// A boolean.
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

/// Requests whether or not the player owns the specified package.
///
/// # Parameters
///
/// - `player_src`: The player handle
/// - `sku_id`: The package ID on Tebex.
///
/// # Returns
///
/// A boolean.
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

/// DOES_TRAIN_STOP_AT_STATIONS
///
/// # Parameters
///
/// - `train`: The train handle
///
/// # Returns
///
/// True if the train stops at stations. False otherwise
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

/// DROP_PLAYER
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

/// DUPLICATE_FUNCTION_REFERENCE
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

/// ENABLE_ENHANCED_HOST_SUPPORT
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

/// END_FIND_KVP
///
/// # Parameters
///
/// - `handle`: The KVP find handle returned from [START_FIND_KVP](#\_0xDD379006)
///
/// # Returns
///
/// None.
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

/// Internal function for ensuring an entity has a state bag.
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

/// Depending on your use case you may need to use `add_acl resource.<your_resource_name> command.<command_name> allow` to use this native in your resource.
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

/// FIND_KVP
///
/// # Parameters
///
/// - `handle`: The KVP find handle returned from [START_FIND_KVP](#\_0xDD379006)
///
/// # Returns
///
/// None.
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

/// FLAG_SERVER_AS_PRIVATE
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

/// Nonsynchronous operations will not wait for a disk/filesystem flush before returning from a write or delete call. They will be much faster than their synchronous counterparts (e.g., bulk operations), however, a system crash may lose the data to some recent operations.
///
/// This native ensures all `_NO_SYNC` operations are synchronized with the disk/filesystem.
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

/// An internal function for converting a stack trace object to a string.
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

/// Freezes or unfreezes an entity preventing its coordinates to change by the player if set to `true`. You can still change the entity position using [`SET_ENTITY_COORDS`](#\_0x06843DA7060A026B).
///
/// # Parameters
///
/// - `entity`: The entity to freeze/unfreeze.
/// - `toggle`: Freeze or unfreeze entity.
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

/// GET_AIR_DRAG_MULTIPLIER_FOR_PLAYERS_VEHICLE
///
/// # Parameters
///
/// - `player_src`: The player handle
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

/// Returns all object handles known to the server.
/// The data returned adheres to the following layout:
///
/// ```text
/// [127, 42, 13, 37]
/// ```
///
/// # Returns
///
/// An object containing a list of object handles.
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

/// Returns all peds handles known to the server.
/// The data returned adheres to the following layout:
///
/// ```text
/// [127, 42, 13, 37]
/// ```
///
/// # Returns
///
/// An object containing a list of peds handles.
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

/// Returns all vehicle handles known to the server.
/// The data returned adheres to the following layout:
///
/// ```text
/// [127, 42, 13, 37]
/// ```
///
/// # Returns
///
/// An object containing a list of vehicle handles.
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

/// Gets the data of a circle collision shape.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
/// - `x` (out): Center X coordinate output.
/// - `y` (out): Center Y coordinate output.
/// - `radius` (out): Circle radius output.
///
/// # Returns
///
/// Returns true if the data was retrieved successfully. Returns false if the ID is invalid or the shape is of a different type.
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

/// Gets the data of a cuboid collision shape.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
/// - `x` (out): Center X coordinate output.
/// - `y` (out): Center Y coordinate output.
/// - `z` (out): Center Z coordinate output.
/// - `width` (out): Width output.
/// - `depth` (out): Depth output.
/// - `height` (out): Height output.
///
/// # Returns
///
/// Returns true if the data was retrieved successfully. Returns false if the ID is invalid or the shape is of a different type.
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

/// Gets the data of a cylinder collision shape.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
/// - `x` (out): Center X coordinate output.
/// - `y` (out): Center Y coordinate output.
/// - `z` (out): Center Z coordinate output.
/// - `radius` (out): Cylinder radius output.
/// - `height` (out): Height output.
///
/// # Returns
///
/// Returns true if the data was retrieved successfully. Returns false if the ID is invalid or the shape is of a different type.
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

/// Gets the vertical bounds of a polygon collision shape.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
/// - `min_z` (out): Lower Z bound output.
/// - `max_z` (out): Upper Z bound output.
///
/// # Returns
///
/// Returns true if the data was retrieved successfully. Returns false if the ID is invalid or the shape is of a different type.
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

/// Gets the data of a rectangle collision shape.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
/// - `x` (out): Center X coordinate output.
/// - `y` (out): Center Y coordinate output.
/// - `z` (out): Center Z coordinate output.
/// - `width` (out): Width output.
/// - `depth` (out): Depth output.
/// - `heading` (out): Heading output in radians.
///
/// # Returns
///
/// Returns true if the data was retrieved successfully. Returns false if the ID is invalid or the shape is of a different type.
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

/// Gets the data of a sphere collision shape.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
/// - `x` (out): Center X coordinate output.
/// - `y` (out): Center Y coordinate output.
/// - `z` (out): Center Z coordinate output.
/// - `radius` (out): Sphere radius output.
///
/// # Returns
///
/// Returns true if the data was retrieved successfully. Returns false if the ID is invalid or the shape is of a different type.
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

/// Returns the current console output buffer.
///
/// # Returns
///
/// The most recent game console output, as a string.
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

/// Can be used to get a console variable of type `char*`, for example a string.
///
/// # Parameters
///
/// - `var_name`: The console variable to look up.
/// - `default_`: The default value to set if none is found.
///
/// # Returns
///
/// Returns the convar value if it can be found, otherwise it returns the assigned `default`.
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

/// Can be used to get a console variable casted back to `bool`.
///
/// # Parameters
///
/// - `var_name`: The console variable to look up.
/// - `default_value`: The default value to set if none is found.
///
/// # Returns
///
/// Returns the convar value if it can be found, otherwise it returns the assigned `default`.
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

/// This will have floating point inaccuracy.
///
/// # Parameters
///
/// - `var_name`: The console variable to get
/// - `default_value`: The default value to set, if none are found.
///
/// # Returns
///
/// Returns the value set in varName, or `default` if none are specified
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

/// Can be used to get a console variable casted back to `int` (an integer value).
///
/// # Parameters
///
/// - `var_name`: The console variable to look up.
/// - `default_`: The default value to set if none is found (variable not set using [SET_CONVAR](#\_0x341B16D2), or not accessible).
///
/// # Returns
///
/// Returns the convar value if it can be found, otherwise it returns the assigned `default`.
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

/// Returns the hash of weapon the Ped is currently using.
///
/// # Parameters
///
/// - `ped`: The target ped.
///
/// # Returns
///
/// The weapon hash.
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

/// Returns the name of the currently executing resource.
///
/// # Returns
///
/// The name of the resource.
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

/// ### Supported types
///
/// *   \[1] : Peds (including animals) and players.
/// *   \[2] : Vehicles.
/// *   \[3] : Objects (props), doors, and projectiles.
///
/// ### Coordinates need to be send unpacked (x,y,z)
///
/// ```text
///
/// -- Define the allowed model hashes
/// local allowedModelHashes = { GetHashKey("p_crate03x"), GetHashKey("p_crate22x") }
///
/// -- Get the player's current coordinates
/// local playerCoords = GetEntityCoords(PlayerPedId())
///
/// -- Retrieve all entities of type Object (type 3) within a radius of 10.0 units
/// -- that match the allowed model hashes
/// -- and sort output entities by distance
/// local entities = GetEntitiesInRadius(playerCoords.x, playerCoords.y, playerCoords.z, 10.0, 3, true, allowedModelHashes)
///
/// -- Iterate through the list of entities and print their ids
/// for i = 1, #entities do
///     local entity = entities[i]
///     print(entity)
/// end
///
/// ```
///
/// # Parameters
///
/// - `x`: The X coordinate.
/// - `y`: The Y coordinate.
/// - `z`: The Z coordinate.
/// - `radius`: Max distance from coordinate to entity
/// - `entity_type`: Entity types see list below
/// - `sort_by_distance`: Sort output entites by distance from nearest to farthest
/// - `models`: List of allowed models its also optional
///
/// # Returns
///
/// An array containing entity handles for each entity.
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

/// Gets the entity that this entity is attached to.
///
/// # Parameters
///
/// - `entity`: The entity to check.
///
/// # Returns
///
/// The attached entity handle. 0 returned if the entity is not attached.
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

/// GET_ENTITY_COLLISION_DISABLED
///
/// # Parameters
///
/// - `entity`: The target entity.
///
/// # Returns
///
/// Returns whether or not entity collisions are disabled.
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

/// Gets the current coordinates for a specified entity. This native is used server side when using OneSync.
///
/// See [GET_ENTITY_COORDS](#\_0x3FEF770D40960D5A) for client side.
///
/// # Parameters
///
/// - `entity`: The entity to get the coordinates from.
///
/// # Returns
///
/// The current entity coordinates.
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

/// Returns the entity handle for the specified state bag name. For use with [ADD_STATE_BAG_CHANGE_HANDLER](#\_0x5BA35AAF).
///
/// # Parameters
///
/// - `bag_name`: An internal state bag ID from the argument to a state bag change handler.
///
/// # Returns
///
/// The entity handle or 0 if the state bag name did not refer to an entity, or the entity does not exist.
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

/// GET_ENTITY_HEADING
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

/// Only works for vehicle and peds
///
/// # Parameters
///
/// - `entity`: The entity to check the health of
///
/// # Returns
///
/// If the entity is a vehicle it will return 0-1000
/// If the entity is a ped it will return 0-200
/// If the entity is an object it will return 0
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

/// Currently it only works with peds.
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

/// GET_ENTITY_MODEL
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

/// GET_ENTITY_ORPHAN_MODE
///
/// # Parameters
///
/// - `entity`: The entity to get the orphan mode of
///
/// # Returns
///
/// Returns the entities current orphan mode, refer to enum in [SET_ENTITY_ORPHAN_MODE](#\_0x489E9162)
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

/// This native gets an entity's population type.
///
/// # Parameters
///
/// - `entity`: the entity to obtain the population type from
///
/// # Returns
///
/// Returns the population type ID, defined by the below enumeration:```cpp
/// enum ePopulationType
/// {
///     POPTYPE_UNKNOWN = 0,
///     POPTYPE_RANDOM_PERMANENT,
///     POPTYPE_RANDOM_PARKED,
///     POPTYPE_RANDOM_PATROL,
///     POPTYPE_RANDOM_SCENARIO,
///     POPTYPE_RANDOM_AMBIENT,
///     POPTYPE_PERMANENT,
///     POPTYPE_MISSION,
///     POPTYPE_REPLAY,
///     POPTYPE_CACHE,
///     POPTYPE_TOOL
/// };
/// ```text
/// ```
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

/// GET_ENTITY_REMOTE_SYNCED_SCENES_ALLOWED
///
/// # Parameters
///
/// - `entity`: The entity to get the flag for.
///
/// # Returns
///
/// Returns if the entity is allowed to participate in network-synchronized scenes initiated by clients that do not own the entity.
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

/// GET_ENTITY_ROTATION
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

/// GET_ENTITY_ROTATION_VELOCITY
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

/// Gets the routing bucket for the specified entity.
///
/// Routing buckets are also known as 'dimensions' or 'virtual worlds' in past echoes, however they are population-aware.
///
/// # Parameters
///
/// - `entity`: The entity to get the routing bucket for.
///
/// # Returns
///
/// The routing bucket ID.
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

/// GET_ENTITY_SCRIPT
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

/// Gets the current speed of the entity in meters per second.
///
/// ```text
/// To convert to MPH: speed * 2.236936
/// To convert to KPH: speed * 3.6
/// ```
///
/// # Parameters
///
/// - `entity`: The entity to get the speed of
///
/// # Returns
///
/// The speed of the entity in meters per second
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

/// Gets the entity type (as an integer), which can be one of the following defined down below:
///
/// **The following entities will return type `1`:**
///
/// *   Ped
/// *   Player
/// *   Animal (Red Dead Redemption 2)
/// *   Horse (Red Dead Redemption 2)
///
/// **The following entities will return type `2`:**
///
/// *   Automobile
/// *   Bike
/// *   Boat
/// *   Heli
/// *   Plane
/// *   Submarine
/// *   Trailer
/// *   Train
/// *   DraftVeh (Red Dead Redemption 2)
///
/// **The following entities will return type `3`:**
///
/// *   Object
/// *   Door
/// *   Pickup
///
/// Otherwise, a value of `0` will be returned.
///
/// # Parameters
///
/// - `entity`: The entity to get the type of.
///
/// # Returns
///
/// The entity type returned as an integer value.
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

/// GET_ENTITY_VELOCITY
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

/// Returns the internal build number of the current game being executed.
///
/// Possible values:
///
/// *   FiveM
///     *   1604
///     *   2060
///     *   2189
///     *   2372
///     *   2545
///     *   2612
///     *   2699
///     *   2802
///     *   2944
///     *   3095
///     *   3258
///     *   3323
///     *   3407
///     *   3570
///     *   3751
///     *   3788
///     *   3889
/// *   RedM
///     *   1311
///     *   1355
///     *   1436
///     *   1491
/// *   LibertyM
///     *   43
/// *   FXServer
///     *   0
///
/// # Returns
///
/// The build number, or **0** if no build number is known.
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

/// Returns the current game being executed.
///
/// Possible values:
///
/// | Return value | Meaning                        |
/// | ------------ | ------------------------------ |
/// | `fxserver`   | Server-side code ('Duplicity') |
/// | `fivem`      | FiveM for GTA V                |
/// | `libertym`   | LibertyM for GTA IV            |
/// | `redm`       | RedM for Red Dead Redemption 2 |
///
/// # Returns
///
/// The game the script environment is running in.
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

/// Returns a list of entity handles (script GUID) for all entities in the specified pool - the data returned is an array as
/// follows:
///
/// ```text
/// [ 770, 1026, 1282, 1538, 1794, 2050, 2306, 2562, 2818, 3074, 3330, 3586, 3842, 4098, 4354, 4610, ...]
/// ```
///
/// ### Supported pools
///
/// *   `CPed`: Peds (including animals) and players.
/// *   `CObject`: Objects (props), doors, and projectiles.
/// *   `CNetObject`: Networked objects
/// *   `CVehicle`: Vehicles.
/// *   `CPickup`: Pickups.
///
/// # Parameters
///
/// - `pool_name`: The pool name to get a list of entities from.
///
/// # Returns
///
/// An array containing entity handles for each entity in the named pool.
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

/// Gets the current game timer in milliseconds.
///
/// # Returns
///
/// The game time.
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

/// This native converts the passed string to a hash.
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

/// **Note** This native will always return `1000.0` unless [SET_VEHICLE_BODY_HEALTH](#\_0xB77D05AC8C78AADB), [SET_VEHICLE_ENGINE_HEALTH](#\_0x45F6D8EEF34ABEF1), or [SET_VEHICLE_PETROL_TANK_HEALTH](#\_0x70DB57649FA8D0D8) have been called with a value greater than `1000.0`.
///
/// # Parameters
///
/// - `heli`: The helicopter to check
///
/// # Returns
///
/// Returns the current health of the helicopter's body.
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

/// This is a getter for [SET_DISABLE_HELI_EXPLODE_FROM_BODY_DAMAGE](#\_0xEDBC8405B3895CC9)
///
/// # Parameters
///
/// - `heli`: The helicopter to check
///
/// # Returns
///
/// Returns `true` if the helicopter is set to be protected from exploding due to minor body damage, `false` otherwise.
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

/// **Note** This native will always return `1000.0` unless [SET_VEHICLE_BODY_HEALTH](#\_0xB77D05AC8C78AADB), [SET_VEHICLE_ENGINE_HEALTH](#\_0x45F6D8EEF34ABEF1), or [SET_VEHICLE_PETROL_TANK_HEALTH](#\_0x70DB57649FA8D0D8) have been called with a value greater than `1000.0`.
///
/// # Parameters
///
/// - `heli`: The helicopter to check
///
/// # Returns
///
/// Returns the current health of the helicopter's engine.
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

/// **Note** This native will always return `1000.0` unless [SET_VEHICLE_BODY_HEALTH](#\_0xB77D05AC8C78AADB), [SET_VEHICLE_ENGINE_HEALTH](#\_0x45F6D8EEF34ABEF1), or [SET_VEHICLE_PETROL_TANK_HEALTH](#\_0x70DB57649FA8D0D8) have been called with a value greater than `1000.0`.
///
/// # Parameters
///
/// - `heli`: The helicopter to check
///
/// # Returns
///
/// Returns the current health of the helicopter's gas tank.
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

/// GET_HELI_MAIN_ROTOR_DAMAGE_SCALE
///
/// # Parameters
///
/// - `heli`: The helicopter to check
///
/// # Returns
///
/// Returns a value representing the damage scaling factor applied to the helicopter's main rotor. The value ranges from `0.0` (no damage scaling) to`  1.0 ` (full damage scaling).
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

/// GET_HELI_MAIN_ROTOR_HEALTH
///
/// # Parameters
///
/// - `vehicle`: The target vehicle.
///
/// # Returns
///
/// See the client-side [GET_HELI_MAIN_ROTOR_HEALTH](#\_0xE4CB7541F413D2C5) for the return value.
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

/// GET_HELI_PITCH_CONTROL
///
/// # Parameters
///
/// - `heli`: The helicopter to check.
///
/// # Returns
///
/// Returns a value representing the pitch control of the helicopter. The values range from `-1.0` (nose down) to `1.0` (nose up), with `0.0` indicating no pitch input.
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

/// GET_HELI_REAR_ROTOR_DAMAGE_SCALE
///
/// # Parameters
///
/// - `heli`: The helicopter to check
///
/// # Returns
///
/// Returns a value representing the damage scaling factor applied to the helicopter's rear rotor. The value ranges from `0.0` (no damage scaling) to`  1.0 ` (full damage scaling).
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

/// This native is a getter for [SET_HELI_TAIL_ROTOR_HEALTH](#\_0xFE205F38AAA58E5B)
///
/// # Parameters
///
/// - `vehicle`: The target vehicle.
///
/// # Returns
///
/// Returns the health of the helicopter's rear rotor. The maximum health value is `1000`.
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

/// GET_HELI_ROLL_CONTROL
///
/// # Parameters
///
/// - `heli`: The helicopter to check.
///
/// # Returns
///
/// Returns a value representing the roll control of the helicopter. The values range from `-1.0` (roll left) to `1.0` (roll right), with `0.0` indicating no roll input.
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

/// GET_HELI_TAIL_ROTOR_DAMAGE_SCALE
///
/// # Parameters
///
/// - `heli`: The helicopter to check
///
/// # Returns
///
/// Returns a value representing the damage scaling factor applied to the helicopter's tail rotor. The value ranges from `0.0` (no damage scaling) to`  1.0 ` (full damage scaling).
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

/// **Note**: This native is deprecated, please use [`GET_HELI_REAR_ROTOR_HEALTH`](#\_0x33EE6E2B) instead.
///
/// # Parameters
///
/// - `vehicle`: The target vehicle.
///
/// # Returns
///
/// Return the health of the rear rotor of the helicopter, not the tail rotor.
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

/// GET_HELI_THROTTLE_CONTROL
///
/// # Parameters
///
/// - `heli`: The helicopter to check.
///
/// # Returns
///
/// Returns a value representing the throttle control of the helicopter. The value ranges from `0.0` (no throttle) to `2.0` (full throttle).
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

/// GET_HELI_YAW_CONTROL
///
/// # Parameters
///
/// - `heli`: The helicopter to check.
///
/// # Returns
///
/// Returns a value the yaw control of the helicopter. The value ranges from `-1.0` (yaw left) to `1.0` (yaw right), with `0.0` meaning no yaw input.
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

/// GET_HOST_ID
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

/// GET_INSTANCE_ID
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

/// GET_INVOKING_RESOURCE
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

/// GET_IS_HELI_ENGINE_RUNNING
///
/// # Parameters
///
/// - `heli`: The helicopter to check
///
/// # Returns
///
/// Returns `true` if the helicopter's engine is running, `false` if it is not.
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

/// GET_IS_VEHICLE_ENGINE_RUNNING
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

/// GET_IS_VEHICLE_PRIMARY_COLOUR_CUSTOM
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

/// GET_IS_VEHICLE_SECONDARY_COLOUR_CUSTOM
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

/// See the client-side [GET_LANDING_GEAR_STATE](#\_0x9B0F3DCA3DB0F4CD) native for a description of landing gear states.
///
/// # Parameters
///
/// - `vehicle`: The vehicle to check.
///
/// # Returns
///
/// The current state of the vehicles landing gear.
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

/// GET_LAST_PED_IN_VEHICLE_SEAT
///
/// # Parameters
///
/// - `vehicle`: The target vehicle.
/// - `seat_index`: See eSeatPosition declared in [`IS_VEHICLE_SEAT_FREE`](#\_0x22AC59A870E6A669).
///
/// # Returns
///
/// The last ped in the specified seat of the passed vehicle. Returns 0 if the specified seat was never occupied or the last ped does not exist anymore.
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

/// GET_MOUNT
///
/// # Parameters
///
/// - `ped`: the ped id
///
/// # Returns
///
/// Returns the entity the `ped` is currently on, or `0` if they're not on a mount.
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

/// Gets the specific entity type (as an integer), which can be one of the following defined down below:
///
/// #### FiveM:
///
/// ```text
/// enum eNetObjEntityType
/// {
///     Automobile = 0,
///     Bike = 1,
///     Boat = 2,
///     Door = 3,
///     Heli = 4,
///     Object = 5,
///     Ped = 6,
///     Pickup = 7,
///     PickupPlacement = 8,
///     Plane = 9,
///     Submarine = 10,
///     Player = 11,
///     Trailer = 12,
///     Train = 13
/// };
/// ```
///
/// #### RedM:
///
/// ```text
/// enum eNetObjEntityType
/// {
///     Animal = 0,
///     Automobile = 1,
///     Bike = 2,
///     Boat = 3,
///     Door = 4,
///     Heli = 5,
///     Object = 6,
///     Ped = 7,
///     Pickup = 8,
///     PickupPlacement = 9,
///     Plane = 10,
///     Submarine = 11,
///     Player = 12,
///     Trailer = 13,
///     Train = 14,
///     DraftVeh = 15,
///     StatsTracker = 16,
///     PropSet = 17,
///     AnimScene = 18,
///     GroupScenario = 19,
///     Herd = 20,
///     Horse = 21,
///     WorldState = 22,
///     WorldProjectile = 23,
///     Incident = 24,
///     Guardzone = 25,
///     PedGroup = 26,
///     CombatDirector = 27,
///     PedSharedTargeting = 28,
///     Persistent = 29
/// };
/// ```
///
/// # Parameters
///
/// - `entity`: The entity to get the specific type of.
///
/// # Returns
///
/// The specific entity type returned as an integer value or -1 if the entity is invalid.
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

/// GET_NUM_PLAYER_IDENTIFIERS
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

/// GET_NUM_PLAYER_INDICES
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

/// GET_NUM_PLAYER_TOKENS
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

/// Gets the amount of metadata values with the specified key existing in the specified resource's manifest.
/// See also: [Resource manifest](https://docs.fivem.net/docs/scripting-reference/resource-manifest/)
///
/// # Parameters
///
/// - `resource_name`: The resource name.
/// - `metadata_key`: The key to look up in the resource manifest.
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

/// GET_NUM_RESOURCES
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

/// GET_PASSWORD_HASH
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

/// GET_PED_ARMOUR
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

/// GET_PED_CAUSE_OF_DEATH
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

/// GET_PED_DESIRED_HEADING
///
/// # Parameters
///
/// - `ped`: The target ped
///
/// # Returns
///
/// Returns ped's desired heading.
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

/// GET_PED_IN_VEHICLE_SEAT
///
/// # Parameters
///
/// - `vehicle`: The target vehicle.
/// - `seat_index`: See eSeatPosition declared in [`IS_VEHICLE_SEAT_FREE`](#\_0x22AC59A870E6A669).
///
/// # Returns
///
/// The ped in the specified seat of the passed vehicle. Returns 0 if the specified seat is not occupied.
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

/// GET_PED_MAX_HEALTH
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

/// Gets the current relationship group hash of a ped.
///
/// # Parameters
///
/// - `ped`: The target ped
///
/// # Returns
///
/// The relationship group hash.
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

/// Gets the script task command currently assigned to the ped.
///
/// # Parameters
///
/// - `ped`: The target ped.
///
/// # Returns
///
/// The script task command currently assigned to the ped. A value of 0x811E343C denotes no script task is assigned.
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

/// Gets the stage of the peds scripted task.
///
/// # Parameters
///
/// - `ped`: The target ped.
///
/// # Returns
///
/// The stage of the ped's scripted task. A value of 3 denotes no script task is assigned.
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

/// Get the last entity that damaged the ped. This native is used server side when using OneSync.
///
/// # Parameters
///
/// - `ped`: The target ped
///
/// # Returns
///
/// The entity id. Returns 0 if the ped has not been damaged recently.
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

/// Get the entity that killed the ped. This native is used server side when using OneSync.
///
/// # Parameters
///
/// - `ped`: The target ped
///
/// # Returns
///
/// The entity id. Returns 0 if the ped has no killer.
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

/// Gets the type of a ped's specific task given an index of the CPedTaskSpecificDataNode nodes.
/// A ped will typically have a task at index 0, if a ped has multiple tasks at once they will be in the order 0, 1, 2, etc.
///
/// # Parameters
///
/// - `ped`: The target ped.
/// - `index`: A zero-based index with a maximum value of 7.
///
/// # Returns
///
/// The type of the specific task.
/// 1604: A value of 530 denotes no script task is assigned or an invalid input was given.
/// 2060+: A value of 531 denotes no script task is assigned or an invalid input was given.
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

/// GET_PED_STEALTH_MOVEMENT
///
/// # Parameters
///
/// - `ped`: The target ped.
///
/// # Returns
///
/// Whether or not the ped is stealthy.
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

/// Gets the current camera rotation for a specified player. This native is used server side when using OneSync.
///
/// # Parameters
///
/// - `player_src`: The player handle.
///
/// # Returns
///
/// The player's camera rotation. Values are in radians.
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

/// GET_PLAYER_ENDPOINT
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

/// Gets the current fake wanted level for a specified player. This native is used server side when using OneSync.
///
/// # Parameters
///
/// - `player_src`: The target player
///
/// # Returns
///
/// The fake wanted level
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

/// Gets the focus position (i.e. the position of the active camera in the game world) of a player.
///
/// # Parameters
///
/// - `player_src`: The player to get the focus position of
///
/// # Returns
///
/// Returns a `Vector3` containing the focus position of the player.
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

/// GET_PLAYER_FROM_INDEX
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

/// On the server this will return the players source, on the client it will return the player handle.
///
/// # Parameters
///
/// - `bag_name`: An internal state bag ID from the argument to a state bag change handler.
///
/// # Returns
///
/// The player handle or 0 if the state bag name did not refer to a player, or the player does not exist.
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

/// GET_PLAYER_GUID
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

/// To get the number of identifiers, use [GET_NUM_PLAYER_IDENTIFIERS](#\_0xFF7F66AB)
///
/// To get a specific type of identifier, use [GET_PLAYER_IDENTIFIER_BY_TYPE](#\_0xA61C8FC6)
///
/// # Returns
///
/// Returns the identifier at the specific index, if out of bounds returns `null`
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

/// Get an identifier from a player by the type of the identifier.
/// Known [Identifiers](https://docs.fivem.net/docs/scripting-reference/runtimes/lua/functions/GetPlayerIdentifiers/#identifier-types)
///
/// # Parameters
///
/// - `player_src`: The player to get the identifier for
/// - `identifier_type`: The string to match in an identifier, this can be `"license"` for example.
///
/// # Returns
///
/// The identifier that matches the string provided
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

/// GET_PLAYER_INVINCIBLE
///
/// # Parameters
///
/// - `player_src`: The player handle
///
/// # Returns
///
/// A boolean to tell if the player is invincible.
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

/// GET_PLAYER_LAST_MSG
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

/// GET_PLAYER_MAX_ARMOUR
///
/// # Parameters
///
/// - `player_src`: The player handle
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

/// GET_PLAYER_MAX_HEALTH
///
/// # Parameters
///
/// - `player_src`: The player handle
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

/// A getter for [SET_PLAYER_MELEE_WEAPON_DAMAGE_MODIFIER](#\_0x4A3DC7ECCC321032).
///
/// # Parameters
///
/// - `player_id`: The player index.
///
/// # Returns
///
/// Returns player melee weapon damage modifier value.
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

/// GET_PLAYER_NAME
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

/// Used to get the player's Ped Entity ID when a valid `playerSrc` is passed.
///
/// # Parameters
///
/// - `player_src`: The player source, passed as a string.
///
/// # Returns
///
/// Returns a valid Ped Entity ID if the passed `playerSrc` is valid, `0` if not.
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

/// ```text
/// const int ENET_PACKET_LOSS_SCALE = 65536;
///
/// enum PeerStatistics
/// {
///     // PacketLoss will only update once every 10 seconds, use PacketLossEpoch if you want the time
///     // since the last time the packet loss was updated.
///
///     // the amount of packet loss the player has, needs to be scaled with PACKET_LOSS_SCALE
///     PacketLoss = 0,
///     // The variance in the packet loss
///     PacketLossVariance = 1,
///     // The time since the last packet update in ms, relative to the peers connection time
///     PacketLossEpoch = 2,
///     // The mean amount of time it takes for a packet to get to the client (ping)
///     RoundTripTime = 3,
///     // The variance in the round trip time
///     RoundTripTimeVariance = 4,
///     // Despite their name, these are only updated once every 5 seconds, you can get the last time this was updated with PacketThrottleEpoch
///     // The last recorded round trip time of a packet
///     LastRoundTripTime = 5,
///     // The last round trip time variance
///     LastRoundTripTimeVariance = 6,
///     // The time since the last packet throttle update, relative to the peers connection time
///     PacketThrottleEpoch = 7,
/// };
/// ```
///
/// These statistics only update once every 10 seconds.
///
/// # Parameters
///
/// - `player_src`: The player to get the stats of
/// - `peer_statistic`: The statistic to get, this will error if its out of range
///
/// # Returns
///
/// See `ENetStatisticType` for what this will return.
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

/// See [GET_PLAYER_PEER_STATISTICS](#\_0x9A928294) if you want more detailed information, like packet loss, and packet/rtt variance
///
/// # Returns
///
/// Returns the mean amount of time a packet takes to get to the client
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

/// Gets the routing bucket for the specified player.
///
/// Routing buckets are also known as 'dimensions' or 'virtual worlds' in past echoes, however they are population-aware.
///
/// # Parameters
///
/// - `player_src`: The player to get the routing bucket for.
///
/// # Returns
///
/// The routing bucket ID.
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

/// GET_PLAYER_TEAM
///
/// # Parameters
///
/// - `player_src`: The player handle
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

/// Gets the amount of time player has spent evading the cops.
/// Counter starts and increments only when cops are chasing the player.
/// If the player is evading, the timer will pause.
///
/// # Parameters
///
/// - `player_src`: The target player
/// - `last_pursuit`: False = CurrentPursuit, True = LastPursuit
///
/// # Returns
///
/// Returns -1, if the player is not wanted or wasn't in pursuit before, depending on the lastPursuit parameter
/// Returns 0, if lastPursuit == False and the player has a wanted level, but the pursuit has not started yet
/// Otherwise, will return the milliseconds of the pursuit.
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

/// Gets the current time online for a specified player.
///
/// # Parameters
///
/// - `player_src`: A player.
///
/// # Returns
///
/// The current time online in seconds.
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

/// Gets a player's token. Tokens can be used to enhance banning logic, however are specific to a server.
///
/// # Parameters
///
/// - `player_src`: A player.
/// - `index`: Index between 0 and GET_NUM_PLAYER_TOKENS.
///
/// # Returns
///
/// A token value.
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

/// Gets the current known coordinates for the specified player from cops perspective. This native is used server side when using OneSync.
///
/// # Parameters
///
/// - `player_src`: The target player
///
/// # Returns
///
/// The player's position known by police. Vector zero if the player has no wanted level.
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

/// Returns given players wanted level server-side.
///
/// # Parameters
///
/// - `player_src`: The target player
///
/// # Returns
///
/// The wanted level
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

/// A getter for [SET_PLAYER_WEAPON_DAMAGE_MODIFIER](#\_0xCE07B9F7817AADA3).
///
/// # Parameters
///
/// - `player_id`: The player index.
///
/// # Returns
///
/// The value of player weapon damage modifier.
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

/// A getter for [SET_PLAYER_WEAPON_DEFENSE_MODIFIER](#\_0x2D83BC011CA14A3C).
///
/// # Parameters
///
/// - `player_id`: The player index.
///
/// # Returns
///
/// The value of player weapon defense modifier.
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

/// A getter for [\_SET_PLAYER_WEAPON_DEFENSE_MODIFIER\_2](#\_0xBCFDE9EDE4CF27DC).
///
/// # Parameters
///
/// - `player_id`: The player index.
///
/// # Returns
///
/// The value of player weapon defense modifier 2.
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

/// Returns all commands that are registered in the command system.
/// The data returned adheres to the following layout:
///
/// ```text
/// [
/// {
/// "name": "cmdlist",
/// "resource": "resource",
/// "arity" = -1,
/// },
/// {
/// "name": "command1"
/// "resource": "resource_2",
/// "arity" = -1,
/// }
/// ]
/// ```
///
/// # Returns
///
/// An object containing registered commands.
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

/// GET_RESOURCE_BY_FIND_INDEX
///
/// # Parameters
///
/// - `find_index`: The index of the resource (starting at 0)
///
/// # Returns
///
/// The resource name as a `string`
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

/// Returns all commands registered by the specified resource.
/// The data returned adheres to the following layout:
///
/// ```text
/// [
/// {
/// "name": "cmdlist",
/// "resource": "example_resource",
/// "arity" = -1,
/// },
/// {
/// "name": "command1"
/// "resource": "example_resource2",
/// "arity" = -1,
/// }
/// ]
/// ```
///
/// # Returns
///
/// An object containing registered commands.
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

/// A getter for [SET_RESOURCE_KVP_FLOAT](#\_0x9ADD2938).
///
/// # Parameters
///
/// - `key`: The key to fetch
///
/// # Returns
///
/// The floating-point value stored under the specified key, or 0.0 if not found.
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

/// A getter for [SET_RESOURCE_KVP_INT](#\_0x6A2B1E8).
///
/// # Parameters
///
/// - `key`: The key to fetch
///
/// # Returns
///
/// The integer value stored under the specified key, or 0 if not found.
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

/// A getter for [SET_RESOURCE_KVP](#\_0x21C7A35B).
///
/// # Parameters
///
/// - `key`: The key to fetch
///
/// # Returns
///
/// The string value stored under the specified key, or nil/null if not found.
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

/// Gets the metadata value at a specified key/index from a resource's manifest.
/// See also: [Resource manifest](https://docs.fivem.net/docs/scripting-reference/resource-manifest/)
///
/// # Parameters
///
/// - `resource_name`: The resource name.
/// - `metadata_key`: The key in the resource manifest.
/// - `index`: The value index, in a range from \[0..GET_NUM_RESOURCE_METDATA-1].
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

/// Returns the physical on-disk path of the specified resource.
///
/// # Parameters
///
/// - `resource_name`: The name of the resource.
///
/// # Returns
///
/// The resource directory name, possibly without trailing slash.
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

/// Returns the current state of the specified resource.
///
/// # Parameters
///
/// - `resource_name`: The name of the resource.
///
/// # Returns
///
/// The resource state. One of `"missing", "started", "starting", "stopped", "stopping", "uninitialized" or "unknown"`.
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

/// GET_SEAT_PED_IS_USING
///
/// # Parameters
///
/// - `ped`: the ped id
///
/// # Returns
///
/// Returns the seat index for specified `ped`, if the ped is not sitting in a vehicle it will return -3.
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

/// An alias of [GET_CURRENT_PED_WEAPON](#\_0xB0237302).
///
/// Note, the client-side [GET_SELECTED_PED_WEAPON](#\_0x0A6DB4965674D243) native returns the weapon selected via the HUD (weapon wheel). This data is not available to FXServer.
///
/// # Parameters
///
/// - `ped`: The target ped.
///
/// # Returns
///
/// The weapon hash.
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

/// GET_STATE_BAG_KEYS
///
/// # Parameters
///
/// - `bag_name`: The name of the bag.
///
/// # Returns
///
/// Returns an array containing all keys for which the state bag has associated values.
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

/// Returns the value of a state bag key.
///
/// # Returns
///
/// Value.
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

/// GET_THRUSTER_SIDE_RCS_THROTTLE
///
/// # Parameters
///
/// - `jetpack`: The jetpack to check.
///
/// # Returns
///
/// Returns a value representing the side RCS (Reaction Control System) throttle of the jetpack. The values range from `0.0` (no throttle) to `1.0` (full throttle).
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

/// GET_THRUSTER_THROTTLE
///
/// # Parameters
///
/// - `jetpack`: The jetpack to check.
///
/// # Returns
///
/// Returns a value representing the main throttle of the jetpack. The values range from `0.0` (no throttle) to `1.0` (full throttle)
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

/// GET_TRAIN_BACKWARD_CARRIAGE
///
/// # Parameters
///
/// - `train`: The train handle
///
/// # Returns
///
/// The handle of the carriage behind this train in the chain. Otherwise returns 0 if the train is the caboose of the chain.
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

/// GET_TRAIN_CARRIAGE_ENGINE
///
/// # Parameters
///
/// - `train`: The entity handle.
///
/// # Returns
///
/// The train engine carriage.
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

/// GET_TRAIN_CARRIAGE_INDEX
///
/// # Parameters
///
/// - `train`: The entity handle.
///
/// # Returns
///
/// The carriage index. -1 returned if invalid result.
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

/// Gets the trains desired speed.
///
/// # Parameters
///
/// - `train`: The train handle
///
/// # Returns
///
/// The desired cruise speed of the train. Not the speed the train is currently traveling at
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

/// Gets the direction the train is facing
///
/// # Parameters
///
/// - `train`: The train handle
///
/// # Returns
///
/// True if the train is moving forward on the track, False otherwise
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

/// GET_TRAIN_FORWARD_CARRIAGE
///
/// # Parameters
///
/// - `train`: The train handle
///
/// # Returns
///
/// The handle of the carriage in front of this train in the chain. Otherwise returns 0 if the train has no carriage in front of it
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

/// GET_TRAIN_STATE
///
/// # Parameters
///
/// - `train`: The train handle
///
/// # Returns
///
/// The trains current state```cpp
/// enum eTrainState
/// {
///     MOVING = 0,
///     ENTERING_STATION,
///     OPENING_DOORS,
///     STOPPED,
///     CLOSING_DOORS,
///     LEAVING_STATION,
/// }
/// ```text
/// ```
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

/// GET_TRAIN_TRACK_INDEX
///
/// # Parameters
///
/// - `train`: The train handle
///
/// # Returns
///
/// The track index the train is currently on.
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

/// GET_VEHICLE_BODY_HEALTH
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

/// GET_VEHICLE_COLOURS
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

/// GET_VEHICLE_CUSTOM_PRIMARY_COLOUR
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

/// GET_VEHICLE_CUSTOM_SECONDARY_COLOUR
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

/// GET_VEHICLE_DASHBOARD_COLOUR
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

/// GET_VEHICLE_DIRT_LEVEL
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

/// ```text
/// enum_VehicleLockStatus = {
///     None = 0,
///     Locked = 2,
///     LockedForPlayer = 3,
///     StickPlayerInside = 4, -- Doesn't allow players to exit the vehicle with the exit vehicle key.
///     CanBeBrokenInto = 7, -- Can be broken into the car. If the glass is broken, the value will be set to 1
///     CanBeBrokenIntoPersist = 8, -- Can be broken into persist
///     CannotBeTriedToEnter = 10, -- Cannot be tried to enter (Nothing happens when you press the vehicle enter key).
/// }
/// ```
///
/// It should be [noted](https://forum.cfx.re/t/4863241) that while the [client-side command](#\_0x25BC98A59C2EA962) and its
/// setter distinguish between states 0 (unset) and 1 (unlocked), the game will synchronize both as state 0, so the server-side
/// command will return only '0' if unlocked.
///
/// # Parameters
///
/// - `vehicle`: A vehicle handle.
///
/// # Returns
///
/// The door lock status for the specified vehicle.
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

/// Returns the open position of the specified door on the target vehicle.
///
/// # Parameters
///
/// - `vehicle`: The target vehicle.
/// - `door_index`: Index of door to check (0-6).
///
/// # Returns
///
/// A number from 0 to 7.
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

/// Currently it only works when set to "all players".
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

/// GET_VEHICLE_ENGINE_HEALTH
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

/// GET_VEHICLE_EXTRA_COLOURS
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

/// Gets the flight nozzel position for the specified vehicle. See the client-side [\_GET_VEHICLE_FLIGHT_NOZZLE_POSITION](#\_0xDA62027C8BDB326E) native for usage examples.
///
/// # Parameters
///
/// - `vehicle`: The vehicle to check.
///
/// # Returns
///
/// The flight nozzel position between 0.0 (flying normally) and 1.0 (VTOL mode)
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

/// GET_VEHICLE_HANDBRAKE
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

/// GET_VEHICLE_HEADLIGHTS_COLOUR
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

/// Gets the lock on state for the specified vehicle. See the client-side [GET_VEHICLE_HOMING_LOCKON_STATE](#\_0xE6B0E8CFC3633BF0) native for a description of lock on states.
///
/// # Parameters
///
/// - `vehicle`: The vehicle to check.
///
/// # Returns
///
/// The lock on state.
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

/// This is a getter for the client-side native [`START_VEHICLE_HORN`](#\_0x9C8C6504B5B63D2C), which allows you to return the horn type of the vehicle.
///
/// **Note**: This native only gets the hash value set with `START_VEHICLE_HORN`. If a wrong hash is passed into `START_VEHICLE_HORN`, it will return this wrong hash.
///
/// ```text
/// enum eHornTypes
/// {
///     NORMAL = 1330140148,
///     HELDDOWN = -2087385909,
///     AGGRESSIVE = -92810745
/// }
/// ```
///
/// # Parameters
///
/// - `vehicle`: The vehicle to check the horn type.
///
/// # Returns
///
/// Returns the vehicle horn type hash, or `0` if one is not set.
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

/// GET_VEHICLE_INTERIOR_COLOUR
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

/// GET_VEHICLE_LIGHTS_STATE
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

/// GET_VEHICLE_LIVERY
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

/// Gets the vehicle that is locked on to for the specified vehicle.
///
/// # Parameters
///
/// - `vehicle`: The vehicle to check.
///
/// # Returns
///
/// The vehicle that is locked on. 0 returned if no vehicle is locked on.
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

/// Getter to check the neon colour of a vehicle. This native is the server side getter of [GET_VEHICLE_NEON_LIGHTS_COLOUR](#\_0x7619EEE8C886757F).
///
/// # Parameters
///
/// - `vehicle`: The vehicle to check.
/// - `red` (out): Pointer to an integer where the red component of the neon color will be stored.
/// - `green` (out): Pointer to an integer where the green component of the neon color will be stored.
/// - `blue` (out): Pointer to an integer where the blue component of the neon color will be stored.
///
/// # Returns
///
/// None. The neon color values are retrieved and stored in the `red`, `green`, and `blue` pointers. Make sure to store the returned values in variables for further use.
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

/// Getter to check if one of the neon lights of a vehicle is enabled. This native is the server side getter of [IS_VEHICLE_NEON_LIGHT_ENABLED](#\_0x8C4B92553E4766A5).
///
/// ```text
/// enum neonIndex
/// {
///     NEON_BACK = 0,   // Back neon
///     NEON_RIGHT = 1,  // Right neon
///     NEON_LEFT = 2,   // Left neon
///     NEON_FRONT = 3   // Front neon
/// };
/// ```
///
/// # Parameters
///
/// - `vehicle`: The vehicle to check.
/// - `neon_index`: A value from the neonIndex enum representing the neon light to check.
///
/// # Returns
///
/// Returns `true` if the specified neon light is enabled, `false` otherwise.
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

/// GET_VEHICLE_NUMBER_PLATE_TEXT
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

/// GET_VEHICLE_NUMBER_PLATE_TEXT_INDEX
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

/// Gets the vehicle the specified Ped is/was in depending on bool value. This native is used server side when using OneSync.
///
/// # Parameters
///
/// - `ped`: The target ped
/// - `last_vehicle`: False = CurrentVehicle, True = LastVehicle
///
/// # Returns
///
/// The vehicle id. Returns 0 if the ped is/was not in a vehicle.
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

/// GET_VEHICLE_PETROL_TANK_HEALTH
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

/// GET_VEHICLE_RADIO_STATION_INDEX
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

/// GET_VEHICLE_ROOF_LIVERY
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

/// GET_VEHICLE_STEERING_ANGLE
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

/// GET_VEHICLE_TOTAL_REPAIRS
///
/// # Returns
///
/// Returns the total amount of repairs. Each repair will increase the count to make it possible to detect client repairs.
/// The value has a range from 0 to 15. Next value after 15 is 0.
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

/// Returns the type of the passed vehicle.
///
/// For client scripts, reference the more detailed [GET_VEHICLE_TYPE_RAW](#\_0xDE73BC10) native.
///
/// ### Vehicle types
///
/// *   automobile
/// *   bike
/// *   boat
/// *   heli
/// *   plane
/// *   submarine
/// *   trailer
/// *   train
///
/// # Parameters
///
/// - `vehicle`: The vehicle's entity handle.
///
/// # Returns
///
/// If the entity is a vehicle, the vehicle type. If it is not a vehicle, the return value will be null.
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

/// GET_VEHICLE_TYRE_SMOKE_COLOR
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

/// GET_VEHICLE_WHEEL_TYPE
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

/// GET_VEHICLE_WINDOW_TINT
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

/// GIVE_WEAPON_COMPONENT_TO_PED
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

/// GIVE_WEAPON_TO_PED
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

/// HAS_ENTITY_BEEN_MARKED_AS_NO_LONGER_NEEDED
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

/// HAS_VEHICLE_BEEN_DAMAGED_BY_BULLETS
///
/// # Parameters
///
/// - `vehicle`: The target vehicle.
///
/// # Returns
///
/// Returns whether or not the target vehicle has been damaged by bullets.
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

/// HAS_VEHICLE_BEEN_OWNED_BY_PLAYER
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

/// IS_ACE_ALLOWED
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

/// IS_BOAT_ANCHORED_AND_FROZEN
///
/// # Parameters
///
/// - `vehicle`: The target vehicle.
///
/// # Returns
///
/// Returns whether or not the boat is anchored and frozen.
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

/// IS_BOAT_WRECKED
///
/// # Parameters
///
/// - `vehicle`: The target vehicle.
///
/// # Returns
///
/// Returns whether or not the boat is wrecked.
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

/// Returns whether the collision shape with the given ID is a circle.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
///
/// # Returns
///
/// Returns true if the collision shape exists and is a circle, false otherwise.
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

/// Returns whether the collision shape with the given ID is a cuboid.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
///
/// # Returns
///
/// Returns true if the collision shape exists and is a cuboid, false otherwise.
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

/// Returns whether the collision shape with the given ID is a cylinder.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
///
/// # Returns
///
/// Returns true if the collision shape exists and is a cylinder, false otherwise.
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

/// Returns whether the collision shape is set to detect the given entity type. Every type is enabled by default; a type reads as disabled only after `SET_COLSHAPE_ENTITY_TYPE(colShapeId, entityType, false)`.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
/// - `entity_type`: The sync (network) entity type index (e.g. GTA5: automobile `0`, object `5`, ped `6`, player `11`). See `SET_COLSHAPE_ENTITY_TYPE` for the full per-game tables.
///
/// # Returns
///
/// Returns true if the entity type is detected by the collision shape, false otherwise.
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

/// Returns whether the collision shape with the given ID is a polygon.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
///
/// # Returns
///
/// Returns true if the collision shape exists and is a polygon, false otherwise.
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

/// Returns whether the collision shape with the given ID is a rectangle.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
///
/// # Returns
///
/// Returns true if the collision shape exists and is a rectangle, false otherwise.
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

/// Returns whether the collision shape with the given ID is a sphere.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
///
/// # Returns
///
/// Returns true if the collision shape exists and is a sphere, false otherwise.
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

/// Gets whether or not this is the CitizenFX server.
///
/// # Returns
///
/// A boolean value.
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

/// A getter for [FREEZE_ENTITY_POSITION](#\_0x428CA6DBD1094446).
///
/// # Parameters
///
/// - `entity`: The entity to check for
///
/// # Returns
///
/// Boolean stating if it is frozen or not.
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

/// This native checks if the given entity is visible.
///
/// # Returns
///
/// Returns `true` if the entity is visible, `false` otherwise.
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

/// IS_FLASH_LIGHT_ON
///
/// # Parameters
///
/// - `ped`: The target ped.
///
/// # Returns
///
/// Whether or not the ped's flash light is on.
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

/// This is a getter for [SET_HELI_TAIL_EXPLODE_THROW_DASHBOARD](#\_0x3EC8BF18AA453FE9)
///
/// # Parameters
///
/// - `heli`: The helicopter to check
///
/// # Returns
///
/// Returns `true` if the helicopter's tail boom can break, `false` if it cannot.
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

/// IS_HELI_TAIL_BOOM_BROKEN
///
/// # Parameters
///
/// - `heli`: The helicopter to check
///
/// # Returns
///
/// Returns `true` if the helicopter's tail boom is broken, `false` if it is intact.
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

/// This native checks if the given ped is a player.
///
/// # Returns
///
/// Returns `true` if the ped is a player, `false` otherwise.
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

/// IS_PED_HANDCUFFED
///
/// # Parameters
///
/// - `ped`: The target ped.
///
/// # Returns
///
/// Whether or not the ped is handcuffed.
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

/// IS_PED_IN_ANY_VEHICLE
///
/// # Parameters
///
/// - `ped`: the ped id
///
/// # Returns
///
/// Returns `true` if the specified `ped` is in any vehicle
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

/// IS_PED_IN_VEHICLE
///
/// # Parameters
///
/// - `ped`: the ped id
/// - `vehicle`: the vehicle id
///
/// # Returns
///
/// Returns `true` if the specified `ped` is in the specified `vehicle`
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

/// IS_PED_ON_MOUNT
///
/// # Parameters
///
/// - `ped`: the ped id
///
/// # Returns
///
/// Returns `true` if the specified `ped` is on a mount.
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

/// IS_PED_RAGDOLL
///
/// # Parameters
///
/// - `ped`: The target ped.
///
/// # Returns
///
/// Whether or not the ped is ragdolling.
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

/// IS_PED_STRAFING
///
/// # Parameters
///
/// - `ped`: The target ped.
///
/// # Returns
///
/// Whether or not the ped is strafing.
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

/// IS_PED_USING_ACTION_MODE
///
/// # Parameters
///
/// - `ped`: The target ped.
///
/// # Returns
///
/// Whether or not the ped is using action mode.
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

/// IS_PLAYER_ACE_ALLOWED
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

/// > This native is deprecated and may be removed in a future version. Use [`IS_PLAYER_COMMERCE_INFO_LOADED_EXT`](#\_0x1D14F4FE) instead.
///
/// Requests whether or not the commerce data for the specified player has loaded.
///
/// # Parameters
///
/// - `player_src`: The player handle
///
/// # Returns
///
/// A boolean.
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

/// Requests whether or not the commerce data for the specified player has loaded from Tebex.
///
/// # Parameters
///
/// - `player_src`: The player handle
///
/// # Returns
///
/// A boolean.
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

/// This will return true if the player is evading wanted level, meaning that the wanted level stars are blink.
/// Otherwise will return false.
///
/// If the player is not wanted, it simply returns false.
///
/// # Parameters
///
/// - `player_src`: The target player
///
/// # Returns
///
/// boolean value, depending if the player is evading his wanted level or not.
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

/// IS_PLAYER_IN_FREE_CAM_MODE
///
/// # Parameters
///
/// - `player_src`: The player to get the free camera mode status of
///
/// # Returns
///
/// Returns if the player is in free camera mode.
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

/// IS_PLAYER_USING_SUPER_JUMP
///
/// # Parameters
///
/// - `player_src`: The player handle
///
/// # Returns
///
/// A boolean.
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

/// Returns whether the given 3D point is inside the collision shape.
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
/// - `x`: Point X coordinate.
/// - `y`: Point Y coordinate.
/// - `z`: Point Z coordinate.
///
/// # Returns
///
/// Returns true if the point is inside the collision shape, false otherwise.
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

/// IS_PRINCIPAL_ACE_ALLOWED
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

/// IS_TRAIN_CABOOSE
///
/// # Parameters
///
/// - `train`: The train handle
///
/// # Returns
///
/// Returns true if the train is the caboose of the chain.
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

/// IS_VEHICLE_ENGINE_STARTING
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

/// IS_VEHICLE_EXTRA_TURNED_ON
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

/// IS_VEHICLE_SIREN_ON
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

/// IS_VEHICLE_TYRE_BURST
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

/// See the client-side [IS_VEHICLE_WINDOW_INTACT](#\_0x46E571A0E20D01F1) for a window indexes list.
///
/// # Parameters
///
/// - `vehicle`: The target vehicle.
/// - `window_index`: The window index.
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

/// > This native is deprecated and may be removed in a future version. Use [`LOAD_PLAYER_COMMERCE_DATA_EXT`](#\_0x7995539E) instead.
///
/// Requests the commerce data for the specified player, including the owned SKUs. Use `IS_PLAYER_COMMERCE_INFO_LOADED` to check if it has loaded.
///
/// # Parameters
///
/// - `player_src`: The player handle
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

/// Requests the commerce data from Tebex for the specified player, including the owned SKUs.
///
/// Use [`IS_PLAYER_COMMERCE_INFO_LOADED_EXT`](#\_0x1D14F4FE) to check if it has loaded.
///
/// This will not automatically update whenever a client purchases a package, if you want to fetch new purchases you will need to call this native again.
///
/// This native will temporarily cache the players commerce data for 10 seconds, a call to this native after 10 seconds will re-fetch the players commerce data.
///
/// # Parameters
///
/// - `player_src`: The player handle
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

/// Reads the contents of a text file in a specified resource.
/// If executed on the client, this file has to be included in `files` in the resource manifest.
/// Example: `local data = LoadResourceFile("devtools", "data.json")`
///
/// # Parameters
///
/// - `resource_name`: The resource name.
/// - `file_name`: The file in the resource.
///
/// # Returns
///
/// The file contents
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

/// Create a permanent voice channel.
///
/// # Parameters
///
/// - `id`: ID of the channel.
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

/// Checks if the player is currently muted
///
/// # Parameters
///
/// - `player_src`: The player to get the mute state for
///
/// # Returns
///
/// Whether or not the player is muted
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

/// Mutes or unmutes the specified player
///
/// # Parameters
///
/// - `player_src`: The player to set the mute state of
/// - `toggle`: Whether to mute or unmute the player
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

/// NETWORK_GET_ENTITY_FROM_NETWORK_ID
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

/// Returns the owner ID of the specified entity.
///
/// # Parameters
///
/// - `entity`: The entity to get the owner for.
///
/// # Returns
///
/// On the server, the server ID of the entity owner. On the client, returns the player/slot ID of the entity owner.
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

/// Returns the first owner ID of the specified entity.
///
/// # Parameters
///
/// - `entity`: The entity to get the first owner for.
///
/// # Returns
///
/// The server ID of the first entity owner.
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

/// NETWORK_GET_NETWORK_ID_FROM_ENTITY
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

/// NETWORK_GET_VOICE_PROXIMITY_OVERRIDE_FOR_PLAYER
///
/// # Parameters
///
/// - `player_src`: The player handle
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

/// PERFORM_HTTP_REQUEST_INTERNAL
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

/// PERFORM_HTTP_REQUEST_INTERNAL_EX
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

/// Prints 'structured trace' data to the server `file descriptor 3` channel. This is not generally useful outside of
/// server monitoring utilities.
///
/// # Parameters
///
/// - `json_string`: JSON data to submit as `payload` in the `script_structured_trace` event.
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

/// Scope entry for profiler.
///
/// # Parameters
///
/// - `scope_name`: Scope name.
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

/// Scope exit for profiler.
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

/// Returns true if the profiler is active.
///
/// # Returns
///
/// True or false.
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

/// Registered commands can be executed by entering them in the client console (this works for client side and server side registered commands). Or by entering them in the server console/through an RCON client (only works for server side registered commands). Or if you use a supported chat resource, like the default one provided in the cfx-server-data repository, then you can enter the command in chat by prefixing it with a `/`.
///
/// Commands registered using this function can also be executed by resources, using the [`ExecuteCommand` native](#\_0x561C060B).
///
/// The restricted bool is not used on the client side. Permissions can only be checked on the server side, so if you want to limit your command with an ace permission automatically, make it a server command (by registering it in a server script).
///
/// **Example result**:
///
/// ![](https://i.imgur.com/TaCnG09.png)
///
/// # Parameters
///
/// - `command_name`: The command you want to register.
/// - `handler`: A handler function that gets called whenever the command is executed.
/// - `restricted`: If this is a server command and you set this to true, then players will need the command.yourCommandName ace permission to execute this command.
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

/// Registers a listener for console output messages.
///
/// # Parameters
///
/// - `listener`: A function of `(channel: string, message: string) => void`. The message might contain `\n`.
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

/// An internal function which allows the current resource's HLL script runtimes to receive state for the specified event.
///
/// # Parameters
///
/// - `event_name`: An event name, or "\*" to disable HLL event filtering for this resource.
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

/// **Experimental**: This native may be altered or removed in future versions of CitizenFX without warning.
///
/// Registers a cached resource asset with the resource system, similar to the automatic scanning of the `stream/` folder.
///
/// # Parameters
///
/// - `resource_name`: The resource to add the asset to.
/// - `file_name`: A file name in the resource.
///
/// # Returns
///
/// A cache string to pass to `REGISTER_STREAMING_FILE_FROM_CACHE` on the client.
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

/// Registers a build task factory for resources.
/// The function should return an object (msgpack map) with the following fields:
///
/// ```text
/// {
/// // returns whether the specific resource should be built
/// shouldBuild = func(resourceName: string): bool,
///
/// // asynchronously start building the specific resource.
/// // call cb when completed
/// build = func(resourceName: string, cb: func(success: bool, status: string): void): void
/// }
/// ```
///
/// # Parameters
///
/// - `factory_id`: The identifier for the build task.
/// - `factory_fn`: The factory function.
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

/// Parameter `p1` does not seem to be used or referenced in game binaries.\
/// **Note:** When called for networked entities, a `CRemoveAllWeaponsEvent` will be created per request.
///
/// # Parameters
///
/// - `ped`: The ped entity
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

/// Removes the blip from your map.
///
/// **Note:** This function only works on the script that created the blip, if you wish to remove blips created by other scripts, see [`SET_THIS_SCRIPT_CAN_REMOVE_BLIPS_CREATED_BY_ANY_SCRIPT`](#\_0xB98236CAAECEF897).
///
/// # Parameters
///
/// - `blip`: Blip handle to remove.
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

/// REMOVE_CONVAR_CHANGE_LISTENER
///
/// # Parameters
///
/// - `cookie`: The cookie returned from [ADD_CONVAR_CHANGE_LISTENER](#\_0xAB7F7241)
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

/// **Experimental**: This native may be altered or removed in future versions of CitizenFX without warning.
///
/// Removes a handler for changes to a state bag.
///
/// # Parameters
///
/// - `cookie`: The cookie.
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

/// REMOVE_WEAPON_COMPONENT_FROM_PED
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

/// This native removes a specified weapon from your selected ped.
/// Weapon Hashes: pastebin.com/0wwDZgkF
/// Example:
/// C#:
/// Function.Call(Hash.REMOVE_WEAPON_FROM_PED, Game.Player.Character, 0x99B507EA);
/// C++:
/// WEAPON::REMOVE_WEAPON_FROM_PED(PLAYER::PLAYER_PED_ID(), 0x99B507EA);
/// The code above removes the knife from the player.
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

/// > This native is deprecated and may be removed in a future version. Use the [Tebex API](https://docs.tebex.io/) instead.
///
/// Requests the specified player to buy the passed SKU. This'll pop up a prompt on the client, which upon acceptance
/// will open the browser prompting further purchase details.
///
/// # Parameters
///
/// - `player_src`: The player handle
/// - `sku_id`: The ID of the SKU.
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

/// Writes the specified data to a file in the specified resource.
/// Using a length of `-1` will automatically detect the length assuming the data is a C string.
///
/// # Parameters
///
/// - `resource_name`: The name of the resource.
/// - `file_name`: The name of the file.
/// - `data`: The data to write to the file.
///
/// # Returns
///
/// A value indicating if the write succeeded.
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

/// Scans the resources in the specified resource root. This function is only available in the 'monitor mode' process and is
/// not available for user resources.
///
/// # Parameters
///
/// - `root_path`: The resource directory to scan.
/// - `callback`: A callback that will receive an object with results.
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

/// Schedules the specified resource to run a tick as soon as possible, bypassing the server's fixed tick rate.
///
/// # Parameters
///
/// - `resource_name`: The resource to tick.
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

/// Sets the displayed sprite for a specific blip.
///
/// There's a [list of sprites](https://docs.fivem.net/docs/game-references/blips/) on the FiveM documentation site.
///
/// # Parameters
///
/// - `blip`: The blip to change.
/// - `sprite_id`: The sprite ID to set.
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

/// Sets whether the collision shape should detect a specific entity type.
///
/// By default every entity type is enabled, so a fresh collision shape detects all entities. Setting a type to `false` excludes only that type from detection; every other type stays as it was. To detect a single type (e.g. automobiles only) disable every other type.
///
/// The entity type is the sync (network) entity type index (tables below), not the `GET_ENTITY_TYPE` classification.
///
/// ### GTA5 sync entity types
///
/// | Index | Type |
/// | --- | --- |
/// | 0 | automobile |
/// | 1 | bike |
/// | 2 | boat |
/// | 3 | door |
/// | 4 | heli |
/// | 5 | object |
/// | 6 | ped |
/// | 7 | pickup |
/// | 8 | pickup placement |
/// | 9 | plane |
/// | 10 | submarine |
/// | 11 | player |
/// | 12 | trailer |
/// | 13 | train |
///
/// ### RedM sync entity types
///
/// | Index | Type |
/// | --- | --- |
/// | 0 | animal |
/// | 1 | automobile |
/// | 2 | bike |
/// | 3 | boat |
/// | 4 | door |
/// | 5 | heli |
/// | 6 | object |
/// | 7 | ped |
/// | 8 | pickup |
/// | 9 | pickup placement |
/// | 10 | plane |
/// | 11 | submarine |
/// | 12 | player |
/// | 13 | trailer |
/// | 14 | train |
/// | 15 | draft vehicle |
/// | 21 | horse |
///
/// # Parameters
///
/// - `col_shape_id`: The collision shape ID.
/// - `entity_type`: The sync entity type index (see the tables above).
/// - `value`: `true` to include this entity type in detection, `false` to exclude it.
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

/// SET_CONVAR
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

/// Used to replicate a server variable onto clients.
///
/// # Parameters
///
/// - `var_name`: The console variable name.
/// - `value`: The value to set for the given console variable.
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

/// SET_CONVAR_SERVER_INFO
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

/// SET_CURRENT_PED_WEAPON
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

/// Sets the coordinates (world position) for a specified entity, offset by the radius of the entity on the Z axis.
///
/// # Parameters
///
/// - `entity`: The entity to change coordinates for.
/// - `x_pos`: The X coordinate.
/// - `y_pos`: The Y coordinate.
/// - `z_pos`: The Z coordinate, ground level.
/// - `alive`: Unused by the game, potentially used by debug builds of GTA in order to assert whether or not an entity was alive.
/// - `dead_flag`: Whether to disable physics for dead peds, too, and not just living peds.
/// - `ragdoll_flag`: A special flag used for ragdolling peds.
/// - `clear_area`: Whether to clear any entities in the target area.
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

/// It overrides the default distance culling radius of an entity. Set to `0.0` to reset.
/// If you want to interact with an entity outside of your players' scopes set the radius to a huge number.
///
/// **WARNING**: Culling natives are deprecated and have known, [unfixable issues](https://forum.cfx.re/t/issue-with-culling-radius-and-server-side-entities/4900677/4)
///
/// # Parameters
///
/// - `entity`: The entity handle to override the distance culling radius.
/// - `radius`: The new distance culling radius.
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

/// Set the heading of an entity in degrees also known as "Yaw".
///
/// # Parameters
///
/// - `entity`: The entity to set the heading for.
/// - `heading`: The heading in degrees.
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

/// It allows to flag an entity to ignore the request control filter policy.
///
/// # Parameters
///
/// - `entity`: The entity handle to ignore the request control filter.
/// - `ignore`: Define if the entity ignores the request control filter policy.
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

/// ```text
/// enum EntityOrphanMode {
///     // Default, this will delete the entity when it isn't relevant to any players
///     // NOTE: this *doesn't* mean when they're no longer in scope
///     DeleteWhenNotRelevant = 0,
///     // The entity will be deleted whenever its original owner disconnects
///     // NOTE: if this is set when the entities original owner has already left it will be
///     // marked for deletion (similar to just calling DELETE_ENTITY)
///     DeleteOnOwnerDisconnect = 1,
///     // The entity will never be deleted by the server when it does relevancy checks
///     // you should only use this on entities that need to be relatively persistent
///     KeepEntity = 2
/// }
/// ```
///
/// Sets what the server will do when the entity no longer has its original owner. By default the server will cleanup entities that it considers "no longer relevant".
///
/// When used on trains, this native will recursively call onto all attached carriages.
///
/// **NOTE**: When used with `KeepEntity` (2) this native only guarantees that the ***server*** will not delete the entity, client requests to delete the entity will still work perfectly fine.
///
/// # Parameters
///
/// - `entity`: The entity to set the orphan mode of
/// - `orphan_mode`: The mode that the server should use for determining if an entity should be removed.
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

/// Enables or disables the owner check for the specified entity in network-synchronized scenes. When set to `false`, the entity cannot participate in synced scenes initiated by clients that do not own the entity.
///
/// By default, this is `false` for all entities, meaning only the entity's owner can include it in networked synchronized scenes.
///
/// # Parameters
///
/// - `entity`: The entity to set the flag for.
/// - `allow`: Whether to allow remote synced scenes for the entity.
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

/// Sets the rotation of a specified entity in the game world.
///
/// ```text
/// NativeDB Introduced: v323
/// ```
///
/// # Parameters
///
/// - `entity`: The entity to rotate.
/// - `pitch`: The pitch (X-axis) rotation in degrees.
/// - `roll`: The roll (Y-axis) rotation in degrees.
/// - `yaw`: The yaw (Z-axis) rotation in degrees.
/// - `rotation_order`: Specifies the order in which yaw, pitch, and roll are applied, see [`GET_ENTITY_ROTATION`](#\_0xAFBD61CC738D9EB9) for the available rotation orders.
/// - `b_dead_check`: Usually set to `true`. Determines whether to check if the entity is dead before applying the rotation.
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

/// Sets the routing bucket for the specified entity.
///
/// Routing buckets are also known as 'dimensions' or 'virtual worlds' in past echoes, however they are population-aware.
///
/// # Parameters
///
/// - `entity`: The entity to set the routing bucket for.
/// - `bucket`: The bucket ID.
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

/// Note that the third parameter(denoted as z) is "up and down" with positive numbers encouraging upwards movement.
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

/// SET_GAME_TYPE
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

/// Sets the handler for HTTP requests made to the executing resource.
///
/// Example request URL: `http://localhost:30120/http-test/ping` - this request will be sent to the `http-test` resource with the `/ping` path.
///
/// The handler function assumes the following signature:
///
/// ```text
/// function HttpHandler(
///   request: {
///     address: string;
///     headers: Record<string, string>;
///     method: string;
///     path: string;
///     setDataHandler(handler: (data: string) => void): void;
///     setDataHandler(handler: (data: ArrayBuffer) => void, binary: 'binary'): void;
///     setCancelHandler(handler: () => void): void;
///   },
///   response: {
///     writeHead(code: number, headers?: Record<string, string | string[]>): void;
///     write(data: string): void;
///     send(data?: string): void;
///   }
/// ): void;
/// ```
///
/// *   **request**: The request object.
///     *   **address**: The IP address of the request sender.
///     *   **path**: The path to where the request was sent.
///     *   **headers**: The headers sent with the request.
///     *   **method**: The request method.
///     *   **setDataHandler**: Sets the handler for when a data body is passed with the request. Additionally you can pass the `'binary'` argument to receive a `BufferArray` in JavaScript or `System.Byte[]` in C# (has no effect in Lua).
///     *   **setCancelHandler**: Sets the handler for when the request is cancelled.
/// *   **response**: An object to control the response.
///     *   **writeHead**: Sets the status code & headers of the response. Can be only called once and won't work if called after running other response functions.
///     *   **write**: Writes to the response body without sending it. Can be called multiple times.
///     *   **send**: Writes to the response body and then sends it along with the status code & headers, finishing the request.
///
/// # Parameters
///
/// - `handler`: The handler function.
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

/// SET_MAP_NAME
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

/// NativeDB Added Parameter 4: BOOL p3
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

/// Sets the armor of the specified ped.
/// ped: The Ped to set the armor of.
/// amount: A value between 0 and 100 indicating the value to set the Ped's armor to.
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

/// SET_PED_CAN_RAGDOLL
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

/// This native is used to set component variation on a ped. Components, drawables and textures IDs are related to the ped model.
///
/// ### MP Freemode list of components
///
/// **0**: Face
/// **1**: Mask
/// **2**: Hair
/// **3**: Torso
/// **4**: Leg
/// **5**: Parachute / bag
/// **6**: Shoes
/// **7**: Accessory
/// **8**: Undershirt
/// **9**: Kevlar
/// **10**: Badge
/// **11**: Torso 2
///
/// List of Component IDs
///
/// ```text
/// // Components
/// enum ePedVarComp
/// {
///     PV_COMP_INVALID = 0xFFFFFFFF,
///     PV_COMP_HEAD = 0, // "HEAD"
///     PV_COMP_BERD = 1, // "BEARD"
///     PV_COMP_HAIR = 2, // "HAIR"
///     PV_COMP_UPPR = 3, // "UPPER"
///     PV_COMP_LOWR = 4, // "LOWER"
///     PV_COMP_HAND = 5, // "HAND"
///     PV_COMP_FEET = 6, // "FEET"
///     PV_COMP_TEEF = 7, // "TEETH"
///     PV_COMP_ACCS = 8, // "ACCESSORIES"
///     PV_COMP_TASK = 9, // "TASK"
///     PV_COMP_DECL = 10, // "DECL"
///     PV_COMP_JBIB = 11, // "JBIB"
///     PV_COMP_MAX = 12,
/// };
/// ```
///
/// # Parameters
///
/// - `ped`: The ped handle.
/// - `component_id`: The component that you want to set.
/// - `drawable_id`: The drawable id that is going to be set. Refer to [GET_NUMBER_OF_PED_DRAWABLE_VARIATIONS](#\_0x27561561732A7842).
/// - `texture_id`: The texture id of the drawable. Refer to [GET_NUMBER_OF_PED_TEXTURE_VARIATIONS](#\_0x8F7156A3142A6BAD).
/// - `palette_id`: 0 to 3.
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

/// cpp
/// // Potential names and hash collisions included as comments
/// enum ePedConfigFlags {
///     CPED_CONFIG_FLAG_CreatedByFactory = 0,
///     CPED_CONFIG_FLAG_CanBeShotInVehicle = 1,
///     CPED_CONFIG_FLAG_NoCriticalHits = 2,
///     CPED_CONFIG_FLAG_DrownsInWater = 3,
///     CPED_CONFIG_FLAG_DrownsInSinkingVehicle = 4,
///     CPED_CONFIG_FLAG_DiesInstantlyWhenSwimming = 5,
///     CPED_CONFIG_FLAG_HasBulletProofVest = 6,
///     CPED_CONFIG_FLAG_UpperBodyDamageAnimsOnly = 7,
///     CPED_CONFIG_FLAG_NeverFallOffSkis = 8,
///     CPED_CONFIG_FLAG_NeverEverTargetThisPed = 9,
///     CPED_CONFIG_FLAG_ThisPedIsATargetPriority = 10,
///     CPED_CONFIG_FLAG_TargettableWithNoLos = 11,
///     CPED_CONFIG_FLAG_DoesntListenToPlayerGroupCommands = 12,
///     CPED_CONFIG_FLAG_NeverLeavesGroup = 13,
///     CPED_CONFIG_FLAG_DoesntDropWeaponsWhenDead = 14,
///     CPED_CONFIG_FLAG_SetDelayedWeaponAsCurrent = 15,
///     CPED_CONFIG_FLAG_KeepTasksAfterCleanUp = 16,
///     CPED_CONFIG_FLAG_BlockNonTemporaryEvents = 17,
///     CPED_CONFIG_FLAG_HasAScriptBrain = 18,
///     CPED_CONFIG_FLAG_WaitingForScriptBrainToLoad = 19,
///     CPED_CONFIG_FLAG_AllowMedicsToReviveMe = 20,
///     CPED_CONFIG_FLAG_MoneyHasBeenGivenByScript = 21,
///     CPED_CONFIG_FLAG_NotAllowedToCrouch = 22,
///     CPED_CONFIG_FLAG_DeathPickupsPersist = 23,
///     CPED_CONFIG_FLAG_IgnoreSeenMelee = 24,
///     CPED_CONFIG_FLAG_ForceDieIfInjured = 25,
///     CPED_CONFIG_FLAG_DontDragMeOutCar = 26,
///     CPED_CONFIG_FLAG_StayInCarOnJack = 27,
///     CPED_CONFIG_FLAG_ForceDieInCar = 28,
///     CPED_CONFIG_FLAG_GetOutUndriveableVehicle = 29,
///     CPED_CONFIG_FLAG_WillRemainOnBoatAfterMissionEnds = 30,
///     CPED_CONFIG_FLAG_DontStoreAsPersistent = 31,
///     CPED_CONFIG_FLAG_WillFlyThroughWindscreen = 32,
///     CPED_CONFIG_FLAG_DieWhenRagdoll = 33,
///     CPED_CONFIG_FLAG_HasHelmet = 34,
///     CPED_CONFIG_FLAG_UseHelmet = 35,
///     CPED_CONFIG_FLAG_DontTakeOffHelmet = 36,
///     CPED_CONFIG_FLAG_HideInCutscene = 37,
///     CPED_CONFIG_FLAG_PedIsEnemyToPlayer = 38,
///     CPED_CONFIG_FLAG_DisableEvasiveDives = 39,
///     CPED_CONFIG_FLAG_PedGeneratesDeadBodyEvents = 40,
///     CPED_CONFIG_FLAG_DontAttackPlayerWithoutWantedLevel = 41,
///     CPED_CONFIG_FLAG_DontInfluenceWantedLevel = 42,
///     CPED_CONFIG_FLAG_DisablePlayerLockon = 43,
///     CPED_CONFIG_FLAG_DisableLockonToRandomPeds = 44,
///     CPED_CONFIG_FLAG_AllowLockonToFriendlyPlayers = 45,
///     _0xDB115BFA = 46,
///     CPED_CONFIG_FLAG_PedBeingDeleted = 47,
///     CPED_CONFIG_FLAG_BlockWeaponSwitching = 48,
///     CPED_CONFIG_FLAG_BlockGroupPedAimedAtResponse = 49,
///     CPED_CONFIG_FLAG_WillFollowLeaderAnyMeans = 50,
///     CPED_CONFIG_FLAG_BlippedByScript = 51,
///     CPED_CONFIG_FLAG_DrawRadarVisualField = 52,
///     CPED_CONFIG_FLAG_StopWeaponFiringOnImpact = 53,
///     CPED_CONFIG_FLAG_DissableAutoFallOffTests = 54,
///     CPED_CONFIG_FLAG_SteerAroundDeadBodies = 55,
///     CPED_CONFIG_FLAG_ConstrainToNavMesh = 56,
///     CPED_CONFIG_FLAG_SyncingAnimatedProps = 57,
///     CPED_CONFIG_FLAG_IsFiring = 58,
///     CPED_CONFIG_FLAG_WasFiring = 59,
///     CPED_CONFIG_FLAG_IsStanding = 60,
///     CPED_CONFIG_FLAG_WasStanding = 61,
///     CPED_CONFIG_FLAG_InVehicle = 62,
///     CPED_CONFIG_FLAG_OnMount = 63,
///     CPED_CONFIG_FLAG_AttachedToVehicle = 64,
///     CPED_CONFIG_FLAG_IsSwimming = 65,
///     CPED_CONFIG_FLAG_WasSwimming = 66,
///     CPED_CONFIG_FLAG_IsSkiing = 67,
///     CPED_CONFIG_FLAG_IsSitting = 68,
///     CPED_CONFIG_FLAG_KilledByStealth = 69,
///     CPED_CONFIG_FLAG_KilledByTakedown = 70,
///     CPED_CONFIG_FLAG_Knockedout = 71,
///     CPED_CONFIG_FLAG_ClearRadarBlipOnDeath = 72,
///     CPED_CONFIG_FLAG_JustGotOffTrain = 73,
///     CPED_CONFIG_FLAG_JustGotOnTrain = 74,
///     CPED_CONFIG_FLAG_UsingCoverPoint = 75,
///     CPED_CONFIG_FLAG_IsInTheAir = 76,
///     CPED_CONFIG_FLAG_KnockedUpIntoAir = 77,
///     CPED_CONFIG_FLAG_IsAimingGun = 78,
///     CPED_CONFIG_FLAG_HasJustLeftCar = 79,
///     CPED_CONFIG_FLAG_TargetWhenInjuredAllowed = 80,
///     CPED_CONFIG_FLAG_CurrLeftFootCollNM = 81,
///     CPED_CONFIG_FLAG_PrevLeftFootCollNM = 82,
///     CPED_CONFIG_FLAG_CurrRightFootCollNM = 83,
///     CPED_CONFIG_FLAG_PrevRightFootCollNM = 84,
///     CPED_CONFIG_FLAG_HasBeenBumpedInCar = 85,
///     CPED_CONFIG_FLAG_InWaterTaskQuitToClimbLadder = 86,
///     CPED_CONFIG_FLAG_NMTwoHandedWeaponBothHandsConstrained = 87,
///     CPED_CONFIG_FLAG_CreatedBloodPoolTimer = 88,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromAnyPedImpact = 89,
///     CPED_CONFIG_FLAG_GroupPedFailedToEnterCover = 90,
///     CPED_CONFIG_FLAG_AlreadyChattedOnPhone = 91,
///     CPED_CONFIG_FLAG_AlreadyReactedToPedOnRoof = 92,
///     CPED_CONFIG_FLAG_ForcePedLoadCover = 93,
///     CPED_CONFIG_FLAG_BlockCoweringInCover = 94,
///     CPED_CONFIG_FLAG_BlockPeekingInCover = 95,
///     CPED_CONFIG_FLAG_JustLeftCarNotCheckedForDoors = 96,
///     CPED_CONFIG_FLAG_VaultFromCover = 97,
///     CPED_CONFIG_FLAG_AutoConversationLookAts = 98,
///     CPED_CONFIG_FLAG_UsingCrouchedPedCapsule = 99,
///     CPED_CONFIG_FLAG_HasDeadPedBeenReported = 100,
///     CPED_CONFIG_FLAG_ForcedAim = 101,
///     CPED_CONFIG_FLAG_SteersAroundPeds = 102,
///     CPED_CONFIG_FLAG_SteersAroundObjects = 103,
///     CPED_CONFIG_FLAG_OpenDoorArmIK = 104,
///     CPED_CONFIG_FLAG_ForceReload = 105,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromVehicleImpact = 106,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromBulletImpact = 107,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromExplosions = 108,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromFire = 109,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromElectrocution = 110,
///     CPED_CONFIG_FLAG_IsBeingDraggedToSafety = 111,
///     CPED_CONFIG_FLAG_HasBeenDraggedToSafety = 112,
///     CPED_CONFIG_FLAG_KeepWeaponHolsteredUnlessFired = 113,
///     CPED_CONFIG_FLAG_ForceScriptControlledKnockout = 114,
///     CPED_CONFIG_FLAG_FallOutOfVehicleWhenKilled = 115,
///     CPED_CONFIG_FLAG_GetOutBurningVehicle = 116,
///     CPED_CONFIG_FLAG_BumpedByPlayer = 117,
///     CPED_CONFIG_FLAG_RunFromFiresAndExplosions = 118,
///     CPED_CONFIG_FLAG_TreatAsPlayerDuringTargeting = 119,
///     CPED_CONFIG_FLAG_IsHandCuffed = 120,
///     CPED_CONFIG_FLAG_IsAnkleCuffed = 121,
///     CPED_CONFIG_FLAG_DisableMelee = 122,
///     CPED_CONFIG_FLAG_DisableUnarmedDrivebys = 123,
///     CPED_CONFIG_FLAG_JustGetsPulledOutWhenElectrocuted = 124,
///     CPED_CONFIG_FLAG_UNUSED_REPLACE_ME = 125,
///     CPED_CONFIG_FLAG_WillNotHotwireLawEnforcementVehicle = 126,
///     CPED_CONFIG_FLAG_WillCommandeerRatherThanJack = 127,
///     CPED_CONFIG_FLAG_CanBeAgitated = 128,
///     CPED_CONFIG_FLAG_ForcePedToFaceLeftInCover = 129,
///     CPED_CONFIG_FLAG_ForcePedToFaceRightInCover = 130,
///     CPED_CONFIG_FLAG_BlockPedFromTurningInCover = 131,
///     CPED_CONFIG_FLAG_KeepRelationshipGroupAfterCleanUp = 132,
///     CPED_CONFIG_FLAG_ForcePedToBeDragged = 133,
///     CPED_CONFIG_FLAG_PreventPedFromReactingToBeingJacked = 134,
///     CPED_CONFIG_FLAG_IsScuba = 135,
///     CPED_CONFIG_FLAG_WillArrestRatherThanJack = 136,
///     CPED_CONFIG_FLAG_RemoveDeadExtraFarAway = 137,
///     CPED_CONFIG_FLAG_RidingTrain = 138,
///     CPED_CONFIG_FLAG_ArrestResult = 139,
///     CPED_CONFIG_FLAG_CanAttackFriendly = 140,
///     CPED_CONFIG_FLAG_WillJackAnyPlayer = 141,
///     CPED_CONFIG_FLAG_BumpedByPlayerVehicle = 142,
///     CPED_CONFIG_FLAG_DodgedPlayerVehicle = 143,
///     CPED_CONFIG_FLAG_WillJackWantedPlayersRatherThanStealCar = 144,
///     CPED_CONFIG_FLAG_NoCopWantedAggro = 145,
///     CPED_CONFIG_FLAG_DisableLadderClimbing = 146,
///     CPED_CONFIG_FLAG_StairsDetected = 147,
///     CPED_CONFIG_FLAG_SlopeDetected = 148,
///     CPED_CONFIG_FLAG_HelmetHasBeenShot = 149,
///     CPED_CONFIG_FLAG_CowerInsteadOfFlee = 150,
///     CPED_CONFIG_FLAG_CanActivateRagdollWhenVehicleUpsideDown = 151,
///     CPED_CONFIG_FLAG_AlwaysRespondToCriesForHelp = 152,
///     CPED_CONFIG_FLAG_DisableBloodPoolCreation = 153,
///     CPED_CONFIG_FLAG_ShouldFixIfNoCollision = 154,
///     CPED_CONFIG_FLAG_CanPerformArrest = 155,
///     CPED_CONFIG_FLAG_CanPerformUncuff = 156,
///     CPED_CONFIG_FLAG_CanBeArrested = 157,
///     CPED_CONFIG_FLAG_MoverConstrictedByOpposingCollisions = 158,
///     CPED_CONFIG_FLAG_PlayerPreferFrontSeatMP = 159,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromImpactObject = 160,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromMelee = 161,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromWaterJet = 162,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromDrowning = 163,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromFalling = 164,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromRubberBullet = 165,
///     CPED_CONFIG_FLAG_IsInjured = 166,
///     CPED_CONFIG_FLAG_DontEnterVehiclesInPlayersGroup = 167,
///     CPED_CONFIG_FLAG_SwimmingTasksRunning = 168,
///     CPED_CONFIG_FLAG_PreventAllMeleeTaunts = 169,
///     CPED_CONFIG_FLAG_ForceDirectEntry = 170,
///     CPED_CONFIG_FLAG_AlwaysSeeApproachingVehicles = 171,
///     CPED_CONFIG_FLAG_CanDiveAwayFromApproachingVehicles = 172,
///     CPED_CONFIG_FLAG_AllowPlayerToInterruptVehicleEntryExit = 173,
///     CPED_CONFIG_FLAG_OnlyAttackLawIfPlayerIsWanted = 174,
///     CPED_CONFIG_FLAG_PlayerInContactWithKinematicPed = 175,
///     CPED_CONFIG_FLAG_PlayerInContactWithSomethingOtherThanKinematicPed = 176,
///     CPED_CONFIG_FLAG_PedsJackingMeDontGetIn = 177,
///     CPED_CONFIG_FLAG_AdditionalRappellingPed = 178,
///     CPED_CONFIG_FLAG_PedIgnoresAnimInterruptEvents = 179,
///     CPED_CONFIG_FLAG_IsInCustody = 180,
///     CPED_CONFIG_FLAG_ForceStandardBumpReactionThresholds = 181,
///     CPED_CONFIG_FLAG_LawWillOnlyAttackIfPlayerIsWanted = 182,
///     CPED_CONFIG_FLAG_IsAgitated = 183,
///     CPED_CONFIG_FLAG_PreventAutoShuffleToDriversSeat = 184,
///     CPED_CONFIG_FLAG_UseKinematicModeWhenStationary = 185,
///     CPED_CONFIG_FLAG_EnableWeaponBlocking = 186,
///     CPED_CONFIG_FLAG_HasHurtStarted = 187,
///     CPED_CONFIG_FLAG_DisableHurt = 188,
///     CPED_CONFIG_FLAG_PlayerIsWeird = 189,
///     CPED_CONFIG_FLAG_PedHadPhoneConversation = 190,
///     CPED_CONFIG_FLAG_BeganCrossingRoad = 191,
///     CPED_CONFIG_FLAG_WarpIntoLeadersVehicle = 192,
///     CPED_CONFIG_FLAG_DoNothingWhenOnFootByDefault = 193,
///     CPED_CONFIG_FLAG_UsingScenario = 194,
///     CPED_CONFIG_FLAG_VisibleOnScreen = 195,
///     CPED_CONFIG_FLAG_DontCollideWithKinematic = 196,
///     CPED_CONFIG_FLAG_ActivateOnSwitchFromLowPhysicsLod = 197,
///     CPED_CONFIG_FLAG_DontActivateRagdollOnPedCollisionWhenDead = 198,
///     CPED_CONFIG_FLAG_DontActivateRagdollOnVehicleCollisionWhenDead = 199,
///     CPED_CONFIG_FLAG_HasBeenInArmedCombat = 200,
///     CPED_CONFIG_FLAG_UseDiminishingAmmoRate = 201,
///     CPED_CONFIG_FLAG_Avoidance_Ignore_All = 202,
///     CPED_CONFIG_FLAG_Avoidance_Ignored_by_All = 203,
///     CPED_CONFIG_FLAG_Avoidance_Ignore_Group1 = 204,
///     CPED_CONFIG_FLAG_Avoidance_Member_of_Group1 = 205,
///     CPED_CONFIG_FLAG_ForcedToUseSpecificGroupSeatIndex = 206,
///     CPED_CONFIG_FLAG_LowPhysicsLodMayPlaceOnNavMesh = 207,
///     CPED_CONFIG_FLAG_DisableExplosionReactions = 208,
///     CPED_CONFIG_FLAG_DodgedPlayer = 209,
///     CPED_CONFIG_FLAG_WaitingForPlayerControlInterrupt = 210,
///     CPED_CONFIG_FLAG_ForcedToStayInCover = 211,
///     CPED_CONFIG_FLAG_GeneratesSoundEvents = 212,
///     CPED_CONFIG_FLAG_ListensToSoundEvents = 213,
///     CPED_CONFIG_FLAG_AllowToBeTargetedInAVehicle = 214,
///     CPED_CONFIG_FLAG_WaitForDirectEntryPointToBeFreeWhenExiting = 215,
///     CPED_CONFIG_FLAG_OnlyRequireOnePressToExitVehicle = 216,
///     CPED_CONFIG_FLAG_ForceExitToSkyDive = 217,
///     CPED_CONFIG_FLAG_SteersAroundVehicles = 218,
///     CPED_CONFIG_FLAG_AllowPedInVehiclesOverrideTaskFlags = 219,
///     CPED_CONFIG_FLAG_DontEnterLeadersVehicle = 220,
///     CPED_CONFIG_FLAG_DisableExitToSkyDive = 221,
///     CPED_CONFIG_FLAG_ScriptHasDisabledCollision = 222,
///     CPED_CONFIG_FLAG_UseAmbientModelScaling = 223,
///     CPED_CONFIG_FLAG_DontWatchFirstOnNextHurryAway = 224,
///     CPED_CONFIG_FLAG_DisablePotentialToBeWalkedIntoResponse = 225,
///     CPED_CONFIG_FLAG_DisablePedAvoidance = 226,
///     CPED_CONFIG_FLAG_ForceRagdollUponDeath = 227,
///     CPED_CONFIG_FLAG_CanLosePropsOnDamage = 228,
///     CPED_CONFIG_FLAG_DisablePanicInVehicle = 229,
///     CPED_CONFIG_FLAG_AllowedToDetachTrailer = 230,
///     CPED_CONFIG_FLAG_HasShotBeenReactedToFromFront = 231,
///     CPED_CONFIG_FLAG_HasShotBeenReactedToFromBack = 232,
///     CPED_CONFIG_FLAG_HasShotBeenReactedToFromLeft = 233,
///     CPED_CONFIG_FLAG_HasShotBeenReactedToFromRight = 234,
///     CPED_CONFIG_FLAG_AllowBlockDeadPedRagdollActivation = 235,
///     CPED_CONFIG_FLAG_IsHoldingProp = 236,
///     CPED_CONFIG_FLAG_BlocksPathingWhenDead = 237,
///     CPED_CONFIG_FLAG_ForcePlayNormalScenarioExitOnNextScriptCommand = 238,
///     CPED_CONFIG_FLAG_ForcePlayImmediateScenarioExitOnNextScriptCommand = 239,
///     CPED_CONFIG_FLAG_ForceSkinCharacterCloth = 240,
///     CPED_CONFIG_FLAG_LeaveEngineOnWhenExitingVehicles = 241,
///     CPED_CONFIG_FLAG_PhoneDisableTextingAnimations = 242,
///     CPED_CONFIG_FLAG_PhoneDisableTalkingAnimations = 243,
///     CPED_CONFIG_FLAG_PhoneDisableCameraAnimations = 244,
///     CPED_CONFIG_FLAG_DisableBlindFiringInShotReactions = 245,
///     CPED_CONFIG_FLAG_AllowNearbyCoverUsage = 246,
///     CPED_CONFIG_FLAG_InStrafeTransition = 247,
///     CPED_CONFIG_FLAG_CanPlayInCarIdles = 248,
///     CPED_CONFIG_FLAG_CanAttackNonWantedPlayerAsLaw = 249,
///     CPED_CONFIG_FLAG_WillTakeDamageWhenVehicleCrashes = 250,
///     CPED_CONFIG_FLAG_AICanDrivePlayerAsRearPassenger = 251,
///     CPED_CONFIG_FLAG_PlayerCanJackFriendlyPlayers = 252,
///     CPED_CONFIG_FLAG_OnStairs = 253,
///     CPED_CONFIG_FLAG_SimulatingAiming = 254,
///     CPED_CONFIG_FLAG_AIDriverAllowFriendlyPassengerSeatEntry = 255,
///     CPED_CONFIG_FLAG_ParentCarIsBeingRemoved = 256,
///     CPED_CONFIG_FLAG_AllowMissionPedToUseInjuredMovement = 257,
///     CPED_CONFIG_FLAG_CanLoseHelmetOnDamage = 258,
///     CPED_CONFIG_FLAG_NeverDoScenarioExitProbeChecks = 259,
///     CPED_CONFIG_FLAG_SuppressLowLODRagdollSwitchWhenCorpseSettles = 260,
///     CPED_CONFIG_FLAG_PreventUsingLowerPrioritySeats = 261,
///     CPED_CONFIG_FLAG_JustLeftVehicleNeedsReset = 262,
///     CPED_CONFIG_FLAG_TeleportIfCantReachPlayer = 263,
///     CPED_CONFIG_FLAG_PedsInVehiclePositionNeedsReset = 264,
///     CPED_CONFIG_FLAG_PedsFullyInSeat = 265,
///     CPED_CONFIG_FLAG_AllowPlayerLockOnIfFriendly = 266,
///     CPED_CONFIG_FLAG_UseCameraHeadingForDesiredDirectionLockOnTest = 267,
///     CPED_CONFIG_FLAG_TeleportToLeaderVehicle = 268,
///     CPED_CONFIG_FLAG_Avoidance_Ignore_WeirdPedBuffer = 269,
///     CPED_CONFIG_FLAG_OnStairSlope = 270,
///     CPED_CONFIG_FLAG_HasPlayedNMGetup = 271,
///     CPED_CONFIG_FLAG_DontBlipCop = 272,
///     CPED_CONFIG_FLAG_SpawnedAtExtendedRangeScenario = 273,
///     CPED_CONFIG_FLAG_WalkAlongsideLeaderWhenClose = 274,
///     CPED_CONFIG_FLAG_KillWhenTrapped = 275,
///     CPED_CONFIG_FLAG_EdgeDetected = 276,
///     CPED_CONFIG_FLAG_AlwaysWakeUpPhysicsOfIntersectedPeds = 277,
///     CPED_CONFIG_FLAG_EquippedAmbientLoadOutWeapon = 278,
///     CPED_CONFIG_FLAG_AvoidTearGas = 279,
///     CPED_CONFIG_FLAG_StoppedSpeechUponFreezing = 280,
///     CPED_CONFIG_FLAG_DisableGoToWritheWhenInjured = 281,
///     CPED_CONFIG_FLAG_OnlyUseForcedSeatWhenEnteringHeliInGroup = 282,
///     CPED_CONFIG_FLAG_ThrownFromVehicleDueToExhaustion = 283,
///     CPED_CONFIG_FLAG_UpdateEnclosedSearchRegion = 284,
///     CPED_CONFIG_FLAG_DisableWeirdPedEvents = 285,
///     CPED_CONFIG_FLAG_ShouldChargeNow = 286,
///     CPED_CONFIG_FLAG_RagdollingOnBoat = 287,
///     CPED_CONFIG_FLAG_HasBrandishedWeapon = 288,
///     CPED_CONFIG_FLAG_AllowMinorReactionsAsMissionPed = 289,
///     CPED_CONFIG_FLAG_BlockDeadBodyShockingEventsWhenDead = 290,
///     CPED_CONFIG_FLAG_PedHasBeenSeen = 291,
///     CPED_CONFIG_FLAG_PedIsInReusePool = 292,
///     CPED_CONFIG_FLAG_PedWasReused = 293,
///     CPED_CONFIG_FLAG_DisableShockingEvents = 294,
///     CPED_CONFIG_FLAG_MovedUsingLowLodPhysicsSinceLastActive = 295,
///     CPED_CONFIG_FLAG_NeverReactToPedOnRoof = 296,
///     CPED_CONFIG_FLAG_ForcePlayFleeScenarioExitOnNextScriptCommand = 297,
///     CPED_CONFIG_FLAG_JustBumpedIntoVehicle = 298,
///     CPED_CONFIG_FLAG_DisableShockingDrivingOnPavementEvents = 299,
///     CPED_CONFIG_FLAG_ShouldThrowSmokeNow = 300,
///     CPED_CONFIG_FLAG_DisablePedConstraints = 301,
///     CPED_CONFIG_FLAG_ForceInitialPeekInCover = 302,
///     CPED_CONFIG_FLAG_CreatedByDispatch = 303,
///     CPED_CONFIG_FLAG_PointGunLeftHandSupporting = 304,
///     CPED_CONFIG_FLAG_DisableJumpingFromVehiclesAfterLeader = 305,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromPlayerPedImpact = 306,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromAiRagdollImpact = 307,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromPlayerRagdollImpact = 308,
///     CPED_CONFIG_FLAG_DisableQuadrupedSpring = 309,
///     CPED_CONFIG_FLAG_IsInCluster = 310,
///     CPED_CONFIG_FLAG_ShoutToGroupOnPlayerMelee = 311,
///     CPED_CONFIG_FLAG_IgnoredByAutoOpenDoors = 312,
///     CPED_CONFIG_FLAG_PreferInjuredGetup = 313,
///     CPED_CONFIG_FLAG_ForceIgnoreMeleeActiveCombatant = 314,
///     CPED_CONFIG_FLAG_CheckLoSForSoundEvents = 315,
///     CPED_CONFIG_FLAG_JackedAbandonedCar = 316,
///     CPED_CONFIG_FLAG_CanSayFollowedByPlayerAudio = 317,
///     CPED_CONFIG_FLAG_ActivateRagdollFromMinorPlayerContact = 318,
///     CPED_CONFIG_FLAG_HasPortablePickupAttached = 319,
///     CPED_CONFIG_FLAG_ForcePoseCharacterCloth = 320,
///     CPED_CONFIG_FLAG_HasClothCollisionBounds = 321,
///     CPED_CONFIG_FLAG_HasHighHeels = 322,
///     CPED_CONFIG_FLAG_TreatAsAmbientPedForDriverLockOn = 323,
///     CPED_CONFIG_FLAG_DontBehaveLikeLaw = 324,
///     CPED_CONFIG_FLAG_SpawnedAtScenario = 325,
///     CPED_CONFIG_FLAG_DisablePoliceInvestigatingBody = 326,
///     CPED_CONFIG_FLAG_DisableWritheShootFromGround = 327,
///     CPED_CONFIG_FLAG_LowerPriorityOfWarpSeats = 328,
///     CPED_CONFIG_FLAG_DisableTalkTo = 329,
///     CPED_CONFIG_FLAG_DontBlip = 330,
///     CPED_CONFIG_FLAG_IsSwitchingWeapon = 331,
///     CPED_CONFIG_FLAG_IgnoreLegIkRestrictions = 332,
///     CPED_CONFIG_FLAG_ScriptForceNoTimesliceIntelligenceUpdate = 333,
///     CPED_CONFIG_FLAG_JackedOutOfMyVehicle = 334,
///     CPED_CONFIG_FLAG_WentIntoCombatAfterBeingJacked = 335,
///     CPED_CONFIG_FLAG_DontActivateRagdollForVehicleGrab = 336,
///     CPED_CONFIG_FLAG_ForcePackageCharacterCloth = 337,
///     CPED_CONFIG_FLAG_DontRemoveWithValidOrder = 338,
///     CPED_CONFIG_FLAG_AllowTaskDoNothingTimeslicing = 339,
///     CPED_CONFIG_FLAG_ForcedToStayInCoverDueToPlayerSwitch = 340,
///     CPED_CONFIG_FLAG_ForceProneCharacterCloth = 341,
///     CPED_CONFIG_FLAG_NotAllowedToJackAnyPlayers = 342,
///     CPED_CONFIG_FLAG_InToStrafeTransition = 343,
///     CPED_CONFIG_FLAG_KilledByStandardMelee = 344,
///     CPED_CONFIG_FLAG_AlwaysLeaveTrainUponArrival = 345,
///     CPED_CONFIG_FLAG_ForcePlayDirectedNormalScenarioExitOnNextScriptCommand = 346,
///     CPED_CONFIG_FLAG_OnlyWritheFromWeaponDamage = 347,
///     CPED_CONFIG_FLAG_UseSloMoBloodVfx = 348,
///     CPED_CONFIG_FLAG_EquipJetpack = 349,
///     CPED_CONFIG_FLAG_PreventDraggedOutOfCarThreatResponse = 350,
///     CPED_CONFIG_FLAG_ScriptHasCompletelyDisabledCollision = 351,
///     CPED_CONFIG_FLAG_NeverDoScenarioNavChecks = 352,
///     CPED_CONFIG_FLAG_ForceSynchronousScenarioExitChecking = 353,
///     CPED_CONFIG_FLAG_ThrowingGrenadeWhileAiming = 354,
///     CPED_CONFIG_FLAG_HeadbobToRadioEnabled = 355,
///     CPED_CONFIG_FLAG_ForceDeepSurfaceCheck = 356,
///     CPED_CONFIG_FLAG_DisableDeepSurfaceAnims = 357,
///     CPED_CONFIG_FLAG_DontBlipNotSynced = 358,
///     CPED_CONFIG_FLAG_IsDuckingInVehicle = 359,
///     CPED_CONFIG_FLAG_PreventAutoShuffleToTurretSeat = 360,
///     CPED_CONFIG_FLAG_DisableEventInteriorStatusCheck = 361,
///     CPED_CONFIG_FLAG_HasReserveParachute = 362,
///     CPED_CONFIG_FLAG_UseReserveParachute = 363,
///     CPED_CONFIG_FLAG_TreatDislikeAsHateWhenInCombat = 364,
///     CPED_CONFIG_FLAG_OnlyUpdateTargetWantedIfSeen = 365,
///     CPED_CONFIG_FLAG_AllowAutoShuffleToDriversSeat = 366,
///     CPED_CONFIG_FLAG_DontActivateRagdollFromSmokeGrenade = 367,
///     CPED_CONFIG_FLAG_LinkMBRToOwnerOnChain = 368,
///     CPED_CONFIG_FLAG_AmbientFriendBumpedByPlayer = 369,
///     CPED_CONFIG_FLAG_AmbientFriendBumpedByPlayerVehicle = 370,
///     CPED_CONFIG_FLAG_InFPSUnholsterTransition = 371,
///     CPED_CONFIG_FLAG_PreventReactingToSilencedCloneBullets = 372,
///     CPED_CONFIG_FLAG_DisableInjuredCryForHelpEvents = 373,
///     CPED_CONFIG_FLAG_NeverLeaveTrain = 374,
///     CPED_CONFIG_FLAG_DontDropJetpackOnDeath = 375,
///     CPED_CONFIG_FLAG_UseFPSUnholsterTransitionDuringCombatRoll = 376,
///     CPED_CONFIG_FLAG_ExitingFPSCombatRoll = 377,
///     CPED_CONFIG_FLAG_ScriptHasControlOfPlayer = 378,
///     CPED_CONFIG_FLAG_PlayFPSIdleFidgetsForProjectile = 379,
///     CPED_CONFIG_FLAG_DisableAutoEquipHelmetsInBikes = 380,
///     CPED_CONFIG_FLAG_DisableAutoEquipHelmetsInAircraft = 381,
///     CPED_CONFIG_FLAG_WasPlayingFPSGetup = 382,
///     CPED_CONFIG_FLAG_WasPlayingFPSMeleeActionResult = 383,
///     CPED_CONFIG_FLAG_PreferNoPriorityRemoval = 384,
///     CPED_CONFIG_FLAG_FPSFidgetsAbortedOnFire = 385,
///     CPED_CONFIG_FLAG_ForceFPSIKWithUpperBodyAnim = 386,
///     CPED_CONFIG_FLAG_SwitchingCharactersInFirstPerson = 387,
///     CPED_CONFIG_FLAG_IsClimbingLadder = 388,
///     CPED_CONFIG_FLAG_HasBareFeet = 389,
///     CPED_CONFIG_FLAG_UNUSED_REPLACE_ME_2 = 390,
///     CPED_CONFIG_FLAG_GoOnWithoutVehicleIfItIsUnableToGetBackToRoad = 391,
///     CPED_CONFIG_FLAG_BlockDroppingHealthSnacksOnDeath = 392,
///     CPED_CONFIG_FLAG_ResetLastVehicleOnVehicleExit = 393,
///     CPED_CONFIG_FLAG_ForceThreatResponseToNonFriendToFriendMeleeActions = 394,
///     CPED_CONFIG_FLAG_DontRespondToRandomPedsDamage = 395,
///     CPED_CONFIG_FLAG_AllowContinuousThreatResponseWantedLevelUpdates = 396,
///     CPED_CONFIG_FLAG_KeepTargetLossResponseOnCleanup = 397,
///     CPED_CONFIG_FLAG_PlayersDontDragMeOutOfCar = 398,
///     CPED_CONFIG_FLAG_BroadcastRepondedToThreatWhenGoingToPointShooting = 399,
///     CPED_CONFIG_FLAG_IgnorePedTypeForIsFriendlyWith = 400,
///     CPED_CONFIG_FLAG_TreatNonFriendlyAsHateWhenInCombat = 401,
///     CPED_CONFIG_FLAG_DontLeaveVehicleIfLeaderNotInVehicle = 402,
///     CPED_CONFIG_FLAG_ChangeFromPermanentToAmbientPopTypeOnMigration = 403,
///     CPED_CONFIG_FLAG_AllowMeleeReactionIfMeleeProofIsOn = 404,
///     CPED_CONFIG_FLAG_UsingLowriderLeans = 405,
///     CPED_CONFIG_FLAG_UsingAlternateLowriderLeans = 406,
///     CPED_CONFIG_FLAG_UseNormalExplosionDamageWhenBlownUpInVehicle = 407,
///     CPED_CONFIG_FLAG_DisableHomingMissileLockForVehiclePedInside = 408,
///     CPED_CONFIG_FLAG_DisableTakeOffScubaGear = 409,
///     CPED_CONFIG_FLAG_IgnoreMeleeFistWeaponDamageMult = 410,
///     CPED_CONFIG_FLAG_LawPedsCanFleeFromNonWantedPlayer = 411,
///     CPED_CONFIG_FLAG_ForceBlipSecurityPedsIfPlayerIsWanted = 412,
///     CPED_CONFIG_FLAG_IsHolsteringWeapon = 413,
///     CPED_CONFIG_FLAG_UseGoToPointForScenarioNavigation = 414,
///     CPED_CONFIG_FLAG_DontClearLocalPassengersWantedLevel = 415,
///     CPED_CONFIG_FLAG_BlockAutoSwapOnWeaponPickups = 416,
///     CPED_CONFIG_FLAG_ThisPedIsATargetPriorityForAI = 417,
///     CPED_CONFIG_FLAG_IsSwitchingHelmetVisor = 418,
///     CPED_CONFIG_FLAG_ForceHelmetVisorSwitch = 419,
///     CPED_CONFIG_FLAG_IsPerformingVehicleMelee = 420,
///     CPED_CONFIG_FLAG_UseOverrideFootstepPtFx = 421,
///     CPED_CONFIG_FLAG_DisableVehicleCombat = 422,
///     CPED_CONFIG_FLAG_TreatAsFriendlyForTargetingAndDamage = 423,
///     CPED_CONFIG_FLAG_AllowBikeAlternateAnimations = 424,
///     CPED_CONFIG_FLAG_TreatAsFriendlyForTargetingAndDamageNonSynced = 425,
///     CPED_CONFIG_FLAG_UseLockpickVehicleEntryAnimations = 426,
///     CPED_CONFIG_FLAG_IgnoreInteriorCheckForSprinting = 427,
///     CPED_CONFIG_FLAG_SwatHeliSpawnWithinLastSpottedLocation = 428,
///     CPED_CONFIG_FLAG_DisableStartEngine = 429,
///     CPED_CONFIG_FLAG_IgnoreBeingOnFire = 430,
///     CPED_CONFIG_FLAG_DisableTurretOrRearSeatPreference = 431,
///     CPED_CONFIG_FLAG_DisableWantedHelicopterSpawning = 432,
///     CPED_CONFIG_FLAG_UseTargetPerceptionForCreatingAimedAtEvents = 433,
///     CPED_CONFIG_FLAG_DisableHomingMissileLockon = 434,
///     CPED_CONFIG_FLAG_ForceIgnoreMaxMeleeActiveSupportCombatants = 435,
///     CPED_CONFIG_FLAG_StayInDefensiveAreaWhenInVehicle = 436,
///     CPED_CONFIG_FLAG_DontShoutTargetPosition = 437,
///     CPED_CONFIG_FLAG_DisableHelmetArmor = 438,
///     CPED_CONFIG_FLAG_CreatedByConcealedPlayer = 439,
///     CPED_CONFIG_FLAG_PermanentlyDisablePotentialToBeWalkedIntoResponse = 440,
///     CPED_CONFIG_FLAG_PreventVehExitDueToInvalidWeapon = 441,
///     CPED_CONFIG_FLAG_IgnoreNetSessionFriendlyFireCheckForAllowDamage = 442,
///     CPED_CONFIG_FLAG_DontLeaveCombatIfTargetPlayerIsAttackedByPolice = 443,
///     CPED_CONFIG_FLAG_CheckLockedBeforeWarp = 444,
///     CPED_CONFIG_FLAG_DontShuffleInVehicleToMakeRoom = 445,
///     CPED_CONFIG_FLAG_GiveWeaponOnGetup = 446,
///     CPED_CONFIG_FLAG_DontHitVehicleWithProjectiles = 447,
///     CPED_CONFIG_FLAG_DisableForcedEntryForOpenVehiclesFromTryLockedDoor = 448,
///     CPED_CONFIG_FLAG_FiresDummyRockets = 449,
///     CPED_CONFIG_FLAG_PedIsArresting = 450,
///     CPED_CONFIG_FLAG_IsDecoyPed = 451,
///     CPED_CONFIG_FLAG_HasEstablishedDecoy = 452,
///     CPED_CONFIG_FLAG_BlockDispatchedHelicoptersFromLanding = 453,
///     CPED_CONFIG_FLAG_DontCryForHelpOnStun = 454,
///     CPED_CONFIG_FLAG_HitByTranqWeapon = 455,
///     CPED_CONFIG_FLAG_CanBeIncapacitated = 456,
///     CPED_CONFIG_FLAG_ForcedAimFromArrest = 457,
///     CPED_CONFIG_FLAG_DontChangeTargetFromMelee = 458,
///     _0x4376ABF2 = 459,
///     CPED_CONFIG_FLAG_RagdollFloatsIndefinitely = 460,
///     CPED_CONFIG_FLAG_BlockElectricWeaponDamage = 461,
///     _0x262A3B8E = 462,
///     _0x1AA79A25 = 463,
/// }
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

/// Sets Ped Default Clothes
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

/// Used for freemode (online) characters.
///
/// Indices:
///
/// 1.  black
/// 2.  very light blue/green
/// 3.  dark blue
/// 4.  brown
/// 5.  darker brown
/// 6.  light brown
/// 7.  blue
/// 8.  light blue
/// 9.  pink
/// 10. yellow
/// 11. purple
/// 12. black
/// 13. dark green
/// 14. light brown
/// 15. yellow/black pattern
/// 16. light colored spiral pattern
/// 17. shiny red
/// 18. shiny half blue/half red
/// 19. half black/half light blue
/// 20. white/red perimter
/// 21. green snake
/// 22. red snake
/// 23. dark blue snake
/// 24. dark yellow
/// 25. bright yellow
/// 26. all black
/// 27. red small pupil
/// 28. devil blue/black
/// 29. white small pupil
/// 30. glossed over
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

/// Sets the various freemode face features, e.g. nose length, chin shape.
///
/// **Indexes (From 0 to 19):**
///
/// Parentheses indicate morph scale/direction as in (-1.0 to 1.0)
///
/// *   **0**: Nose Width (Thin/Wide)
/// *   **1**: Nose Peak (Up/Down)
/// *   **2**: Nose Length (Long/Short)
/// *   **3**: Nose Bone Curveness (Crooked/Curved)
/// *   **4**: Nose Tip (Up/Down)
/// *   **5**: Nose Bone Twist (Left/Right)
/// *   **6**: Eyebrow (Up/Down)
/// *   **7**: Eyebrow (In/Out)
/// *   **8**: Cheek Bones (Up/Down)
/// *   **9**: Cheek Sideways Bone Size (In/Out)
/// *   **10**: Cheek Bones Width (Puffed/Gaunt)
/// *   **11**: Eye Opening (Both) (Wide/Squinted)
/// *   **12**: Lip Thickness (Both) (Fat/Thin)
/// *   **13**: Jaw Bone Width (Narrow/Wide)
/// *   **14**: Jaw Bone Shape (Round/Square)
/// *   **15**: Chin Bone (Up/Down)
/// *   **16**: Chin Bone Length (In/Out or Backward/Forward)
/// *   **17**: Chin Bone Shape (Pointed/Square)
/// *   **18**: Chin Hole (Chin Bum)
/// *   **19**: Neck Thickness (Thin/Thick)
///
/// **Note:**
///
/// You may need to call [`SetPedHeadBlendData`](#\_0x9414E18B9434C2FE) prior to calling this native in order for it to work.
///
/// # Parameters
///
/// - `ped`: The ped entity
/// - `index`: An integer ranging from 0 to 19
/// - `scale`: A float ranging from -1.0 to 1.0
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

/// Sets the tint index for the hair on the specified ped.
///
/// ```text
/// NativeDB Introduced: v323
/// ```
///
/// # Parameters
///
/// - `ped`: The Ped whose hair tint is to be set.
/// - `color_id`: The tint index for the primary hair color.
/// - `highlight_color_id`: The tint index for the hair highlight color.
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

/// For more info and the list of faceIDs please refer to [this](https://gtaforums.com/topic/858970-all-gtao-face-ids-pedset-ped-head-blend-data-explained) topic. Note that the Skin and Shape IDs are shared. This native will use this same list for both Skin and Shape IDs.
///
/// **Other information:**
///
/// IDs start at zero and go Male Non-DLC, Female Non-DLC, Male DLC, and Female DLC.
///
/// This native function is often called prior to calling natives such as:
///
/// *   [`SetPedHairColor`](#\_0xA23FE32C)
/// *   [`SetPedHeadOverlayColor`](#\_0x78935A27)
/// *   [`SetPedHeadOverlay`](#\_0xD28DBA90)
/// *   [`SetPedFaceFeature`](#\_0x6C8D4458)
///
/// # Parameters
///
/// - `ped`: The ped entity
/// - `shape_first_id`: Controls the shape of the first ped's face
/// - `shape_second_id`: Controls the shape of the second ped's face
/// - `shape_third_id`: Controls the shape of the third ped's face
/// - `skin_first_id`: Controls the first id's skin tone
/// - `skin_second_id`: Controls the second id's skin tone
/// - `skin_third_id`: Controls the third id's skin tone
/// - `shape_mix`: 0.0 - 1.0 Of whose characteristics to take Mother -> Father (shapeFirstID and shapeSecondID)
/// - `skin_mix`: 0.0 - 1.0 Of whose characteristics to take Mother -> Father (skinFirstID and skinSecondID)
/// - `third_mix`: Overrides the others in favor of the third IDs.
/// - `is_parent`: IsParent is set for "children" of the player character's grandparents during old-gen character creation. It has unknown effect otherwise.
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

/// ```text
/// OverlayID ranges from 0 to 12, index from 0 to _GET_NUM_OVERLAY_VALUES(overlayID)-1, and opacity from 0.0 to 1.0.
/// overlayID       Part                  Index, to disable
/// 0               Blemishes             0 - 23, 255
/// 1               Facial Hair           0 - 28, 255
/// 2               Eyebrows              0 - 33, 255
/// 3               Ageing                0 - 14, 255
/// 4               Makeup                0 - 74, 255
/// 5               Blush                 0 - 6, 255
/// 6               Complexion            0 - 11, 255
/// 7               Sun Damage            0 - 10, 255
/// 8               Lipstick              0 - 9, 255
/// 9               Moles/Freckles        0 - 17, 255
/// 10              Chest Hair            0 - 16, 255
/// 11              Body Blemishes        0 - 11, 255
/// 12              Add Body Blemishes    0 - 1, 255
/// ```
///
/// **Note:**
///
/// You may need to call [`SetPedHeadBlendData`](#\_0x9414E18B9434C2FE) prior to calling this native in order for it to work.
///
/// # Parameters
///
/// - `ped`: The ped entity
/// - `overlay_id`: The overlay id displayed up above.
/// - `index`: An integer representing the index (from 0 to `_GET_NUM_OVERLAY_VALUES(overlayID)-1`)
/// - `opacity`: A float ranging from 0.0 to 1.0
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

/// ```text
/// Used for freemode (online) characters.
/// Called after SET_PED_HEAD_OVERLAY().
/// ```
///
/// **Note:**
///
/// You may need to call [`SetPedHeadBlendData`](#\_0x9414E18B9434C2FE) prior to calling this native in order for it to work.
///
/// # Parameters
///
/// - `ped`: The ped entity
/// - `overlay_id`: An integer representing the overlay id
/// - `color_type`: 1 for eyebrows, beards, makeup, and chest hair; 2 for blush and lipstick; and 0 otherwise, though not called in those cases.
/// - `color_id`: An integer representing the primary color id
/// - `second_color_id`: An integer representing the secondary color id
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

/// SET_PED_INTO_VEHICLE
///
/// # Parameters
///
/// - `seat_index`: See eSeatPosition declared in [`IS_VEHICLE_SEAT_FREE`](#\_0x22AC59A870E6A669). -2 for the first available seat.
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

/// This native is used to set prop variation on a ped. Components, drawables and textures IDs are related to the ped model.
///
/// ### MP Freemode list of props
///
/// **0**: Hats
/// **1**: Glasses
/// **2**: Ears
/// **6**: Watches
/// **7**: Bracelets
///
/// List of Prop IDs
///
/// ```text
/// enum eAnchorPoints
/// {
///     ANCHOR_HEAD = 0, // "p_head"
///     ANCHOR_EYES = 1, // "p_eyes"
///     ANCHOR_EARS = 2, // "p_ears"
///     ANCHOR_MOUTH = 3, // "p_mouth"
///     ANCHOR_LEFT_HAND = 4, // "p_lhand"
///     ANCHOR_RIGHT_HAND = 5, // "p_rhand"
///     ANCHOR_LEFT_WRIST = 6, // "p_lwrist"
///     ANCHOR_RIGHT_WRIST = 7, // "p_rwrist"
///     ANCHOR_HIP = 8, // "p_lhip"
///     ANCHOR_LEFT_FOOT = 9, // "p_lfoot"
///     ANCHOR_RIGHT_FOOT = 10, // "p_rfoot"
///     ANCHOR_PH_L_HAND = 11, // "ph_lhand"
///     ANCHOR_PH_R_HAND = 12, // "ph_rhand"
///     NUM_ANCHORS = 13,
/// };
/// ```
///
/// # Parameters
///
/// - `ped`: The ped handle.
/// - `component_id`: The component that you want to set. Refer to [SET_PED_COMPONENT_VARIATION](#\_0x262B14F48D29DE80).
/// - `drawable_id`: The drawable id that is going to be set. Refer to [GET_NUMBER_OF_PED_PROP_DRAWABLE_VARIATIONS](#\_0x5FAF9754E789FB47).
/// - `texture_id`: The texture id of the drawable. Refer to [GET_NUMBER_OF_PED_PROP_TEXTURE_VARIATIONS](#\_0xA6E7F1CEB523E171).
/// - `attach`: Attached or not.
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

/// p1 is always 0 in R* scripts; and a quick disassembly seems to indicate that p1 is unused.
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

/// SET_PED_RANDOM_PROPS
///
/// # Parameters
///
/// - `ped`: The ped handle.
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

/// PED::SET_PED_RESET_FLAG(PLAYER::PLAYER_PED_ID(), 240, 1);
/// Known values:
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

/// p4/p5: Unusued in TU27
///
/// ### Ragdoll Types
///
/// **0**: CTaskNMRelax
/// **1**: CTaskNMScriptControl: Hardcoded not to work in networked environments.
/// **Else**: CTaskNMBalance
///
/// # Parameters
///
/// - `ped`: The ped to ragdoll.
/// - `min_time`: Time(ms) Ped is in ragdoll mode; only applies to ragdoll types 0 and not 1.
/// - `b_abort_if_injured`: unused
/// - `b_abort_if_dead`: unused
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

/// cpp
/// enum eNMFallType {
///     TYPE_FROM_HIGH = 0,
///     TYPE_OVER_WALL = 1,
///     TYPE_DOWN_STAIRS = 2,
///     TYPE_DIE_TYPES = 3,
///     TYPE_DIE_FROM_HIGH = 4,
///     TYPE_DIE_OVER_WALL = 5,
///     TYPE_DIE_DOWN_STAIRS = 6
/// }
/// ```text
///
/// ```
/// Return variable is never used in R*'s scripts.
/// Not sure what p2 does. It seems like it would be a time judging by it's usage in R*'s scripts, but didn't seem to affect anything in my testings.
/// x, y, and z are coordinates, most likely to where the ped will fall.
/// p7 is probably the force of the fall, but untested, so I left the variable name the same.
/// p8 to p13 are always 0f in R*'s scripts.
/// (Simplified) Example of the usage of the function from R*'s scripts:
/// ped::set_ped_to_ragdoll_with_fall(ped, 1500, 2000, 1, -entity::get_entity_forward_vector(ped), 1f, 0f, 0f, 0f, 0f, 0f, 0f);
///
/// # Parameters
///
/// - `ped`: The ped to ragdoll.
/// - `n_fall_type`: The type of fall.
/// - `dir_x`: The x direction of the fall.
/// - `dir_y`: The y direction of the fall.
/// - `dir_z`: The z direction of the fall.
/// - `f_ground_height`: The ground height (z).
/// - `grab1_x`: unused
/// - `grab1_y`: unused
/// - `grab1_z`: unused
/// - `grab2_x`: unused
/// - `grab2_y`: unused
/// - `grab2_z`: unused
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

/// Flags:
/// SPC_AMBIENT_SCRIPT = (1 << 1),
/// SPC_CLEAR_TASKS = (1 << 2),
/// SPC_REMOVE_FIRES = (1 << 3),
/// SPC_REMOVE_EXPLOSIONS = (1 << 4),
/// SPC_REMOVE_PROJECTILES = (1 << 5),
/// SPC_DEACTIVATE_GADGETS = (1 << 6),
/// SPC_REENABLE_CONTROL_ON_DEATH = (1 << 7),
/// SPC_LEAVE_CAMERA_CONTROL_ON = (1 << 8),
/// SPC_ALLOW_PLAYER_DAMAGE = (1 << 9),
/// SPC_DONT_STOP_OTHER_CARS_AROUND_PLAYER = (1 << 10),
/// SPC_PREVENT_EVERYBODY_BACKOFF = (1 << 11),
/// SPC_ALLOW_PAD_SHAKE = (1 << 12)
/// See: https://alloc8or.re/gta5/doc/enums/eSetPlayerControlFlag.txt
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

/// Sets the culling radius for the specified player.
/// Set to `0.0` to reset.
///
/// **WARNING**: Culling natives are deprecated and have known, [unfixable issues](https://forum.cfx.re/t/issue-with-culling-radius-and-server-side-entities/4900677/4)
///
/// # Parameters
///
/// - `player_src`: The player to set the culling radius for.
/// - `radius`: The radius.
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

/// Make the player impervious to all forms of damage.
///
/// # Parameters
///
/// - `player`: The player index.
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

/// Set the model for a specific Player. Note that this will destroy the current Ped for the Player and create a new one, any reference to the old ped will be invalid after calling this.
///
/// As per usual, make sure to request the model first and wait until it has loaded.
///
/// # Parameters
///
/// - `player`: The player to set the model for
/// - `model`: The model to use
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

/// Changes the name of a player, both for the server (`GET_PLAYER_NAME`, player lists) and for other
/// clients in-game.
///
/// The name gets normalized the same way names sent on connection are: it is limited to 200 bytes and
/// invalid UTF-8 sequences get replaced.
///
/// This can be used during `playerConnecting` as well as afterwards. Changing the name triggers the
/// `onPlayerNameChanged` server event.
///
/// # Parameters
///
/// - `player_src`: The player to change the name of.
/// - `name`: The new name for the player.
///
/// # Returns
///
/// `true` if the name was changed, `false` if the player didn't exist, the name was empty/invalid, or
/// the player already had this name.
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

/// Sets the routing bucket for the specified player.
///
/// Routing buckets are also known as 'dimensions' or 'virtual worlds' in past echoes, however they are population-aware.
///
/// # Parameters
///
/// - `player_src`: The player to set the routing bucket for.
/// - `bucket`: The bucket ID.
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

/// SET_PLAYER_WANTED_LEVEL
///
/// # Parameters
///
/// - `player`: the target player
/// - `wanted_level`: the wanted level 1-5
/// - `delayed_response`: false = 0-10sec police spawn response time, true = 10-20sec police spawn response time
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

/// A setter for [GET_RESOURCE_KVP_STRING](#\_0x5240DA5A).
///
/// # Parameters
///
/// - `key`: The key to set
/// - `value`: The value to write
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

/// A setter for [GET_RESOURCE_KVP_FLOAT](#\_0x35BDCEEA).
///
/// # Parameters
///
/// - `key`: The key to set
/// - `value`: The value to write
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

/// Nonsynchronous [SET_RESOURCE_KVP_FLOAT](#\_0x9ADD2938) operation; see [FLUSH_RESOURCE_KVP](#\_0x5240DA5A).
///
/// # Parameters
///
/// - `key`: The key to set
/// - `value`: The value to write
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

/// A setter for [GET_RESOURCE_KVP_INT](#\_0x557B586A).
///
/// # Parameters
///
/// - `key`: The key to set
/// - `value`: The value to write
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

/// Nonsynchronous [SET_RESOURCE_KVP_INT](#\_0x6A2B1E8) operation; see [FLUSH_RESOURCE_KVP](#\_0x5240DA5A).
///
/// # Parameters
///
/// - `key`: The key to set
/// - `value`: The value to write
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

/// Nonsynchronous [SET_RESOURCE_KVP](#\_0x21C7A35B) operation; see [FLUSH_RESOURCE_KVP](#\_0x5240DA5A).
///
/// # Parameters
///
/// - `key`: The key to set
/// - `value`: The value to write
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

/// Sets the entity lockdown mode for a specific routing bucket.
///
/// Lockdown modes are:
///
/// | Mode       | Meaning                                                    |
/// | ---------- | ---------------------------------------------------------- |
/// | `strict`   | No entities can be created by clients at all.              |
/// | `relaxed`  | Only script-owned entities created by clients are blocked. |
/// | `inactive` | Clients can create any entity they want.                   |
///
/// # Parameters
///
/// - `bucket_id`: The routing bucket ID to adjust.
/// - `mode`: One of aforementioned modes.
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

/// Sets whether or not the specified routing bucket has automatically-created population enabled.
///
/// # Parameters
///
/// - `bucket_id`: The routing bucket ID to adjust.
/// - `mode`: `true` to enable population, `false` to disable population.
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

/// Internal function for setting a state bag value.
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

/// SET_VEHICLE_ALARM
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

/// p2 often set to 1000.0 in the decompiled scripts.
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

/// Sets the selected vehicle's colors to their default value (specific variant specified using the colorCombination parameter).
///
/// Range of possible values for colorCombination is currently unknown, I couldn't find where these values are stored either (Disquse's guess was vehicles.meta but I haven't seen it in there.)
///
/// # Parameters
///
/// - `vehicle`: The vehicle to modify.
/// - `color_combination`: One of the default color values of the vehicle.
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

/// colorPrimary & colorSecondary are the paint indexes for the vehicle.
///
/// For a list of valid paint indexes, view: pastebin.com/pwHci0xK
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

/// p1, p2, p3 are RGB values for color (255,0,0 for Red, ect)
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

/// p1, p2, p3 are RGB values for color (255,0,0 for Red, ect)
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

/// Sets the dirt level of the passed vehicle.
///
/// # Parameters
///
/// - `vehicle`: The vehicle to set.
/// - `dirt_level`: A number between 0.0 and 15.0 representing the vehicles dirt level.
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

/// See eDoorId declared in [`SET_VEHICLE_DOOR_SHUT`](#\_0x93D9BD300D7789E5)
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

/// Locks the doors of a specified vehicle to a defined lock state, affecting how players and NPCs can interact with the vehicle.
///
/// ```text
/// NativeDB Introduced: v323
/// ```
///
/// ```text
/// enum eVehicleLockState {
///     // No specific lock state, vehicle behaves according to the game's default settings.
///     VEHICLELOCK_NONE = 0,
///     // Vehicle is fully unlocked, allowing free entry by players and NPCs.
///     VEHICLELOCK_UNLOCKED = 1,
///     // Vehicle is locked, preventing entry by players and NPCs.
///     VEHICLELOCK_LOCKED = 2,
///     // Vehicle locks out only players, allowing NPCs to enter.
///     VEHICLELOCK_LOCKOUT_PLAYER_ONLY = 3,
///     // Vehicle is locked once a player enters, preventing others from entering.
///     VEHICLELOCK_LOCKED_PLAYER_INSIDE = 4,
///     // Vehicle starts in a locked state, but may be unlocked through game events.
///     VEHICLELOCK_LOCKED_INITIALLY = 5,
///     // Forces the vehicle's doors to shut and lock.
///     VEHICLELOCK_FORCE_SHUT_DOORS = 6,
///     // Vehicle is locked but can still be damaged.
///     VEHICLELOCK_LOCKED_BUT_CAN_BE_DAMAGED = 7,
///     // Vehicle is locked, but its trunk/boot remains unlocked.
///     VEHICLELOCK_LOCKED_BUT_BOOT_UNLOCKED = 8,
///     // Vehicle is locked and does not allow passengers, except for the driver.
///     VEHICLELOCK_LOCKED_NO_PASSENGERS = 9,
///     // Vehicle is completely locked, preventing entry entirely, even if previously inside.
///     VEHICLELOCK_CANNOT_ENTER = 10
/// };
///
/// ```
///
/// # Parameters
///
/// - `vehicle`: The vehicle whose doors are to be locked.
/// - `door_lock_status`: The lock state to apply to the vehicle's doors, see `eVehicleLockState`.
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

/// SET_VEHICLE_NUMBER_PLATE_TEXT
///
/// # Parameters
///
/// - `vehicle`: The vehicle to set the plate for
/// - `plate_text`: The text to set the plate to, 8 chars maximum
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

/// START_FIND_KVP
///
/// # Parameters
///
/// - `prefix`: A prefix match
///
/// # Returns
///
/// A KVP find handle to use with [FIND_KVP](#\_0xBD7BEBC5) and close with [END_FIND_KVP](#\_0xB3210203)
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

/// START_RESOURCE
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

/// STATE_BAG_HAS_KEY
///
/// # Parameters
///
/// - `bag_name`: The name of the bag.
/// - `key`: The key used to check data existence.
///
/// # Returns
///
/// Returns true if the data associated with the specified key exists; otherwise, returns false.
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

/// STOP_RESOURCE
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

/// Makes the specified ped attack the target ped.
/// p2 should be 0
/// p3 should be 16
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

/// Example:
/// TASK::TASK_DRIVE_BY(l_467[1/*22*/], PLAYER::PLAYER_PED_ID(), 0, 0.0, 0.0, 2.0, 300.0, 100, 0, ${firing_pattern_burst_fire_driveby});
/// Needs working example. Doesn't seem to do anything.
/// I marked p2 as targetVehicle as all these shooting related tasks seem to have that in common.
/// I marked p6 as distanceToShoot as if you think of GTA's Logic with the native SET_VEHICLE_SHOOT natives, it won't shoot till it gets within a certain distance of the target.
/// I marked p7 as pedAccuracy as it seems it's mostly 100 (Completely Accurate), 75, 90, etc. Although this could be the ammo count within the gun, but I highly doubt it. I will change this comment once I find out if it's ammo count or not.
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

/// speed 1.0 = walk, 2.0 = run
/// p5 1 = normal, 3 = teleport to vehicle, 8 = normal/carjack ped from seat, 16 = teleport directly into vehicle
/// p6 is always 0
///
/// # Parameters
///
/// - `seat_index`: See eSeatPosition declared in [`IS_VEHICLE_SEAT_FREE`](#\_0x22AC59A870E6A669).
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

/// TASK_EVERYONE_LEAVE_VEHICLE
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

/// TASK_GO_STRAIGHT_TO_COORD
///
/// # Parameters
///
/// - `ped`: The ped handle.
/// - `x`: The x coordinate.
/// - `y`: The y coordinate.
/// - `z`: The z coordinate.
/// - `speed`: The ped movement speed.
/// - `timeout`: \-1 , other values appear to break the ped movement.
/// - `target_heading`: The heading you want the ped to be on x,y,z coord.
/// - `distance_to_slide`: The distance from x,y,z where the ped will start sliding.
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

/// Tells a ped to go to a coord by any means.
///
/// ```text
/// enum eDrivingMode {
///   DF_StopForCars = 1,
///   DF_StopForPeds = 2,
///   DF_SwerveAroundAllCars = 4,
///   DF_SteerAroundStationaryCars = 8,
///   DF_SteerAroundPeds = 16,
///   DF_SteerAroundObjects = 32,
///   DF_DontSteerAroundPlayerPed = 64,
///   DF_StopAtLights = 128,
///   DF_GoOffRoadWhenAvoiding = 256,
///   DF_DriveIntoOncomingTraffic = 512,
///   DF_DriveInReverse = 1024,
///
///   // If pathfinding fails, cruise randomly instead of going on a straight line
///   DF_UseWanderFallbackInsteadOfStraightLine = 2048,
///
///   DF_AvoidRestrictedAreas = 4096,
///
///   // These only work on MISSION_CRUISE
///   DF_PreventBackgroundPathfinding = 8192,
///   DF_AdjustCruiseSpeedBasedOnRoadSpeed = 16384,
///
///   DF_UseShortCutLinks =  262144,
///   DF_ChangeLanesAroundObstructions = 524288,
///   // cruise tasks ignore this anyway--only used for goto's
///   DF_UseSwitchedOffNodes =  2097152,
///   // if you're going to be primarily driving off road
///   DF_PreferNavmeshRoute =  4194304,
///
///   // Only works for planes using MISSION_GOTO, will cause them to drive along the ground instead of fly
///   DF_PlaneTaxiMode =  8388608,
///
///   DF_ForceStraightLine = 16777216,
///   DF_UseStringPullingAtJunctions = 33554432,
///
///   DF_AvoidHighways = 536870912,
///   DF_ForceJoinInRoadDirection = 1073741824,
///
///   // Standard driving mode. stops for cars, peds, and lights, goes around stationary obstructions
///   DRIVINGMODE_STOPFORCARS = 786603, // DF_StopForCars|DF_StopForPeds|DF_SteerAroundObjects|DF_SteerAroundStationaryCars|DF_StopAtLights|DF_UseShortCutLinks|DF_ChangeLanesAroundObstructions,        // Obey lights too
///
///   // Like the above, but doesn't steer around anything in its way - will only wait instead.
///   DRIVINGMODE_STOPFORCARS_STRICT = 262275, // DF_StopForCars|DF_StopForPeds|DF_StopAtLights|DF_UseShortCutLinks, // Doesn't deviate an inch.
///
///   // Default "alerted" driving mode. drives around everything, doesn't obey lights
///   DRIVINGMODE_AVOIDCARS = 786469, // DF_SwerveAroundAllCars|DF_SteerAroundObjects|DF_UseShortCutLinks|DF_ChangeLanesAroundObstructions|DF_StopForCars,
///
///   // Very erratic driving. difference between this and AvoidCars is that it doesn't use the brakes at ALL to help with steering
///   DRIVINGMODE_AVOIDCARS_RECKLESS = 786468, // DF_SwerveAroundAllCars|DF_SteerAroundObjects|DF_UseShortCutLinks|DF_ChangeLanesAroundObstructions,
///
///   // Smashes through everything
///   DRIVINGMODE_PLOUGHTHROUGH = 262144, // DF_UseShortCutLinks
///
///   // Drives normally except for the fact that it ignores lights
///   DRIVINGMODE_STOPFORCARS_IGNORELIGHTS = 786475, // DF_StopForCars|DF_SteerAroundStationaryCars|DF_StopForPeds|DF_SteerAroundObjects|DF_UseShortCutLinks|DF_ChangeLanesAroundObstructions
///
///   // Try to swerve around everything, but stop for lights if necessary
///   DRIVINGMODE_AVOIDCARS_OBEYLIGHTS = 786597, // DF_SwerveAroundAllCars|DF_StopAtLights|DF_SteerAroundObjects|DF_UseShortCutLinks|DF_ChangeLanesAroundObstructions|DF_StopForCars
///
///   // Swerve around cars, be careful around peds, and stop for lights
///   DRIVINGMODE_AVOIDCARS_STOPFORPEDS_OBEYLIGHTS = 786599 // DF_SwerveAroundAllCars|DF_StopAtLights|DF_StopForPeds|DF_SteerAroundObjects|DF_UseShortCutLinks|DF_ChangeLanesAroundObstructions|DF_StopForCars
/// };
/// ```
///
/// # Parameters
///
/// - `ped`: The `Ped` Handle.
/// - `x`: The goto target coordinate.
/// - `y`: The goto target coordinate.
/// - `z`: The goto target coordinate.
/// - `f_move_blend_ratio`: 0.0 = still, 1.0 = walk, 2.0 = run, 3.0 = sprint.
/// - `vehicle`: If defined, the pedestrian will only move if said vehicle exists. If you don't want any sort of association, just set it to `0`.
/// - `b_use_long_range_vehicle_pathing`: Setting to `true` tells the vehicle to use longrange vehicle pathing.
/// - `driving_flags`: See `eDrivingMode` enum.
/// - `f_max_range_to_shoot_targets`: Determines the maximum distance at which the `Ped` will engage in combat with threatening targets.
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

/// The entity will move towards the target until time is over (duration) or get in target's range (distance). p5 and p6 are unknown, but you could leave p5 = 1073741824 or 100 or even 0 (didn't see any difference but on the decompiled scripts, they use 1073741824 mostly) and p6 = 0
/// Note: I've only tested it on entity -> ped and target -> vehicle. It could work differently on other entities, didn't try it yet.
/// Example: TASK::TASK_GO_TO_ENTITY(pedHandle, vehicleHandle, 5000, 4.0, 100, 1073741824, 0)
/// Ped will run towards the vehicle for 5 seconds and stop when time is over or when he gets 4 meters(?) around the vehicle (with duration = -1, the task duration will be ignored).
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

/// In the scripts, p3 was always -1.
/// p3 seems to be duration or timeout of turn animation.
/// Also facingPed can be 0 or -1 so ped will just raise hands up.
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

/// Flags are the same flags used in [`TASK_LEAVE_VEHICLE`](#\_0xD3DBCE61A490BE02)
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

/// Flags from decompiled scripts:
/// 0 = normal exit and closes door.
/// 1 = normal exit and closes door.
/// 16 = teleports outside, door kept closed.  (This flag does not seem to work for the front seats in buses, NPCs continue to exit normally)
/// 64 = normal exit and closes door, maybe a bit slower animation than 0.
/// 256 = normal exit but does not close the door.
/// 4160 = ped is throwing himself out, even when the vehicle is still.
/// 262144 = ped moves to passenger seat first, then exits normally
/// Others to be tried out: 320, 512, 131072.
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

/// [Animations list](https://alexguirre.github.io/animations-list/)
///
/// ```text
/// enum eScriptedAnimFlags
/// {
///     AF_LOOPING = 1,
///     AF_HOLD_LAST_FRAME = 2,
///     AF_REPOSITION_WHEN_FINISHED = 4,
///     AF_NOT_INTERRUPTABLE = 8,
///     AF_UPPERBODY = 16,
///     AF_SECONDARY = 32,
///     AF_REORIENT_WHEN_FINISHED = 64,
///     AF_ABORT_ON_PED_MOVEMENT = 128,
///     AF_ADDITIVE = 256,
///     AF_TURN_OFF_COLLISION = 512,
///     AF_OVERRIDE_PHYSICS = 1024,
///     AF_IGNORE_GRAVITY = 2048,
///     AF_EXTRACT_INITIAL_OFFSET = 4096,
///     AF_EXIT_AFTER_INTERRUPTED = 8192,
///     AF_TAG_SYNC_IN = 16384,
///     AF_TAG_SYNC_OUT = 32768,
///     AF_TAG_SYNC_CONTINUOUS = 65536,
///     AF_FORCE_START = 131072,
///     AF_USE_KINEMATIC_PHYSICS = 262144,
///     AF_USE_MOVER_EXTRACTION = 524288,
///     AF_HIDE_WEAPON = 1048576,
///     AF_ENDS_IN_DEAD_POSE = 2097152,
///     AF_ACTIVATE_RAGDOLL_ON_COLLISION = 4194304,
///     AF_DONT_EXIT_ON_DEATH = 8388608,
///     AF_ABORT_ON_WEAPON_DAMAGE = 16777216,
///     AF_DISABLE_FORCED_PHYSICS_UPDATE = 33554432,
///     AF_PROCESS_ATTACHMENTS_ON_START = 67108864,
///     AF_EXPAND_PED_CAPSULE_FROM_SKELETON = 134217728,
///     AF_USE_ALTERNATIVE_FP_ANIM = 268435456,
///     AF_BLENDOUT_WRT_LAST_FRAME = 536870912,
///     AF_USE_FULL_BLENDING = 1073741824
/// }
/// ```
///
/// # Parameters
///
/// - `ped`: The ped you want to play the animation
/// - `anim_dictionary`: The animation dictionary
/// - `animation_name`: The animation name
/// - `blend_in_speed`: The speed at which the animation blends in. Lower is slower and higher is faster, 1.0 is normal, 8.0 is basically instant
/// - `blend_out_speed`: The speed at which the animation blends out. Lower is slower and higher is faster, 1.0 is normal, 8.0 is basically instant
/// - `duration`: The duration of the animation in milliseconds. -1 will play the animation until canceled
/// - `flag`: The animation flags (see enum)
/// - `playback_rate`: The playback rate (between 0.0 and 1.0)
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

/// Similar in functionality to [`TASK_PLAY_ANIM`](#\_0xEA47FE3719165B94), except the position and rotation parameters let you specify the initial position and rotation of the task. The ped is teleported to the position specified.
///
/// [Animations list](https://alexguirre.github.io/animations-list/)
///
/// # Parameters
///
/// - `ped`: The ped you want to play the animation
/// - `anim_dictionary`: The animation dictionary
/// - `animation_name`: The animation name
/// - `pos_x`: Initial X position of the task
/// - `pos_y`: Initial Y position of the task
/// - `pos_z`: Initial Z position of the task
/// - `rot_x`: Initial X rotation of the task
/// - `rot_y`: Initial Y rotation of the task
/// - `rot_z`: Initial Z rotation of the task
/// - `blend_in_speed`: The speed at which the animation blends in. Lower is slower and higher is faster, 1.0 is normal, 8.0 is basically instant
/// - `blend_out_speed`: The speed at which the animation blends out. Lower is slower and higher is faster, 1.0 is normal, 8.0 is basically instant
/// - `duration`: The duration of the animation in milliseconds. -1 will play the animation until canceled
/// - `flag`: See [`TASK_PLAY_ANIM`](#\_0xEA47FE3719165B94)
/// - `anim_time`: Value between 0.0 and 1.0, lets you start an animation from the given point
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

/// TASK_REACT_AND_FLEE_PED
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

/// Firing Pattern Hash Information: https://pastebin.com/Px036isB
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

/// //this part of the code is to determine at which entity the player is aiming, for example if you want to create a mod where you give orders to peds
/// Entity aimedentity;
/// Player player = PLAYER::PLAYER_ID();
/// PLAYER::_GET_AIMED_ENTITY(player, &aimedentity);
/// //bg is an array of peds
/// TASK::TASK_SHOOT_AT_ENTITY(bg[i], aimedentity, 5000, MISC::GET_HASH_KEY("FIRING_PATTERN_FULL_AUTO"));
/// in practical usage, getting the entity the player is aiming at and then task the peds to shoot at the entity, at a button press event would be better.
/// Firing Pattern Hash Information: https://pastebin.com/Px036isB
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

/// ```text
/// NativeDB Introduced: v323
/// ```
///
/// Warp a ped into a vehicle.
///
/// **Note**: It's better to use [`TASK_ENTER_VEHICLE`](#\_0xC20E50AA46D09CA8) with the flag "warp" flag instead of this native.
///
/// # Parameters
///
/// - `ped`: The Ped to be warped into the vehicle.
/// - `vehicle`: The target vehicle into which the ped will be warped.
/// - `seat_index`: See eSeatPosition declared in [`IS_VEHICLE_SEAT_FREE`](#\_0x22AC59A870E6A669).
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

/// TEMP_BAN_PLAYER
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

/// The backing function for TriggerClientEvent.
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

/// The backing function for TriggerEvent.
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

/// The backing function for TriggerLatentClientEvent.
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

/// VERIFY_PASSWORD_HASH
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

/// Returns whether or not the currently executing event was canceled.
///
/// # Returns
///
/// A boolean.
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
