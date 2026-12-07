//! Natives of the `client` API set under their Lua names.
//!
//! Written by `native-gen` (tools/native-gen) from the Cfx.re native
//! declarations. Do not edit: run the generator again.

#![allow(non_snake_case)]

#[doc(hidden)]
pub use crate::natives::client::close_multiplayer_chat as AbortTextChat;
pub use crate::natives::client::absf as Absf;
pub use crate::natives::client::absi as Absi;
pub use crate::natives::client::acos as Acos;
pub use crate::natives::client::activate_audio_slowmo_mode as ActivateAudioSlowmoMode;
pub use crate::natives::client::activate_cam_with_interp_and_fov_curve as ActivateCamWithInterpAndFovCurve;
pub use crate::natives::client::activate_damage_tracker_on_network_id as ActivateDamageTrackerOnNetworkId;
pub use crate::natives::client::activate_damage_tracker_on_player as ActivateDamageTrackerOnPlayer;
pub use crate::natives::client::activate_frontend_menu as ActivateFrontendMenu;
pub use crate::natives::client::activate_interior_entity_set as ActivateInteriorEntitySet;
pub use crate::natives::client::activate_physics as ActivatePhysics;
pub use crate::natives::client::activate_rockstar_editor as ActivateRockstarEditor;
pub use crate::natives::client::activate_timecycle_editor as ActivateTimecycleEditor;
pub use crate::natives::client::activity_feed_create as ActivityFeedCreate;
#[doc(hidden)]
pub use crate::natives::client::are_plane_wings_intact as AddAMarkerOverVehicle;
pub use crate::natives::client::add_ammo_to_ped as AddAmmoToPed;
pub use crate::natives::client::add_ammo_to_ped_by_type as AddAmmoToPedByType;
pub use crate::natives::client::add_armour_to_ped as AddArmourToPed;
pub use crate::natives::client::add_audio_submix_output as AddAudioSubmixOutput;
pub use crate::natives::client::add_authorized_parachute_model as AddAuthorizedParachuteModel;
pub use crate::natives::client::add_authorized_parachute_pack_model as AddAuthorizedParachutePackModel;
pub use crate::natives::client::add_blip_for_area as AddBlipForArea;
pub use crate::natives::client::add_blip_for_coord as AddBlipForCoord;
pub use crate::natives::client::add_blip_for_entity as AddBlipForEntity;
pub use crate::natives::client::add_blip_for_pickup as AddBlipForPickup;
pub use crate::natives::client::add_blip_for_radius as AddBlipForRadius;
pub use crate::natives::client::add_cam_spline_node as AddCamSplineNode;
pub use crate::natives::client::add_cam_spline_node_using_camera as AddCamSplineNodeUsingCamera;
pub use crate::natives::client::add_cam_spline_node_using_camera_frame as AddCamSplineNodeUsingCameraFrame;
pub use crate::natives::client::add_cam_spline_node_using_gameplay_frame as AddCamSplineNodeUsingGameplayFrame;
#[doc(hidden)]
pub use crate::natives::client::add_vehicle_crew_emblem as AddClanDecalToVehicle;
pub use crate::natives::client::add_convar_change_listener as AddConvarChangeListener;
pub use crate::natives::client::add_cover_blocking_area as AddCoverBlockingArea;
pub use crate::natives::client::add_cover_point as AddCoverPoint;
#[doc(hidden)]
pub use crate::natives::client::add_extra_calming_quad as AddCurrentRise;
pub use crate::natives::client::add_decal as AddDecal;
#[doc(hidden)]
pub use crate::natives::client::patch_decal_diffuse_map as AddDecalToMarker;
pub use crate::natives::client::add_dispatch_spawn_blocking_angled_area as AddDispatchSpawnBlockingAngledArea;
pub use crate::natives::client::add_dispatch_spawn_blocking_area as AddDispatchSpawnBlockingArea;
pub use crate::natives::client::add_door_to_system as AddDoorToSystem;
pub use crate::natives::client::add_entity_icon as AddEntityIcon;
pub use crate::natives::client::add_entity_to_audio_mix_group as AddEntityToAudioMixGroup;
pub use crate::natives::client::add_explosion as AddExplosion;
pub use crate::natives::client::add_explosion_with_user_vfx as AddExplosionWithUserVfx;
pub use crate::natives::client::add_extra_calming_quad as AddExtraCalmingQuad;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_activate_context as AddFrontendMenuContext;
pub use crate::natives::client::add_health_config as AddHealthConfig;
pub use crate::natives::client::add_hospital_restart as AddHospitalRestart;
pub use crate::natives::client::add_line_to_conversation as AddLineToConversation;
pub use crate::natives::client::add_minimap_overlay as AddMinimapOverlay;
pub use crate::natives::client::add_minimap_overlay_with_depth as AddMinimapOverlayWithDepth;
pub use crate::natives::client::add_model_to_creator_budget as AddModelToCreatorBudget;
pub use crate::natives::client::add_navmesh_blocking_object as AddNavmeshBlockingObject;
pub use crate::natives::client::add_navmesh_required_region as AddNavmeshRequiredRegion;
pub use crate::natives::client::add_next_message_to_previous_briefs as AddNextMessageToPreviousBriefs;
pub use crate::natives::client::add_oil_decal as AddOilDecal;
pub use crate::natives::client::add_owned_explosion as AddOwnedExplosion;
pub use crate::natives::client::add_patrol_route_link as AddPatrolRouteLink;
pub use crate::natives::client::add_patrol_route_node as AddPatrolRouteNode;
#[doc(hidden)]
pub use crate::natives::client::add_ammo_to_ped_by_type as AddPedAmmo;
pub use crate::natives::client::add_ped_decoration_from_hashes as AddPedDecorationFromHashes;
pub use crate::natives::client::add_ped_decoration_from_hashes_in_corona as AddPedDecorationFromHashesInCorona;
pub use crate::natives::client::add_ped_to_conversation as AddPedToConversation;
pub use crate::natives::client::add_petrol_decal as AddPetrolDecal;
pub use crate::natives::client::add_petrol_trail_decal_info as AddPetrolTrailDecalInfo;
pub use crate::natives::client::add_pickup_to_interior_room_by_name as AddPickupToInteriorRoomByName;
pub use crate::natives::client::add_point_to_gps_custom_route as AddPointToGpsCustomRoute;
pub use crate::natives::client::add_point_to_gps_multi_route as AddPointToGpsMultiRoute;
pub use crate::natives::client::add_police_restart as AddPoliceRestart;
pub use crate::natives::client::add_pop_multiplier_area as AddPopMultiplierArea;
pub use crate::natives::client::add_pop_multiplier_sphere as AddPopMultiplierSphere;
pub use crate::natives::client::add_relationship_group as AddRelationshipGroup;
pub use crate::natives::client::add_replace_texture as AddReplaceTexture;
pub use crate::natives::client::add_replay_stat_value as AddReplayStatValue;
pub use crate::natives::client::add_road_node_speed_zone as AddRoadNodeSpeedZone;
pub use crate::natives::client::add_rope as AddRope;
pub use crate::natives::client::add_scenario_blocking_area as AddScenarioBlockingArea;
pub use crate::natives::client::add_script_to_random_ped as AddScriptToRandomPed;
pub use crate::natives::client::add_shocking_event_at_position as AddShockingEventAtPosition;
pub use crate::natives::client::add_shocking_event_for_entity as AddShockingEventForEntity;
#[doc(hidden)]
pub use crate::natives::client::add_explosion_with_user_vfx as AddSpecfxExplosion;
#[doc(hidden)]
pub use crate::natives::client::add_road_node_speed_zone as AddSpeedZoneForCoord;
pub use crate::natives::client::add_state_bag_change_handler as AddStateBagChangeHandler;
pub use crate::natives::client::add_stunt_jump as AddStuntJump;
pub use crate::natives::client::add_stunt_jump_angled as AddStuntJumpAngled;
pub use crate::natives::client::add_tactical_analysis_point as AddTacticalAnalysisPoint;
pub use crate::natives::client::add_tcmodifier_override as AddTcmodifierOverride;
#[doc(hidden)]
pub use crate::natives::client::add_text_component_substring_phone_number as AddTextComponentAppTitle;
pub use crate::natives::client::add_text_component_float as AddTextComponentFloat;
pub use crate::natives::client::add_text_component_formatted_integer as AddTextComponentFormattedInteger;
pub use crate::natives::client::add_text_component_integer as AddTextComponentInteger;
#[doc(hidden)]
pub use crate::natives::client::add_text_component_substring_text_label as AddTextComponentItemString;
#[doc(hidden)]
pub use crate::natives::client::add_text_component_substring_keyboard_display as AddTextComponentScaleform;
#[doc(hidden)]
pub use crate::natives::client::add_text_component_substring_player_name as AddTextComponentString;
#[doc(hidden)]
pub use crate::natives::client::add_text_component_substring_website as AddTextComponentString2;
#[doc(hidden)]
pub use crate::natives::client::add_text_component_substring_keyboard_display as AddTextComponentString3;
pub use crate::natives::client::add_text_component_substring_blip_name as AddTextComponentSubstringBlipName;
pub use crate::natives::client::add_text_component_substring_keyboard_display as AddTextComponentSubstringKeyboardDisplay;
pub use crate::natives::client::add_text_component_substring_phone_number as AddTextComponentSubstringPhoneNumber;
pub use crate::natives::client::add_text_component_substring_player_name as AddTextComponentSubstringPlayerName;
pub use crate::natives::client::add_text_component_substring_text_label as AddTextComponentSubstringTextLabel;
pub use crate::natives::client::add_text_component_substring_text_label_hash_key as AddTextComponentSubstringTextLabelHashKey;
pub use crate::natives::client::add_text_component_substring_time as AddTextComponentSubstringTime;
pub use crate::natives::client::add_text_component_substring_website as AddTextComponentSubstringWebsite;
pub use crate::natives::client::add_text_entry as AddTextEntry;
pub use crate::natives::client::add_text_entry_by_hash as AddTextEntryByHash;
pub use crate::natives::client::add_to_clock_time as AddToClockTime;
pub use crate::natives::client::add_to_itemset as AddToItemset;
#[doc(hidden)]
pub use crate::natives::client::is_mp_gamer_tag_free as AddTrevorRandomModifier;
pub use crate::natives::client::add_vehicle_combat_angled_avoidance_area as AddVehicleCombatAngledAvoidanceArea;
#[doc(hidden)]
pub use crate::natives::client::add_vehicle_combat_angled_avoidance_area as AddVehicleCombatAvoidanceArea;
pub use crate::natives::client::add_vehicle_crew_emblem as AddVehicleCrewEmblem;
pub use crate::natives::client::add_vehicle_phone_explosive_device as AddVehiclePhoneExplosiveDevice;
pub use crate::natives::client::add_vehicle_stuck_check_with_warp as AddVehicleStuckCheckWithWarp;
pub use crate::natives::client::add_vehicle_subtask_attack_coord as AddVehicleSubtaskAttackCoord;
pub use crate::natives::client::add_vehicle_subtask_attack_ped as AddVehicleSubtaskAttackPed;
pub use crate::natives::client::add_vehicle_upsidedown_check as AddVehicleUpsidedownCheck;
pub use crate::natives::client::adjust_next_pos_size_as_normalized_16_9 as AdjustNextPosSizeAsNormalized_16_9;
pub use crate::natives::client::advance_clock_time_to as AdvanceClockTimeTo;
pub use crate::natives::client::allow_ambient_vehicles_to_avoid_adverse_conditions as AllowAmbientVehiclesToAvoidAdverseConditions;
pub use crate::natives::client::allow_display_of_multiplayer_cash_text as AllowDisplayOfMultiplayerCashText;
pub use crate::natives::client::allow_mission_creator_warp as AllowMissionCreatorWarp;
pub use crate::natives::client::allow_pause_menu_when_dead_this_frame as AllowPauseMenuWhenDeadThisFrame;
pub use crate::natives::client::allow_player_switch_ascent as AllowPlayerSwitchAscent;
pub use crate::natives::client::allow_player_switch_descent as AllowPlayerSwitchDescent;
pub use crate::natives::client::allow_player_switch_outro as AllowPlayerSwitchOutro;
pub use crate::natives::client::allow_player_switch_pan as AllowPlayerSwitchPan;
pub use crate::natives::client::allow_sonar_blips as AllowSonarBlips;
pub use crate::natives::client::animate_gameplay_cam_zoom as AnimateGameplayCamZoom;
pub use crate::natives::client::animated_shake_cam as AnimatedShakeCam;
pub use crate::natives::client::animated_shake_script_global as AnimatedShakeScriptGlobal;
pub use crate::natives::client::animpostfx_get_unk as AnimpostfxGetUnk;
pub use crate::natives::client::animpostfx_is_running as AnimpostfxIsRunning;
pub use crate::natives::client::animpostfx_play as AnimpostfxPlay;
pub use crate::natives::client::animpostfx_stop as AnimpostfxStop;
pub use crate::natives::client::animpostfx_stop_all as AnimpostfxStopAll;
pub use crate::natives::client::animpostfx_stop_and_do_unk as AnimpostfxStopAndDoUnk;
#[doc(hidden)]
pub use crate::natives::client::is_any_ped_rappelling_from_heli as AnyPassengersRappeling;
pub use crate::natives::client::app_clear_block as AppClearBlock;
pub use crate::natives::client::app_close_app as AppCloseApp;
pub use crate::natives::client::app_close_block as AppCloseBlock;
pub use crate::natives::client::app_data_valid as AppDataValid;
pub use crate::natives::client::app_delete_app_data as AppDeleteAppData;
pub use crate::natives::client::app_get_deleted_file_status as AppGetDeletedFileStatus;
pub use crate::natives::client::app_get_float as AppGetFloat;
pub use crate::natives::client::app_get_int as AppGetInt;
pub use crate::natives::client::app_get_string as AppGetString;
pub use crate::natives::client::app_has_linked_social_club_account as AppHasLinkedSocialClubAccount;
pub use crate::natives::client::app_has_synced_data as AppHasSyncedData;
pub use crate::natives::client::app_save_data as AppSaveData;
pub use crate::natives::client::app_set_app as AppSetApp;
pub use crate::natives::client::app_set_block as AppSetBlock;
pub use crate::natives::client::app_set_float as AppSetFloat;
pub use crate::natives::client::app_set_int as AppSetInt;
pub use crate::natives::client::app_set_string as AppSetString;
pub use crate::natives::client::apply_damage_to_ped as ApplyDamageToPed;
pub use crate::natives::client::apply_force_to_entity as ApplyForceToEntity;
pub use crate::natives::client::apply_force_to_entity_center_of_mass as ApplyForceToEntityCenterOfMass;
pub use crate::natives::client::apply_impulse_to_cloth as ApplyImpulseToCloth;
pub use crate::natives::client::apply_ped_blood as ApplyPedBlood;
pub use crate::natives::client::apply_ped_blood_by_zone as ApplyPedBloodByZone;
pub use crate::natives::client::apply_ped_blood_damage_by_zone as ApplyPedBloodDamageByZone;
pub use crate::natives::client::apply_ped_blood_specific as ApplyPedBloodSpecific;
pub use crate::natives::client::apply_ped_damage_decal as ApplyPedDamageDecal;
pub use crate::natives::client::apply_ped_damage_pack as ApplyPedDamagePack;
#[doc(hidden)]
pub use crate::natives::client::add_ped_decoration_from_hashes as ApplyPedOverlay;
pub use crate::natives::client::apply_weather_cycles as ApplyWeatherCycles;
pub use crate::natives::client::are_all_navmesh_regions_loaded as AreAllNavmeshRegionsLoaded;
pub use crate::natives::client::are_all_vehicle_windows_intact as AreAllVehicleWindowsIntact;
pub use crate::natives::client::are_any_vehicle_seats_free as AreAnyVehicleSeatsFree;
pub use crate::natives::client::are_bomb_bay_doors_open as AreBombBayDoorsOpen;
#[doc(hidden)]
pub use crate::natives::client::is_collision_marked_outside as AreCoordsCollidingWithExterior;
pub use crate::natives::client::are_entities_entirely_inside_garage as AreEntitiesEntirelyInsideGarage;
pub use crate::natives::client::are_heli_stub_wings_deployed as AreHeliStubWingsDeployed;
#[doc(hidden)]
pub use crate::natives::client::is_time_equal_to as AreIntegersEqual;
pub use crate::natives::client::are_nodes_loaded_for_area as AreNodesLoadedForArea;
pub use crate::natives::client::are_outrigger_legs_deployed as AreOutriggerLegsDeployed;
#[doc(hidden)]
pub use crate::natives::client::are_nodes_loaded_for_area as ArePathNodesLoadedInArea;
pub use crate::natives::client::are_plane_control_panels_intact as ArePlaneControlPanelsIntact;
pub use crate::natives::client::are_plane_propellers_intact as ArePlanePropellersIntact;
pub use crate::natives::client::are_plane_wings_intact as ArePlaneWingsIntact;
pub use crate::natives::client::are_player_flashing_stars_about_to_drop as ArePlayerFlashingStarsAboutToDrop;
pub use crate::natives::client::are_player_stars_greyed_out as ArePlayerStarsGreyedOut;
pub use crate::natives::client::are_profile_settings_valid as AreProfileSettingsValid;
#[doc(hidden)]
pub use crate::natives::client::are_plane_propellers_intact as ArePropellersUndamaged;
pub use crate::natives::client::are_strings_equal as AreStringsEqual;
#[doc(hidden)]
pub use crate::natives::client::are_plane_wings_intact as AreVehicleWingsIntact;
#[doc(hidden)]
pub use crate::natives::client::dataarray_add_bool as ArrayValueAddBoolean;
#[doc(hidden)]
pub use crate::natives::client::dataarray_add_float as ArrayValueAddFloat;
#[doc(hidden)]
pub use crate::natives::client::dataarray_add_int as ArrayValueAddInteger;
#[doc(hidden)]
pub use crate::natives::client::dataarray_add_dict as ArrayValueAddObject;
#[doc(hidden)]
pub use crate::natives::client::dataarray_add_string as ArrayValueAddString;
#[doc(hidden)]
pub use crate::natives::client::dataarray_add_vector as ArrayValueAddVector3;
#[doc(hidden)]
pub use crate::natives::client::dataarray_get_bool as ArrayValueGetBoolean;
#[doc(hidden)]
pub use crate::natives::client::dataarray_get_float as ArrayValueGetFloat;
#[doc(hidden)]
pub use crate::natives::client::dataarray_get_int as ArrayValueGetInteger;
#[doc(hidden)]
pub use crate::natives::client::dataarray_get_dict as ArrayValueGetObject;
#[doc(hidden)]
pub use crate::natives::client::dataarray_get_count as ArrayValueGetSize;
#[doc(hidden)]
pub use crate::natives::client::dataarray_get_string as ArrayValueGetString;
#[doc(hidden)]
pub use crate::natives::client::dataarray_get_type as ArrayValueGetType;
#[doc(hidden)]
pub use crate::natives::client::dataarray_get_vector as ArrayValueGetVector3;
pub use crate::natives::client::asin as Asin;
#[doc(hidden)]
pub use crate::natives::client::clone_ped_to_target as AssignPlayerToPed;
pub use crate::natives::client::assisted_movement_close_route as AssistedMovementCloseRoute;
pub use crate::natives::client::assisted_movement_flush_route as AssistedMovementFlushRoute;
pub use crate::natives::client::assisted_movement_is_route_loaded as AssistedMovementIsRouteLoaded;
pub use crate::natives::client::assisted_movement_override_load_distance_this_frame as AssistedMovementOverrideLoadDistanceThisFrame;
pub use crate::natives::client::assisted_movement_remove_route as AssistedMovementRemoveRoute;
pub use crate::natives::client::assisted_movement_request_route as AssistedMovementRequestRoute;
pub use crate::natives::client::assisted_movement_set_route_properties as AssistedMovementSetRouteProperties;
pub use crate::natives::client::atan as Atan;
pub use crate::natives::client::atan2 as Atan2;
pub use crate::natives::client::attach_cam_to_entity as AttachCamToEntity;
pub use crate::natives::client::attach_cam_to_ped_bone as AttachCamToPedBone;
#[doc(hidden)]
pub use crate::natives::client::hard_attach_cam_to_ped_bone as AttachCamToPedBone_2;
pub use crate::natives::client::attach_cam_to_vehicle_bone as AttachCamToVehicleBone;
pub use crate::natives::client::attach_container_to_handler_frame as AttachContainerToHandlerFrame;
pub use crate::natives::client::attach_entities_to_rope as AttachEntitiesToRope;
pub use crate::natives::client::attach_entity_bone_to_entity_bone as AttachEntityBoneToEntityBone;
pub use crate::natives::client::attach_entity_bone_to_entity_bone_physically as AttachEntityBoneToEntityBonePhysically;
pub use crate::natives::client::attach_entity_to_cargobob as AttachEntityToCargobob;
pub use crate::natives::client::attach_entity_to_entity as AttachEntityToEntity;
pub use crate::natives::client::attach_entity_to_entity_physically as AttachEntityToEntityPhysically;
pub use crate::natives::client::attach_portable_pickup_to_ped as AttachPortablePickupToPed;
pub use crate::natives::client::attach_rope_to_entity as AttachRopeToEntity;
pub use crate::natives::client::attach_synchronized_scene_to_entity as AttachSynchronizedSceneToEntity;
pub use crate::natives::client::attach_tv_audio_to_entity as AttachTvAudioToEntity;
pub use crate::natives::client::attach_vehicle_on_to_trailer as AttachVehicleOnToTrailer;
pub use crate::natives::client::attach_vehicle_to_cargobob as AttachVehicleToCargobob;
pub use crate::natives::client::attach_vehicle_to_tow_truck as AttachVehicleToTowTruck;
pub use crate::natives::client::attach_vehicle_to_trailer as AttachVehicleToTrailer;
pub use crate::natives::client::audio_is_scripted_music_playing as AudioIsScriptedMusicPlaying;
pub use crate::natives::client::bad_sport_player_left_detected as BadSportPlayerLeftDetected;
#[doc(hidden)]
pub use crate::natives::client::script_thread_iterator_reset as BeginEnumeratingThreads;
pub use crate::natives::client::begin_replay_stats as BeginReplayStats;
pub use crate::natives::client::begin_scaleform_movie_method as BeginScaleformMovieMethod;
#[doc(hidden)]
pub use crate::natives::client::begin_scaleform_script_hud_movie_method as BeginScaleformMovieMethodHudComponent;
#[doc(hidden)]
pub use crate::natives::client::begin_scaleform_movie_method_on_frontend as BeginScaleformMovieMethodN;
pub use crate::natives::client::begin_scaleform_movie_method_on_frontend as BeginScaleformMovieMethodOnFrontend;
pub use crate::natives::client::begin_scaleform_movie_method_on_frontend_header as BeginScaleformMovieMethodOnFrontendHeader;
#[doc(hidden)]
pub use crate::natives::client::begin_scaleform_movie_method_on_frontend_header as BeginScaleformMovieMethodV;
pub use crate::natives::client::begin_scaleform_script_hud_movie_method as BeginScaleformScriptHudMovieMethod;
pub use crate::natives::client::begin_srl as BeginSrl;
pub use crate::natives::client::begin_take_high_quality_photo as BeginTakeHighQualityPhoto;
pub use crate::natives::client::begin_take_mission_creator_photo as BeginTakeMissionCreatorPhoto;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_busyspinner_on as BeginTextCommandBusyString;
pub use crate::natives::client::begin_text_command_busyspinner_on as BeginTextCommandBusyspinnerOn;
pub use crate::natives::client::begin_text_command_clear_print as BeginTextCommandClearPrint;
pub use crate::natives::client::begin_text_command_display_help as BeginTextCommandDisplayHelp;
pub use crate::natives::client::begin_text_command_display_text as BeginTextCommandDisplayText;
pub use crate::natives::client::begin_text_command_get_width as BeginTextCommandGetWidth;
pub use crate::natives::client::begin_text_command_is_message_displayed as BeginTextCommandIsMessageDisplayed;
pub use crate::natives::client::begin_text_command_is_this_help_message_being_displayed as BeginTextCommandIsThisHelpMessageBeingDisplayed;
pub use crate::natives::client::begin_text_command_line_count as BeginTextCommandLineCount;
pub use crate::natives::client::begin_text_command_objective as BeginTextCommandObjective;
pub use crate::natives::client::begin_text_command_override_button_text as BeginTextCommandOverrideButtonText;
pub use crate::natives::client::begin_text_command_print as BeginTextCommandPrint;
pub use crate::natives::client::begin_text_command_scaleform_string as BeginTextCommandScaleformString;
pub use crate::natives::client::begin_text_command_set_blip_name as BeginTextCommandSetBlipName;
pub use crate::natives::client::begin_text_command_thefeed_post as BeginTextCommandThefeedPost;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_override_button_text as BeginTextCommandTimer;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_get_width as BeginTextCommandWidth;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_scaleform_string as BeginTextComponent;
pub use crate::natives::client::bg_end_context as BgEndContext;
pub use crate::natives::client::bg_end_context_hash as BgEndContextHash;
pub use crate::natives::client::bg_start_context as BgStartContext;
pub use crate::natives::client::bg_start_context_hash as BgStartContextHash;
pub use crate::natives::client::blip_siren as BlipSiren;
pub use crate::natives::client::block_all_speech_from_ped as BlockAllSpeechFromPed;
pub use crate::natives::client::block_death_jingle as BlockDeathJingle;
pub use crate::natives::client::block_decision_maker_event as BlockDecisionMakerEvent;
pub use crate::natives::client::block_dispatch_service_resource_creation as BlockDispatchServiceResourceCreation;
pub use crate::natives::client::block_ped_dead_body_shocking_events as BlockPedDeadBodyShockingEvents;
pub use crate::natives::client::block_speech_context_group as BlockSpeechContextGroup;
#[doc(hidden)]
pub use crate::natives::client::hud_weapon_wheel_ignore_selection as BlockWeaponWheelThisFrame;
pub use crate::natives::client::break_entity_glass as BreakEntityGlass;
pub use crate::natives::client::break_object_fragment_child as BreakObjectFragmentChild;
pub use crate::natives::client::break_off_vehicle_wheel as BreakOffVehicleWheel;
pub use crate::natives::client::bring_vehicle_to_halt as BringVehicleToHalt;
pub use crate::natives::client::busyspinner_is_displaying as BusyspinnerIsDisplaying;
pub use crate::natives::client::busyspinner_is_on as BusyspinnerIsOn;
pub use crate::natives::client::busyspinner_off as BusyspinnerOff;
pub use crate::natives::client::calculate_travel_distance_between_points as CalculateTravelDistanceBetweenPoints;
pub use crate::natives::client::call_minimap_scaleform_function as CallMinimapScaleformFunction;
#[doc(hidden)]
pub use crate::natives::client::call_scaleform_movie_method_with_number as CallScaleformMovieFunctionFloatParams;
#[doc(hidden)]
pub use crate::natives::client::call_scaleform_movie_method_with_number_and_string as CallScaleformMovieFunctionMixedParams;
#[doc(hidden)]
pub use crate::natives::client::call_scaleform_movie_method_with_string as CallScaleformMovieFunctionStringParams;
#[doc(hidden)]
pub use crate::natives::client::call_scaleform_movie_method as CallScaleformMovieFunctionVoid;
pub use crate::natives::client::call_scaleform_movie_method as CallScaleformMovieMethod;
pub use crate::natives::client::call_scaleform_movie_method_with_number as CallScaleformMovieMethodWithNumber;
pub use crate::natives::client::call_scaleform_movie_method_with_number_and_string as CallScaleformMovieMethodWithNumberAndString;
pub use crate::natives::client::call_scaleform_movie_method_with_string as CallScaleformMovieMethodWithString;
pub use crate::natives::client::can_anchor_boat_here as CanAnchorBoatHere;
pub use crate::natives::client::can_anchor_boat_here_ignore_players as CanAnchorBoatHereIgnorePlayers;
#[doc(hidden)]
pub use crate::natives::client::can_anchor_boat_here_ignore_players as CanAnchorBoatHere_2;
#[doc(hidden)]
pub use crate::natives::client::can_anchor_boat_here as CanBoatBeAnchored;
#[doc(hidden)]
pub use crate::natives::client::can_anchor_boat_here_ignore_players as CanBoatBeAnchored_2;
pub use crate::natives::client::can_cargobob_pick_up_entity as CanCargobobPickUpEntity;
pub use crate::natives::client::can_create_random_bike_rider as CanCreateRandomBikeRider;
pub use crate::natives::client::can_create_random_cops as CanCreateRandomCops;
pub use crate::natives::client::can_create_random_driver as CanCreateRandomDriver;
pub use crate::natives::client::can_create_random_ped as CanCreateRandomPed;
pub use crate::natives::client::can_knock_ped_off_vehicle as CanKnockPedOffVehicle;
pub use crate::natives::client::can_pay_goon as CanPayGoon;
pub use crate::natives::client::can_ped_hear_player as CanPedHearPlayer;
pub use crate::natives::client::can_ped_in_combat_see_target as CanPedInCombatSeeTarget;
pub use crate::natives::client::can_ped_ragdoll as CanPedRagdoll;
pub use crate::natives::client::can_ped_see_hated_ped as CanPedSeeHatedPed;
#[doc(hidden)]
pub use crate::natives::client::can_ped_see_hated_ped as CanPedSeePed;
#[doc(hidden)]
pub use crate::natives::client::does_context_exist_for_this_ped as CanPedSpeak;
pub use crate::natives::client::can_phone_be_seen_on_screen as CanPhoneBeSeenOnScreen;
#[doc(hidden)]
pub use crate::natives::client::network_have_ros_multiplayer_priv as CanPlayOnline;
pub use crate::natives::client::can_player_start_mission as CanPlayerStartMission;
pub use crate::natives::client::can_register_mission_entities as CanRegisterMissionEntities;
pub use crate::natives::client::can_register_mission_objects as CanRegisterMissionObjects;
pub use crate::natives::client::can_register_mission_peds as CanRegisterMissionPeds;
pub use crate::natives::client::can_register_mission_pickups as CanRegisterMissionPickups;
pub use crate::natives::client::can_register_mission_vehicles as CanRegisterMissionVehicles;
pub use crate::natives::client::can_request_assets_for_cutscene_entity as CanRequestAssetsForCutsceneEntity;
pub use crate::natives::client::can_set_enter_state_for_registered_entity as CanSetEnterStateForRegisteredEntity;
pub use crate::natives::client::can_set_exit_state_for_camera as CanSetExitStateForCamera;
pub use crate::natives::client::can_set_exit_state_for_registered_entity as CanSetExitStateForRegisteredEntity;
pub use crate::natives::client::can_shuffle_seat as CanShuffleSeat;
pub use crate::natives::client::can_use_weapon_on_parachute as CanUseWeaponOnParachute;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_can_activate_parachute as CanVehicleParachuteBeActivated;
pub use crate::natives::client::can_vehicle_receive_cb_radio as CanVehicleReceiveCbRadio;
pub use crate::natives::client::cancel_all_police_reports as CancelAllPoliceReports;
#[doc(hidden)]
pub use crate::natives::client::cancel_all_police_reports as CancelCurrentPoliceReport;
pub use crate::natives::client::cancel_event as CancelEvent;
pub use crate::natives::client::cancel_music_event as CancelMusicEvent;
pub use crate::natives::client::cancel_onscreen_keyboard as CancelOnscreenKeyboard;
pub use crate::natives::client::cancel_stunt_jump as CancelStuntJump;
pub use crate::natives::client::cap_interior as CapInterior;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_pickup_magnet_active as CargobobMagnetGrabVehicle;
pub use crate::natives::client::cascade_shadows_clear_shadow_sample_type as CascadeShadowsClearShadowSampleType;
pub use crate::natives::client::cascade_shadows_enable_entity_tracker as CascadeShadowsEnableEntityTracker;
pub use crate::natives::client::cascade_shadows_init_session as CascadeShadowsInitSession;
pub use crate::natives::client::cascade_shadows_set_aircraft_mode as CascadeShadowsSetAircraftMode;
pub use crate::natives::client::cascade_shadows_set_cascade_bounds as CascadeShadowsSetCascadeBounds;
pub use crate::natives::client::cascade_shadows_set_cascade_bounds_scale as CascadeShadowsSetCascadeBoundsScale;
pub use crate::natives::client::cascade_shadows_set_dynamic_depth_mode as CascadeShadowsSetDynamicDepthMode;
pub use crate::natives::client::cascade_shadows_set_dynamic_depth_value as CascadeShadowsSetDynamicDepthValue;
pub use crate::natives::client::cascade_shadows_set_entity_tracker_scale as CascadeShadowsSetEntityTrackerScale;
pub use crate::natives::client::cascade_shadows_set_shadow_sample_type as CascadeShadowsSetShadowSampleType;
#[doc(hidden)]
pub use crate::natives::client::cascade_shadows_clear_shadow_sample_type as CascadeshadowsResetType;
#[doc(hidden)]
pub use crate::natives::client::cascade_shadows_set_shadow_sample_type as CascadeshadowsSetType;
#[doc(hidden)]
pub use crate::natives::client::start_expensive_synchronous_shape_test_los_probe as CastRayPointToPoint;
#[doc(hidden)]
pub use crate::natives::client::start_shape_test_capsule as Cast_3dRayPointToPoint;
pub use crate::natives::client::ceil as Ceil;
pub use crate::natives::client::cell_cam_activate as CellCamActivate;
pub use crate::natives::client::cell_cam_activate_selfie_mode as CellCamActivateSelfieMode;
#[doc(hidden)]
pub use crate::natives::client::cell_cam_activate_selfie_mode as CellCamDisableThisFrame;
pub use crate::natives::client::cell_cam_is_char_visible_no_face_check as CellCamIsCharVisibleNoFaceCheck;
pub use crate::natives::client::cell_cam_move_finger as CellCamMoveFinger;
pub use crate::natives::client::cell_cam_set_distance as CellCamSetDistance;
pub use crate::natives::client::cell_cam_set_head_height as CellCamSetHeadHeight;
pub use crate::natives::client::cell_cam_set_head_pitch as CellCamSetHeadPitch;
pub use crate::natives::client::cell_cam_set_head_roll as CellCamSetHeadRoll;
pub use crate::natives::client::cell_cam_set_horizontal_offset as CellCamSetHorizontalOffset;
pub use crate::natives::client::cell_cam_set_lean as CellCamSetLean;
pub use crate::natives::client::cell_cam_set_roll as CellCamSetRoll;
pub use crate::natives::client::cell_cam_set_vertical_offset as CellCamSetVerticalOffset;
#[doc(hidden)]
pub use crate::natives::client::dont_tilt_minimap_this_frame as CenterPlayerOnRadarThisFrame;
pub use crate::natives::client::change_fake_mp_cash as ChangeFakeMpCash;
pub use crate::natives::client::change_player_ped as ChangePlayerPed;
pub use crate::natives::client::clamp_gameplay_cam_pitch as ClampGameplayCamPitch;
pub use crate::natives::client::clamp_gameplay_cam_yaw as ClampGameplayCamYaw;
pub use crate::natives::client::clean_itemset as CleanItemset;
pub use crate::natives::client::cleanup_async_install as CleanupAsyncInstall;
pub use crate::natives::client::clear_additional_text as ClearAdditionalText;
pub use crate::natives::client::clear_all_blip_routes as ClearAllBlipRoutes;
pub use crate::natives::client::clear_all_broken_glass as ClearAllBrokenGlass;
pub use crate::natives::client::clear_all_help_messages as ClearAllHelpMessages;
pub use crate::natives::client::clear_all_ped_props as ClearAllPedProps;
pub use crate::natives::client::clear_all_ped_vehicle_forced_seat_usage as ClearAllPedVehicleForcedSeatUsage;
pub use crate::natives::client::clear_ambient_zone_list_state as ClearAmbientZoneListState;
pub use crate::natives::client::clear_ambient_zone_state as ClearAmbientZoneState;
pub use crate::natives::client::clear_angled_area_of_vehicles as ClearAngledAreaOfVehicles;
pub use crate::natives::client::clear_area as ClearArea;
pub use crate::natives::client::clear_area_leave_vehicle_health as ClearAreaLeaveVehicleHealth;
pub use crate::natives::client::clear_area_of_cops as ClearAreaOfCops;
#[doc(hidden)]
pub use crate::natives::client::clear_area_leave_vehicle_health as ClearAreaOfEverything;
pub use crate::natives::client::clear_area_of_objects as ClearAreaOfObjects;
pub use crate::natives::client::clear_area_of_peds as ClearAreaOfPeds;
pub use crate::natives::client::clear_area_of_projectiles as ClearAreaOfProjectiles;
pub use crate::natives::client::clear_area_of_vehicles as ClearAreaOfVehicles;
pub use crate::natives::client::clear_bit as ClearBit;
pub use crate::natives::client::clear_brief as ClearBrief;
pub use crate::natives::client::clear_cloud_hat as ClearCloudHat;
pub use crate::natives::client::clear_custom_radio_track_list as ClearCustomRadioTrackList;
pub use crate::natives::client::clear_decision_maker_event_response as ClearDecisionMakerEventResponse;
pub use crate::natives::client::clear_draw_origin as ClearDrawOrigin;
pub use crate::natives::client::clear_driveby_task_underneath_driving_task as ClearDrivebyTaskUnderneathDrivingTask;
pub use crate::natives::client::clear_dynamic_pause_menu_error_message as ClearDynamicPauseMenuErrorMessage;
pub use crate::natives::client::clear_entity_last_damage_entity as ClearEntityLastDamageEntity;
pub use crate::natives::client::clear_entity_last_weapon_damage as ClearEntityLastWeaponDamage;
pub use crate::natives::client::clear_extra_timecycle_modifier as ClearExtraTimecycleModifier;
pub use crate::natives::client::clear_facial_clipset_override as ClearFacialClipsetOverride;
pub use crate::natives::client::clear_facial_idle_anim_override as ClearFacialIdleAnimOverride;
pub use crate::natives::client::clear_floating_help as ClearFloatingHelp;
pub use crate::natives::client::clear_focus as ClearFocus;
pub use crate::natives::client::clear_garage_area as ClearGarageArea;
pub use crate::natives::client::clear_gps_custom_route as ClearGpsCustomRoute;
pub use crate::natives::client::clear_gps_disabled_zone_at_index as ClearGpsDisabledZoneAtIndex;
pub use crate::natives::client::clear_gps_flags as ClearGpsFlags;
pub use crate::natives::client::clear_gps_multi_route as ClearGpsMultiRoute;
pub use crate::natives::client::clear_gps_player_waypoint as ClearGpsPlayerWaypoint;
pub use crate::natives::client::clear_gps_race_track as ClearGpsRaceTrack;
pub use crate::natives::client::clear_hd_area as ClearHdArea;
pub use crate::natives::client::clear_help as ClearHelp;
pub use crate::natives::client::clear_interior_for_entity as ClearInteriorForEntity;
pub use crate::natives::client::clear_last_driven_vehicle as ClearLastDrivenVehicle;
pub use crate::natives::client::clear_launch_params as ClearLaunchParams;
pub use crate::natives::client::clear_nitrous as ClearNitrous;
#[doc(hidden)]
pub use crate::natives::client::thefeed_set_scripted_menu_height as ClearNotificationsPos;
pub use crate::natives::client::clear_objects_inside_garage as ClearObjectsInsideGarage;
pub use crate::natives::client::clear_override_weather as ClearOverrideWeather;
pub use crate::natives::client::clear_ped_alternate_movement_anim as ClearPedAlternateMovementAnim;
pub use crate::natives::client::clear_ped_alternate_walk_anim as ClearPedAlternateWalkAnim;
pub use crate::natives::client::clear_ped_blood_damage as ClearPedBloodDamage;
pub use crate::natives::client::clear_ped_blood_damage_by_zone as ClearPedBloodDamageByZone;
pub use crate::natives::client::clear_ped_cover_clipset_override as ClearPedCoverClipsetOverride;
pub use crate::natives::client::clear_ped_damage_decal_by_zone as ClearPedDamageDecalByZone;
pub use crate::natives::client::clear_ped_decorations as ClearPedDecorations;
pub use crate::natives::client::clear_ped_decorations_leave_scars as ClearPedDecorationsLeaveScars;
pub use crate::natives::client::clear_ped_drive_by_clipset_override as ClearPedDriveByClipsetOverride;
pub use crate::natives::client::clear_ped_env_dirt as ClearPedEnvDirt;
#[doc(hidden)]
pub use crate::natives::client::clear_ped_decorations_leave_scars as ClearPedFacialDecorations;
pub use crate::natives::client::clear_ped_in_pause_menu as ClearPedInPauseMenu;
pub use crate::natives::client::clear_ped_last_damage_bone as ClearPedLastDamageBone;
pub use crate::natives::client::clear_ped_last_weapon_damage as ClearPedLastWeaponDamage;
pub use crate::natives::client::clear_ped_non_creation_area as ClearPedNonCreationArea;
pub use crate::natives::client::clear_ped_parachute_pack_variation as ClearPedParachutePackVariation;
pub use crate::natives::client::clear_ped_prop as ClearPedProp;
pub use crate::natives::client::clear_ped_script_task_if_running_threat_response_non_temp_task as ClearPedScriptTaskIfRunningThreatResponseNonTempTask;
pub use crate::natives::client::clear_ped_scuba_gear_variation as ClearPedScubaGearVariation;
pub use crate::natives::client::clear_ped_secondary_task as ClearPedSecondaryTask;
pub use crate::natives::client::clear_ped_stored_hat_prop as ClearPedStoredHatProp;
pub use crate::natives::client::clear_ped_tasks as ClearPedTasks;
pub use crate::natives::client::clear_ped_tasks_immediately as ClearPedTasksImmediately;
pub use crate::natives::client::clear_ped_wetness as ClearPedWetness;
pub use crate::natives::client::clear_player_has_damaged_at_least_one_non_animal_ped as ClearPlayerHasDamagedAtLeastOneNonAnimalPed;
pub use crate::natives::client::clear_player_has_damaged_at_least_one_ped as ClearPlayerHasDamagedAtLeastOnePed;
pub use crate::natives::client::clear_player_parachute_model_override as ClearPlayerParachuteModelOverride;
pub use crate::natives::client::clear_player_parachute_pack_model_override as ClearPlayerParachutePackModelOverride;
pub use crate::natives::client::clear_player_parachute_variation_override as ClearPlayerParachuteVariationOverride;
pub use crate::natives::client::clear_player_reserve_parachute_model_override as ClearPlayerReserveParachuteModelOverride;
pub use crate::natives::client::clear_player_wanted_level as ClearPlayerWantedLevel;
pub use crate::natives::client::clear_popschedule_override_vehicle_model as ClearPopscheduleOverrideVehicleModel;
pub use crate::natives::client::clear_prints as ClearPrints;
pub use crate::natives::client::clear_race_gallery_blips as ClearRaceGalleryBlips;
pub use crate::natives::client::clear_ragdoll_blocking_flags as ClearRagdollBlockingFlags;
pub use crate::natives::client::clear_relationship_between_groups as ClearRelationshipBetweenGroups;
pub use crate::natives::client::clear_reminder_message as ClearReminderMessage;
pub use crate::natives::client::clear_replay_stats as ClearReplayStats;
pub use crate::natives::client::clear_restart_custom_position as ClearRestartCustomPosition;
pub use crate::natives::client::clear_room_for_entity as ClearRoomForEntity;
pub use crate::natives::client::clear_room_for_game_viewport as ClearRoomForGameViewport;
pub use crate::natives::client::clear_sequence_task as ClearSequenceTask;
pub use crate::natives::client::clear_small_prints as ClearSmallPrints;
pub use crate::natives::client::clear_tactical_analysis_points as ClearTacticalAnalysisPoints;
pub use crate::natives::client::clear_this_print as ClearThisPrint;
pub use crate::natives::client::clear_timecycle_modifier as ClearTimecycleModifier;
pub use crate::natives::client::clear_tv_channel_playlist as ClearTvChannelPlaylist;
pub use crate::natives::client::clear_vehicle_custom_primary_colour as ClearVehicleCustomPrimaryColour;
pub use crate::natives::client::clear_vehicle_custom_secondary_colour as ClearVehicleCustomSecondaryColour;
pub use crate::natives::client::clear_vehicle_generator_area_of_interest as ClearVehicleGeneratorAreaOfInterest;
pub use crate::natives::client::clear_vehicle_phone_explosive_device as ClearVehiclePhoneExplosiveDevice;
pub use crate::natives::client::clear_vehicle_route_history as ClearVehicleRouteHistory;
pub use crate::natives::client::clear_vehicle_tasks as ClearVehicleTasks;
pub use crate::natives::client::clear_vehicle_xenon_lights_custom_color as ClearVehicleXenonLightsCustomColor;
pub use crate::natives::client::clear_weather_type_now_persist_network as ClearWeatherTypeNowPersistNetwork;
pub use crate::natives::client::clear_weather_type_persist as ClearWeatherTypePersist;
pub use crate::natives::client::clone_ped as ClonePed;
pub use crate::natives::client::clone_ped_ex as ClonePedEx;
pub use crate::natives::client::clone_ped_to_target as ClonePedToTarget;
pub use crate::natives::client::clone_ped_to_target_ex as ClonePedToTargetEx;
#[doc(hidden)]
pub use crate::natives::client::clone_ped_ex as ClonePed_2;
pub use crate::natives::client::clone_timecycle_modifier as CloneTimecycleModifier;
pub use crate::natives::client::close_bomb_bay_doors as CloseBombBayDoors;
pub use crate::natives::client::close_multiplayer_chat as CloseMultiplayerChat;
pub use crate::natives::client::close_patrol_route as ClosePatrolRoute;
pub use crate::natives::client::close_sequence_task as CloseSequenceTask;
pub use crate::natives::client::close_social_club_menu as CloseSocialClubMenu;
pub use crate::natives::client::cloud_check_availability as CloudCheckAvailability;
pub use crate::natives::client::cloud_delete_member_file as CloudDeleteMemberFile;
pub use crate::natives::client::cloud_did_request_succeed as CloudDidRequestSucceed;
pub use crate::natives::client::cloud_get_availability_check_result as CloudGetAvailabilityCheckResult;
pub use crate::natives::client::cloud_has_request_completed as CloudHasRequestCompleted;
pub use crate::natives::client::cloud_is_checking_availability as CloudIsCheckingAvailability;
pub use crate::natives::client::commit_runtime_texture as CommitRuntimeTexture;
pub use crate::natives::client::compare_strings as CompareStrings;
pub use crate::natives::client::control_landing_gear as ControlLandingGear;
pub use crate::natives::client::control_mounted_weapon as ControlMountedWeapon;
pub use crate::natives::client::convert_posix_time as ConvertPosixTime;
pub use crate::natives::client::copy_memory as CopyMemory;
pub use crate::natives::client::copy_vehicle_damages as CopyVehicleDamages;
pub use crate::natives::client::cos as Cos;
pub use crate::natives::client::create_air_defence_angled_area as CreateAirDefenceAngledArea;
pub use crate::natives::client::create_air_defence_sphere as CreateAirDefenceSphere;
#[doc(hidden)]
pub use crate::natives::client::create_air_defence_angled_area as CreateAirDefenseArea;
#[doc(hidden)]
pub use crate::natives::client::create_air_defence_sphere as CreateAirDefenseSphere;
pub use crate::natives::client::create_ambient_pickup as CreateAmbientPickup;
pub use crate::natives::client::create_audio_submix as CreateAudioSubmix;
pub use crate::natives::client::create_cam as CreateCam;
pub use crate::natives::client::create_cam_with_params as CreateCamWithParams;
pub use crate::natives::client::create_camera as CreateCamera;
pub use crate::natives::client::create_camera_with_params as CreateCameraWithParams;
pub use crate::natives::client::create_checkpoint as CreateCheckpoint;
pub use crate::natives::client::create_cinematic_shot as CreateCinematicShot;
pub use crate::natives::client::create_colshape_circle as CreateColshapeCircle;
pub use crate::natives::client::create_colshape_cuboid as CreateColshapeCuboid;
pub use crate::natives::client::create_colshape_cylinder as CreateColshapeCylinder;
pub use crate::natives::client::create_colshape_polygon as CreateColshapePolygon;
pub use crate::natives::client::create_colshape_rectangle as CreateColshapeRectangle;
pub use crate::natives::client::create_colshape_sphere as CreateColshapeSphere;
pub use crate::natives::client::create_dry_volume as CreateDryVolume;
pub use crate::natives::client::create_dui as CreateDui;
pub use crate::natives::client::create_fake_mp_gamer_tag as CreateFakeMpGamerTag;
pub use crate::natives::client::create_forced_object as CreateForcedObject;
pub use crate::natives::client::create_group as CreateGroup;
pub use crate::natives::client::create_incident as CreateIncident;
pub use crate::natives::client::create_incident_with_entity as CreateIncidentWithEntity;
pub use crate::natives::client::create_itemset as CreateItemset;
#[doc(hidden)]
pub use crate::natives::client::force_lightning_flash as CreateLightningThunder;
pub use crate::natives::client::create_mission_train as CreateMissionTrain;
pub use crate::natives::client::create_mobile_phone as CreateMobilePhone;
pub use crate::natives::client::create_model_hide as CreateModelHide;
pub use crate::natives::client::create_model_hide_excluding_script_objects as CreateModelHideExcludingScriptObjects;
pub use crate::natives::client::create_model_swap as CreateModelSwap;
pub use crate::natives::client::create_money_pickups as CreateMoneyPickups;
#[doc(hidden)]
pub use crate::natives::client::create_fake_mp_gamer_tag as CreateMpGamerTag;
#[doc(hidden)]
pub use crate::natives::client::create_mp_gamer_tag_with_crew_color as CreateMpGamerTagColor;
#[doc(hidden)]
pub use crate::natives::client::create_mp_gamer_tag_with_crew_color as CreateMpGamerTagForNetPlayer;
pub use crate::natives::client::create_mp_gamer_tag_with_crew_color as CreateMpGamerTagWithCrewColor;
pub use crate::natives::client::create_new_scripted_conversation as CreateNewScriptedConversation;
pub use crate::natives::client::create_nm_message as CreateNmMessage;
pub use crate::natives::client::create_non_networked_ambient_pickup as CreateNonNetworkedAmbientPickup;
pub use crate::natives::client::create_non_networked_portable_pickup as CreateNonNetworkedPortablePickup;
pub use crate::natives::client::create_object as CreateObject;
pub use crate::natives::client::create_object_no_offset as CreateObjectNoOffset;
pub use crate::natives::client::create_parachute_bag_object as CreateParachuteBagObject;
#[doc(hidden)]
pub use crate::natives::client::create_parachute_bag_object as CreateParachuteObject;
pub use crate::natives::client::create_patrol_route as CreatePatrolRoute;
pub use crate::natives::client::create_ped as CreatePed;
pub use crate::natives::client::create_ped_inside_vehicle as CreatePedInsideVehicle;
pub use crate::natives::client::create_pick_up_rope_for_cargobob as CreatePickUpRopeForCargobob;
pub use crate::natives::client::create_pickup as CreatePickup;
pub use crate::natives::client::create_pickup_rotate as CreatePickupRotate;
pub use crate::natives::client::create_portable_pickup as CreatePortablePickup;
#[doc(hidden)]
pub use crate::natives::client::create_non_networked_portable_pickup as CreatePortablePickup_2;
pub use crate::natives::client::create_random_ped as CreateRandomPed;
pub use crate::natives::client::create_random_ped_as_driver as CreateRandomPedAsDriver;
pub use crate::natives::client::create_runtime_texture as CreateRuntimeTexture;
pub use crate::natives::client::create_runtime_texture_from_dui_handle as CreateRuntimeTextureFromDuiHandle;
pub use crate::natives::client::create_runtime_texture_from_image as CreateRuntimeTextureFromImage;
pub use crate::natives::client::create_runtime_txd as CreateRuntimeTxd;
pub use crate::natives::client::create_script_vehicle_generator as CreateScriptVehicleGenerator;
pub use crate::natives::client::create_synchronized_scene as CreateSynchronizedScene;
pub use crate::natives::client::create_synchronized_scene_2 as CreateSynchronizedScene_2;
pub use crate::natives::client::create_timecycle_modifier as CreateTimecycleModifier;
pub use crate::natives::client::create_tracked_point as CreateTrackedPoint;
pub use crate::natives::client::create_vehicle as CreateVehicle;
pub use crate::natives::client::create_weapon_object as CreateWeaponObject;
pub use crate::natives::client::custom_menu_coordinates as CustomMenuCoordinates;
pub use crate::natives::client::dataarray_add_bool as DataarrayAddBool;
pub use crate::natives::client::dataarray_add_dict as DataarrayAddDict;
pub use crate::natives::client::dataarray_add_float as DataarrayAddFloat;
pub use crate::natives::client::dataarray_add_int as DataarrayAddInt;
pub use crate::natives::client::dataarray_add_string as DataarrayAddString;
pub use crate::natives::client::dataarray_add_vector as DataarrayAddVector;
pub use crate::natives::client::dataarray_get_bool as DataarrayGetBool;
pub use crate::natives::client::dataarray_get_count as DataarrayGetCount;
pub use crate::natives::client::dataarray_get_dict as DataarrayGetDict;
pub use crate::natives::client::dataarray_get_float as DataarrayGetFloat;
pub use crate::natives::client::dataarray_get_int as DataarrayGetInt;
pub use crate::natives::client::dataarray_get_string as DataarrayGetString;
pub use crate::natives::client::dataarray_get_type as DataarrayGetType;
pub use crate::natives::client::dataarray_get_vector as DataarrayGetVector;
pub use crate::natives::client::datadict_create_array as DatadictCreateArray;
pub use crate::natives::client::datadict_create_dict as DatadictCreateDict;
pub use crate::natives::client::datadict_get_array as DatadictGetArray;
pub use crate::natives::client::datadict_get_bool as DatadictGetBool;
pub use crate::natives::client::datadict_get_dict as DatadictGetDict;
pub use crate::natives::client::datadict_get_float as DatadictGetFloat;
pub use crate::natives::client::datadict_get_int as DatadictGetInt;
pub use crate::natives::client::datadict_get_string as DatadictGetString;
pub use crate::natives::client::datadict_get_type as DatadictGetType;
pub use crate::natives::client::datadict_get_vector as DatadictGetVector;
pub use crate::natives::client::datadict_set_bool as DatadictSetBool;
pub use crate::natives::client::datadict_set_float as DatadictSetFloat;
pub use crate::natives::client::datadict_set_int as DatadictSetInt;
pub use crate::natives::client::datadict_set_string as DatadictSetString;
pub use crate::natives::client::datadict_set_vector as DatadictSetVector;
pub use crate::natives::client::datafile_clear_watch_list as DatafileClearWatchList;
pub use crate::natives::client::datafile_create as DatafileCreate;
pub use crate::natives::client::datafile_delete as DatafileDelete;
pub use crate::natives::client::datafile_delete_requested_file as DatafileDeleteRequestedFile;
pub use crate::natives::client::datafile_flush_mission_header as DatafileFlushMissionHeader;
pub use crate::natives::client::datafile_get_file_dict as DatafileGetFileDict;
pub use crate::natives::client::datafile_has_loaded_file_data as DatafileHasLoadedFileData;
pub use crate::natives::client::datafile_has_valid_file_data as DatafileHasValidFileData;
pub use crate::natives::client::datafile_is_save_pending as DatafileIsSavePending;
pub use crate::natives::client::datafile_is_valid_request_id as DatafileIsValidRequestId;
pub use crate::natives::client::datafile_load_offline_ugc as DatafileLoadOfflineUgc;
pub use crate::natives::client::datafile_select_active_file as DatafileSelectActiveFile;
pub use crate::natives::client::datafile_select_creator_stats as DatafileSelectCreatorStats;
pub use crate::natives::client::datafile_select_ugc_data as DatafileSelectUgcData;
pub use crate::natives::client::datafile_select_ugc_player_data as DatafileSelectUgcPlayerData;
pub use crate::natives::client::datafile_select_ugc_stats as DatafileSelectUgcStats;
pub use crate::natives::client::datafile_start_save_to_cloud as DatafileStartSaveToCloud;
pub use crate::natives::client::datafile_store_mission_header as DatafileStoreMissionHeader;
pub use crate::natives::client::datafile_update_save_to_cloud as DatafileUpdateSaveToCloud;
pub use crate::natives::client::datafile_watch_request_id as DatafileWatchRequestId;
pub use crate::natives::client::deactivate_audio_slowmo_mode as DeactivateAudioSlowmoMode;
pub use crate::natives::client::deactivate_interior_entity_set as DeactivateInteriorEntitySet;
pub use crate::natives::client::decor_exist_on as DecorExistOn;
pub use crate::natives::client::decor_get_bool as DecorGetBool;
pub use crate::natives::client::decor_get_float as DecorGetFloat;
pub use crate::natives::client::decor_get_int as DecorGetInt;
pub use crate::natives::client::decor_is_registered_as_type as DecorIsRegisteredAsType;
pub use crate::natives::client::decor_register as DecorRegister;
pub use crate::natives::client::decor_register_lock as DecorRegisterLock;
pub use crate::natives::client::decor_remove as DecorRemove;
pub use crate::natives::client::decor_set_bool as DecorSetBool;
pub use crate::natives::client::decor_set_float as DecorSetFloat;
pub use crate::natives::client::decor_set_int as DecorSetInt;
pub use crate::natives::client::decor_set_time as DecorSetTime;
pub use crate::natives::client::delete_all_trains as DeleteAllTrains;
pub use crate::natives::client::delete_checkpoint as DeleteCheckpoint;
pub use crate::natives::client::delete_child_rope as DeleteChildRope;
pub use crate::natives::client::delete_colshape as DeleteColshape;
pub use crate::natives::client::delete_entity as DeleteEntity;
pub use crate::natives::client::delete_function_reference as DeleteFunctionReference;
pub use crate::natives::client::delete_incident as DeleteIncident;
pub use crate::natives::client::delete_mission_train as DeleteMissionTrain;
pub use crate::natives::client::delete_object as DeleteObject;
pub use crate::natives::client::delete_patrol_route as DeletePatrolRoute;
pub use crate::natives::client::delete_ped as DeletePed;
pub use crate::natives::client::delete_resource_kvp as DeleteResourceKvp;
pub use crate::natives::client::delete_resource_kvp_no_sync as DeleteResourceKvpNoSync;
pub use crate::natives::client::delete_rope as DeleteRope;
pub use crate::natives::client::delete_script_vehicle_generator as DeleteScriptVehicleGenerator;
pub use crate::natives::client::delete_stunt_jump as DeleteStuntJump;
pub use crate::natives::client::delete_vehicle as DeleteVehicle;
#[doc(hidden)]
pub use crate::natives::client::delete_waypoints_from_this_player as DeleteWaypoint;
pub use crate::natives::client::delete_waypoints_from_this_player as DeleteWaypointsFromThisPlayer;
pub use crate::natives::client::deposit_vc as DepositVc;
pub use crate::natives::client::destroy_all_cams as DestroyAllCams;
pub use crate::natives::client::destroy_cam as DestroyCam;
pub use crate::natives::client::destroy_dui as DestroyDui;
pub use crate::natives::client::destroy_itemset as DestroyItemset;
pub use crate::natives::client::destroy_mobile_phone as DestroyMobilePhone;
#[doc(hidden)]
pub use crate::natives::client::is_switch_skipping_descent as DestroyPlayerInPauseMenu;
pub use crate::natives::client::destroy_tracked_point as DestroyTrackedPoint;
pub use crate::natives::client::detach_cam as DetachCam;
pub use crate::natives::client::detach_container_from_handler_frame as DetachContainerFromHandlerFrame;
pub use crate::natives::client::detach_entity as DetachEntity;
pub use crate::natives::client::detach_entity_from_cargobob as DetachEntityFromCargobob;
pub use crate::natives::client::detach_portable_pickup_from_ped as DetachPortablePickupFromPed;
pub use crate::natives::client::detach_rope_from_entity as DetachRopeFromEntity;
pub use crate::natives::client::detach_synchronized_scene as DetachSynchronizedScene;
pub use crate::natives::client::detach_vehicle_from_any_cargobob as DetachVehicleFromAnyCargobob;
pub use crate::natives::client::detach_vehicle_from_any_tow_truck as DetachVehicleFromAnyTowTruck;
pub use crate::natives::client::detach_vehicle_from_cargobob as DetachVehicleFromCargobob;
pub use crate::natives::client::detach_vehicle_from_tow_truck as DetachVehicleFromTowTruck;
pub use crate::natives::client::detach_vehicle_from_trailer as DetachVehicleFromTrailer;
#[doc(hidden)]
pub use crate::natives::client::pop_out_vehicle_windscreen as DetachVehicleWindscreen;
pub use crate::natives::client::detonate_vehicle_phone_explosive_device as DetonateVehiclePhoneExplosiveDevice;
pub use crate::natives::client::disable_aim_cam_this_update as DisableAimCamThisUpdate;
pub use crate::natives::client::disable_all_control_actions as DisableAllControlActions;
#[doc(hidden)]
pub use crate::natives::client::pause_death_arrest_restart as DisableAutomaticRespawn;
#[doc(hidden)]
pub use crate::natives::client::get_new_selected_mission_creator_blip as DisableBlipNameForVar;
pub use crate::natives::client::disable_cam_collision_for_entity as DisableCamCollisionForEntity;
pub use crate::natives::client::disable_cam_collision_for_object as DisableCamCollisionForObject;
pub use crate::natives::client::disable_cinematic_bonnet_camera_this_update as DisableCinematicBonnetCameraThisUpdate;
pub use crate::natives::client::disable_control_action as DisableControlAction;
pub use crate::natives::client::disable_editor_runtime as DisableEditorRuntime;
#[doc(hidden)]
pub use crate::natives::client::disable_on_foot_first_person_view_this_update as DisableFirstPersonCamThisFrame;
pub use crate::natives::client::disable_frontend_this_frame as DisableFrontendThisFrame;
pub use crate::natives::client::disable_head_blend_palette_color as DisableHeadBlendPaletteColor;
pub use crate::natives::client::disable_hospital_restart as DisableHospitalRestart;
pub use crate::natives::client::disable_idle_camera as DisableIdleCamera;
pub use crate::natives::client::disable_individual_plane_propeller as DisableIndividualPlanePropeller;
pub use crate::natives::client::disable_input_group as DisableInputGroup;
pub use crate::natives::client::disable_interior as DisableInterior;
#[doc(hidden)]
pub use crate::natives::client::deactivate_interior_entity_set as DisableInteriorProp;
pub use crate::natives::client::disable_moon_cycle_override as DisableMoonCycleOverride;
pub use crate::natives::client::disable_multiplayer_chat as DisableMultiplayerChat;
pub use crate::natives::client::disable_navmesh_in_area as DisableNavmeshInArea;
pub use crate::natives::client::disable_occlusion_this_frame as DisableOcclusionThisFrame;
pub use crate::natives::client::disable_on_foot_first_person_view_this_update as DisableOnFootFirstPersonViewThisUpdate;
pub use crate::natives::client::disable_ped_heatscale_override as DisablePedHeatscaleOverride;
pub use crate::natives::client::disable_ped_pain_audio as DisablePedPainAudio;
#[doc(hidden)]
pub use crate::natives::client::cell_cam_activate_selfie_mode as DisablePhoneThisFrame;
pub use crate::natives::client::disable_plane_aileron as DisablePlaneAileron;
#[doc(hidden)]
pub use crate::natives::client::disable_individual_plane_propeller as DisablePlanePropeller;
pub use crate::natives::client::disable_player_firing as DisablePlayerFiring;
pub use crate::natives::client::disable_player_vehicle_rewards as DisablePlayerVehicleRewards;
#[doc(hidden)]
pub use crate::natives::client::cancel_all_police_reports as DisablePoliceReports;
pub use crate::natives::client::disable_police_restart as DisablePoliceRestart;
#[doc(hidden)]
pub use crate::natives::client::hide_minimap_exterior_map_this_frame as DisableRadarThisFrame;
pub use crate::natives::client::disable_raw_key_this_frame as DisableRawKeyThisFrame;
pub use crate::natives::client::disable_rockstar_editor_camera_changes as DisableRockstarEditorCameraChanges;
pub use crate::natives::client::disable_screenblur_fade as DisableScreenblurFade;
pub use crate::natives::client::disable_script_ambient_effects as DisableScriptAmbientEffects;
pub use crate::natives::client::disable_script_brain_set as DisableScriptBrainSet;
pub use crate::natives::client::disable_stunt_jump_set as DisableStuntJumpSet;
pub use crate::natives::client::disable_switch_outro_fx as DisableSwitchOutroFx;
pub use crate::natives::client::disable_vehicle_distantlights as DisableVehicleDistantlights;
#[doc(hidden)]
pub use crate::natives::client::disable_cinematic_bonnet_camera_this_update as DisableVehicleFirstPersonCamThisFrame;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_has_muted_sirens as DisableVehicleImpactExplosionActivation;
pub use crate::natives::client::disable_vehicle_neon_lights as DisableVehicleNeonLights;
pub use crate::natives::client::disable_vehicle_passenger_idle_camera as DisableVehiclePassengerIdleCamera;
pub use crate::natives::client::disable_vehicle_turret_movement_this_frame as DisableVehicleTurretMovementThisFrame;
pub use crate::natives::client::disable_vehicle_weapon as DisableVehicleWeapon;
pub use crate::natives::client::disable_vehicle_world_collision as DisableVehicleWorldCollision;
pub use crate::natives::client::disable_worldhorizon_rendering as DisableWorldhorizonRendering;
pub use crate::natives::client::display_ammo_this_frame as DisplayAmmoThisFrame;
pub use crate::natives::client::display_area_name as DisplayAreaName;
pub use crate::natives::client::display_cash as DisplayCash;
#[doc(hidden)]
pub use crate::natives::client::set_distant_cars_enabled as DisplayDistantVehicles;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_display_help as DisplayHelpTextFromStringLabel;
pub use crate::natives::client::display_help_text_this_frame as DisplayHelpTextThisFrame;
pub use crate::natives::client::display_hud as DisplayHud;
pub use crate::natives::client::display_hud_when_dead_this_frame as DisplayHudWhenDeadThisFrame;
pub use crate::natives::client::display_hud_when_paused_this_frame as DisplayHudWhenPausedThisFrame;
#[doc(hidden)]
pub use crate::natives::client::open_reportugc_menu as DisplayJobReport;
pub use crate::natives::client::display_onscreen_keyboard as DisplayOnscreenKeyboard;
pub use crate::natives::client::display_onscreen_keyboard_with_longer_initial_string as DisplayOnscreenKeyboardWithLongerInitialString;
#[doc(hidden)]
pub use crate::natives::client::display_onscreen_keyboard_with_longer_initial_string as DisplayOnscreenKeyboard_2;
pub use crate::natives::client::display_player_name_tags_on_blips as DisplayPlayerNameTagsOnBlips;
pub use crate::natives::client::display_radar as DisplayRadar;
pub use crate::natives::client::display_sniper_scope_this_frame as DisplaySniperScopeThisFrame;
pub use crate::natives::client::display_system_signin_ui as DisplaySystemSigninUi;
#[doc(hidden)]
pub use crate::natives::client::take_ownership_of_synchronized_scene as DisposeSynchronizedScene;
pub use crate::natives::client::distant_cop_car_sirens as DistantCopCarSirens;
pub use crate::natives::client::do_auto_save as DoAutoSave;
pub use crate::natives::client::do_screen_fade_in as DoScreenFadeIn;
pub use crate::natives::client::do_screen_fade_out as DoScreenFadeOut;
pub use crate::natives::client::does_air_defense_zone_exist as DoesAirDefenseZoneExist;
pub use crate::natives::client::does_anim_dict_exist as DoesAnimDictExist;
pub use crate::natives::client::does_blip_exist as DoesBlipExist;
pub use crate::natives::client::does_blip_have_gps_route as DoesBlipHaveGpsRoute;
pub use crate::natives::client::does_cam_exist as DoesCamExist;
pub use crate::natives::client::does_cargobob_have_pick_up_rope as DoesCargobobHavePickUpRope;
pub use crate::natives::client::does_cargobob_have_pickup_magnet as DoesCargobobHavePickupMagnet;
pub use crate::natives::client::does_colshape_exist as DoesColshapeExist;
pub use crate::natives::client::does_context_exist_for_this_ped as DoesContextExistForThisPed;
pub use crate::natives::client::does_cutscene_entity_exist as DoesCutsceneEntityExist;
#[doc(hidden)]
pub use crate::natives::client::does_rayfire_map_object_exist as DoesDesObjectExist;
#[doc(hidden)]
pub use crate::natives::client::is_door_registered_with_system as DoesDoorExist;
pub use crate::natives::client::does_entity_belong_to_this_script as DoesEntityBelongToThisScript;
pub use crate::natives::client::does_entity_exist as DoesEntityExist;
pub use crate::natives::client::does_entity_have_anim_director as DoesEntityHaveAnimDirector;
pub use crate::natives::client::does_entity_have_drawable as DoesEntityHaveDrawable;
#[doc(hidden)]
pub use crate::natives::client::get_has_object_frag_inst as DoesEntityHaveFragInst;
pub use crate::natives::client::does_entity_have_physics as DoesEntityHavePhysics;
pub use crate::natives::client::does_entity_have_skeleton_data as DoesEntityHaveSkeletonData;
pub use crate::natives::client::does_extra_exist as DoesExtraExist;
pub use crate::natives::client::does_group_exist as DoesGroupExist;
pub use crate::natives::client::does_latest_brief_string_exist as DoesLatestBriefStringExist;
pub use crate::natives::client::does_navmesh_blocking_object_exist as DoesNavmeshBlockingObjectExist;
pub use crate::natives::client::does_object_of_type_exist_at_coords as DoesObjectOfTypeExistAtCoords;
pub use crate::natives::client::does_particle_fx_looped_exist as DoesParticleFxLoopedExist;
pub use crate::natives::client::does_ped_have_ai_blip as DoesPedHaveAiBlip;
pub use crate::natives::client::does_pickup_exist as DoesPickupExist;
pub use crate::natives::client::does_pickup_object_exist as DoesPickupObjectExist;
pub use crate::natives::client::does_pickup_of_type_exist_in_area as DoesPickupOfTypeExistInArea;
pub use crate::natives::client::does_player_veh_have_radio as DoesPlayerVehHaveRadio;
pub use crate::natives::client::does_pop_multiplier_area_exist as DoesPopMultiplierAreaExist;
pub use crate::natives::client::does_pop_multiplier_sphere_exist as DoesPopMultiplierSphereExist;
pub use crate::natives::client::does_rayfire_map_object_exist as DoesRayfireMapObjectExist;
pub use crate::natives::client::does_relationship_group_exist as DoesRelationshipGroupExist;
pub use crate::natives::client::does_rope_belong_to_this_script as DoesRopeBelongToThisScript;
pub use crate::natives::client::does_rope_exist as DoesRopeExist;
pub use crate::natives::client::does_scenario_blocking_area_exist as DoesScenarioBlockingAreaExist;
pub use crate::natives::client::does_scenario_exist_in_area as DoesScenarioExistInArea;
pub use crate::natives::client::does_scenario_group_exist as DoesScenarioGroupExist;
pub use crate::natives::client::does_scenario_of_type_exist_in_area as DoesScenarioOfTypeExistInArea;
pub use crate::natives::client::does_script_exist as DoesScriptExist;
pub use crate::natives::client::does_script_vehicle_generator_exist as DoesScriptVehicleGeneratorExist;
pub use crate::natives::client::does_script_with_name_hash_exist as DoesScriptWithNameHashExist;
pub use crate::natives::client::does_scripted_cover_point_exist_at_coords as DoesScriptedCoverPointExistAtCoords;
pub use crate::natives::client::does_shop_ped_apparel_have_restriction_tag as DoesShopPedApparelHaveRestrictionTag;
pub use crate::natives::client::does_text_block_exist as DoesTextBlockExist;
pub use crate::natives::client::does_text_label_exist as DoesTextLabelExist;
pub use crate::natives::client::does_timecycle_modifier_has_var as DoesTimecycleModifierHasVar;
pub use crate::natives::client::does_train_stop_at_stations as DoesTrainStopAtStations;
pub use crate::natives::client::does_vehicle_allow_rappel as DoesVehicleAllowRappel;
pub use crate::natives::client::does_vehicle_exist_with_decorator as DoesVehicleExistWithDecorator;
pub use crate::natives::client::does_vehicle_have_crew_emblem as DoesVehicleHaveCrewEmblem;
#[doc(hidden)]
pub use crate::natives::client::does_vehicle_have_crew_emblem as DoesVehicleHaveDecal;
#[doc(hidden)]
pub use crate::natives::client::get_is_door_valid as DoesVehicleHaveDoor;
#[doc(hidden)]
pub use crate::natives::client::get_can_vehicle_jump as DoesVehicleHaveJumpingAbility;
pub use crate::natives::client::does_vehicle_have_landing_gear as DoesVehicleHaveLandingGear;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_has_parachute as DoesVehicleHaveParachute;
#[doc(hidden)]
pub use crate::natives::client::get_has_retractable_wheels as DoesVehicleHaveRetractableWheels;
#[doc(hidden)]
pub use crate::natives::client::get_has_rocket_boost as DoesVehicleHaveRocketBoost;
pub use crate::natives::client::does_vehicle_have_roof as DoesVehicleHaveRoof;
pub use crate::natives::client::does_vehicle_have_searchlight as DoesVehicleHaveSearchlight;
pub use crate::natives::client::does_vehicle_have_stuck_vehicle_check as DoesVehicleHaveStuckVehicleCheck;
pub use crate::natives::client::does_vehicle_have_weapons as DoesVehicleHaveWeapons;
pub use crate::natives::client::does_vehicle_tyre_exist as DoesVehicleTyreExist;
pub use crate::natives::client::does_vehicle_use_fuel as DoesVehicleUseFuel;
pub use crate::natives::client::does_weapon_take_weapon_component as DoesWeaponTakeWeaponComponent;
pub use crate::natives::client::dont_render_in_game_ui as DontRenderInGameUi;
pub use crate::natives::client::dont_tilt_minimap_this_frame as DontTiltMinimapThisFrame;
pub use crate::natives::client::door_control as DoorControl;
pub use crate::natives::client::door_system_find_existing_door as DoorSystemFindExistingDoor;
pub use crate::natives::client::door_system_get_active as DoorSystemGetActive;
pub use crate::natives::client::door_system_get_automatic_distance as DoorSystemGetAutomaticDistance;
pub use crate::natives::client::door_system_get_door_pending_state as DoorSystemGetDoorPendingState;
pub use crate::natives::client::door_system_get_door_state as DoorSystemGetDoorState;
pub use crate::natives::client::door_system_get_is_physics_loaded as DoorSystemGetIsPhysicsLoaded;
pub use crate::natives::client::door_system_get_open_ratio as DoorSystemGetOpenRatio;
pub use crate::natives::client::door_system_get_size as DoorSystemGetSize;
pub use crate::natives::client::door_system_set_automatic_distance as DoorSystemSetAutomaticDistance;
pub use crate::natives::client::door_system_set_automatic_rate as DoorSystemSetAutomaticRate;
pub use crate::natives::client::door_system_set_door_state as DoorSystemSetDoorState;
pub use crate::natives::client::door_system_set_hold_open as DoorSystemSetHoldOpen;
pub use crate::natives::client::door_system_set_open_ratio as DoorSystemSetOpenRatio;
pub use crate::natives::client::door_system_set_spring_removed as DoorSystemSetSpringRemoved;
#[doc(hidden)]
pub use crate::natives::client::cloud_check_availability as DownloadCheck;
pub use crate::natives::client::draw_bink_movie as DrawBinkMovie;
pub use crate::natives::client::draw_box as DrawBox;
pub use crate::natives::client::draw_corona as DrawCorona;
pub use crate::natives::client::draw_debug_box as DrawDebugBox;
pub use crate::natives::client::draw_debug_cross as DrawDebugCross;
pub use crate::natives::client::draw_debug_line as DrawDebugLine;
pub use crate::natives::client::draw_debug_line_with_two_colours as DrawDebugLineWithTwoColours;
pub use crate::natives::client::draw_debug_sphere as DrawDebugSphere;
pub use crate::natives::client::draw_debug_text as DrawDebugText;
pub use crate::natives::client::draw_debug_text_2d as DrawDebugText_2d;
#[doc(hidden)]
pub use crate::natives::client::set_warning_message_with_alert as DrawFrontendAlert;
pub use crate::natives::client::draw_gizmo as DrawGizmo;
pub use crate::natives::client::draw_glow_sphere as DrawGlowSphere;
pub use crate::natives::client::draw_hud_over_fade_this_frame as DrawHudOverFadeThisFrame;
pub use crate::natives::client::draw_interactive_sprite as DrawInteractiveSprite;
pub use crate::natives::client::draw_light as DrawLight;
pub use crate::natives::client::draw_light_with_range as DrawLightWithRange;
pub use crate::natives::client::draw_light_with_range_and_shadow as DrawLightWithRangeAndShadow;
#[doc(hidden)]
pub use crate::natives::client::draw_light_with_range_and_shadow as DrawLightWithRangeWithShadow;
pub use crate::natives::client::draw_line as DrawLine;
pub use crate::natives::client::draw_line_2d as DrawLine_2d;
pub use crate::natives::client::draw_low_quality_photo_to_phone as DrawLowQualityPhotoToPhone;
pub use crate::natives::client::draw_marker as DrawMarker;
pub use crate::natives::client::draw_marker_2 as DrawMarker_2;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_ticker as DrawNotification;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_crewtag as DrawNotificationApartmentInvite;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_award as DrawNotificationAward;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_crewtag_with_game_name as DrawNotificationClanInvite;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_award as DrawNotificationIcon;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_replay_input as DrawNotificationWithButton;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_replay_icon as DrawNotificationWithIcon;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_ticker_forced as DrawNotification_2;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_ticker_with_tokens as DrawNotification_3;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_mpticker as DrawNotification_4;
pub use crate::natives::client::draw_poly as DrawPoly;
pub use crate::natives::client::draw_rect as DrawRect;
pub use crate::natives::client::draw_rect_rotated as DrawRectRotated;
pub use crate::natives::client::draw_scaleform_movie as DrawScaleformMovie;
pub use crate::natives::client::draw_scaleform_movie_fullscreen as DrawScaleformMovieFullscreen;
pub use crate::natives::client::draw_scaleform_movie_fullscreen_masked as DrawScaleformMovieFullscreenMasked;
pub use crate::natives::client::draw_scaleform_movie_3d as DrawScaleformMovie_3d;
#[doc(hidden)]
pub use crate::natives::client::draw_scaleform_movie_3d_solid as DrawScaleformMovie_3dNonAdditive;
pub use crate::natives::client::draw_scaleform_movie_3d_solid as DrawScaleformMovie_3dSolid;
pub use crate::natives::client::draw_showroom as DrawShowroom;
pub use crate::natives::client::draw_sphere as DrawSphere;
pub use crate::natives::client::draw_spot_light as DrawSpotLight;
pub use crate::natives::client::draw_spot_light_with_shadow as DrawSpotLightWithShadow;
pub use crate::natives::client::draw_sprite as DrawSprite;
#[doc(hidden)]
pub use crate::natives::client::draw_textured_poly as DrawSpritePoly;
pub use crate::natives::client::draw_sprite_poly_2 as DrawSpritePoly_2;
pub use crate::natives::client::draw_sprite_uv as DrawSpriteUv;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_print as DrawSubtitleTimed;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_display_text as DrawText;
pub use crate::natives::client::draw_textured_poly as DrawTexturedPoly;
pub use crate::natives::client::draw_tv_channel as DrawTvChannel;
pub use crate::natives::client::drop_ambient_prop as DropAmbientProp;
pub use crate::natives::client::duplicate_function_reference as DuplicateFunctionReference;
#[doc(hidden)]
pub use crate::natives::client::add_entity_to_audio_mix_group as DynamicMixerRelatedFn;
pub use crate::natives::client::eject_jb700_roof as EjectJb700Roof;
pub use crate::natives::client::enable_aircraft_obstacle_avoidance as EnableAircraftObstacleAvoidance;
pub use crate::natives::client::enable_alien_blood_vfx as EnableAlienBloodVfx;
pub use crate::natives::client::enable_all_control_actions as EnableAllControlActions;
#[doc(hidden)]
pub use crate::natives::client::create_pick_up_rope_for_cargobob as EnableCargobobHook;
pub use crate::natives::client::enable_clown_blood_vfx as EnableClownBloodVfx;
pub use crate::natives::client::enable_control_action as EnableControlAction;
pub use crate::natives::client::enable_crosshair_this_frame as EnableCrosshairThisFrame;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_redraw_instructional_buttons as EnableDeathbloodSeethrough;
pub use crate::natives::client::enable_dispatch_service as EnableDispatchService;
pub use crate::natives::client::enable_editor_runtime as EnableEditorRuntime;
pub use crate::natives::client::enable_entity_unk as EnableEntityUnk;
pub use crate::natives::client::enable_exterior_cull_model_this_frame as EnableExteriorCullModelThisFrame;
#[doc(hidden)]
pub use crate::natives::client::toggle_paused_renderphases as EnableGameplayCam;
pub use crate::natives::client::enable_individual_plane_propeller as EnableIndividualPlanePropeller;
#[doc(hidden)]
pub use crate::natives::client::activate_interior_entity_set as EnableInteriorProp;
pub use crate::natives::client::enable_laser_sight_rendering as EnableLaserSightRendering;
pub use crate::natives::client::enable_moon_cycle_override as EnableMoonCycleOverride;
pub use crate::natives::client::enable_movie_keyframe_wait as EnableMovieKeyframeWait;
pub use crate::natives::client::enable_movie_subtitles as EnableMovieSubtitles;
#[doc(hidden)]
pub use crate::natives::client::set_instance_priority_mode as EnableMpDlcMaps;
pub use crate::natives::client::enable_saving_in_garage as EnableSavingInGarage;
pub use crate::natives::client::enable_script_brain_set as EnableScriptBrainSet;
pub use crate::natives::client::enable_script_cull_model_this_frame as EnableScriptCullModelThisFrame;
pub use crate::natives::client::enable_special_ability as EnableSpecialAbility;
pub use crate::natives::client::enable_stall_warning_sounds as EnableStallWarningSounds;
pub use crate::natives::client::enable_stunt_jump_audio as EnableStuntJumpAudio;
pub use crate::natives::client::enable_stunt_jump_set as EnableStuntJumpSet;
pub use crate::natives::client::enable_switch_pause_before_descent as EnableSwitchPauseBeforeDescent;
pub use crate::natives::client::enable_tennis_mode as EnableTennisMode;
pub use crate::natives::client::enable_vehicle_exhaust_pops as EnableVehicleExhaustPops;
pub use crate::natives::client::enable_vehicle_fanbelt_damage as EnableVehicleFanbeltDamage;
pub use crate::natives::client::end_find_kvp as EndFindKvp;
pub use crate::natives::client::end_find_object as EndFindObject;
pub use crate::natives::client::end_find_ped as EndFindPed;
pub use crate::natives::client::end_find_pickup as EndFindPickup;
pub use crate::natives::client::end_find_vehicle as EndFindVehicle;
pub use crate::natives::client::end_petrol_trail_decals as EndPetrolTrailDecals;
pub use crate::natives::client::end_replay_stats as EndReplayStats;
pub use crate::natives::client::end_scaleform_movie_method as EndScaleformMovieMethod;
#[doc(hidden)]
pub use crate::natives::client::end_scaleform_movie_method_return_value as EndScaleformMovieMethodReturn;
pub use crate::natives::client::end_scaleform_movie_method_return_value as EndScaleformMovieMethodReturnValue;
pub use crate::natives::client::end_srl as EndSrl;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_busyspinner_on as EndTextCommandBusyString;
pub use crate::natives::client::end_text_command_busyspinner_on as EndTextCommandBusyspinnerOn;
pub use crate::natives::client::end_text_command_clear_print as EndTextCommandClearPrint;
pub use crate::natives::client::end_text_command_display_help as EndTextCommandDisplayHelp;
pub use crate::natives::client::end_text_command_display_text as EndTextCommandDisplayText;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_line_count as EndTextCommandGetLineCount;
pub use crate::natives::client::end_text_command_get_width as EndTextCommandGetWidth;
pub use crate::natives::client::end_text_command_is_message_displayed as EndTextCommandIsMessageDisplayed;
pub use crate::natives::client::end_text_command_is_this_help_message_being_displayed as EndTextCommandIsThisHelpMessageBeingDisplayed;
pub use crate::natives::client::end_text_command_line_count as EndTextCommandLineCount;
pub use crate::natives::client::end_text_command_objective as EndTextCommandObjective;
pub use crate::natives::client::end_text_command_override_button_text as EndTextCommandOverrideButtonText;
pub use crate::natives::client::end_text_command_print as EndTextCommandPrint;
pub use crate::natives::client::end_text_command_scaleform_string as EndTextCommandScaleformString;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_unparsed_scaleform_string as EndTextCommandScaleformString_2;
pub use crate::natives::client::end_text_command_set_blip_name as EndTextCommandSetBlipName;
pub use crate::natives::client::end_text_command_thefeed_post_award as EndTextCommandThefeedPostAward;
pub use crate::natives::client::end_text_command_thefeed_post_crew_rankup as EndTextCommandThefeedPostCrewRankup;
pub use crate::natives::client::end_text_command_thefeed_post_crewtag as EndTextCommandThefeedPostCrewtag;
pub use crate::natives::client::end_text_command_thefeed_post_crewtag_with_game_name as EndTextCommandThefeedPostCrewtagWithGameName;
pub use crate::natives::client::end_text_command_thefeed_post_messagetext as EndTextCommandThefeedPostMessagetext;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_messagetext_gxt_entry as EndTextCommandThefeedPostMessagetextEntry;
pub use crate::natives::client::end_text_command_thefeed_post_messagetext_gxt_entry as EndTextCommandThefeedPostMessagetextGxtEntry;
pub use crate::natives::client::end_text_command_thefeed_post_messagetext_tu as EndTextCommandThefeedPostMessagetextTu;
pub use crate::natives::client::end_text_command_thefeed_post_messagetext_with_crew_tag as EndTextCommandThefeedPostMessagetextWithCrewTag;
pub use crate::natives::client::end_text_command_thefeed_post_messagetext_with_crew_tag_and_additional_icon as EndTextCommandThefeedPostMessagetextWithCrewTagAndAdditionalIcon;
pub use crate::natives::client::end_text_command_thefeed_post_mpticker as EndTextCommandThefeedPostMpticker;
pub use crate::natives::client::end_text_command_thefeed_post_replay_icon as EndTextCommandThefeedPostReplayIcon;
pub use crate::natives::client::end_text_command_thefeed_post_replay_input as EndTextCommandThefeedPostReplayInput;
pub use crate::natives::client::end_text_command_thefeed_post_stats as EndTextCommandThefeedPostStats;
pub use crate::natives::client::end_text_command_thefeed_post_ticker as EndTextCommandThefeedPostTicker;
pub use crate::natives::client::end_text_command_thefeed_post_ticker_forced as EndTextCommandThefeedPostTickerForced;
pub use crate::natives::client::end_text_command_thefeed_post_ticker_with_tokens as EndTextCommandThefeedPostTickerWithTokens;
pub use crate::natives::client::end_text_command_thefeed_post_unlock as EndTextCommandThefeedPostUnlock;
pub use crate::natives::client::end_text_command_thefeed_post_unlock_tu as EndTextCommandThefeedPostUnlockTu;
pub use crate::natives::client::end_text_command_thefeed_post_unlock_tu_with_color as EndTextCommandThefeedPostUnlockTuWithColor;
pub use crate::natives::client::end_text_command_thefeed_post_versus_tu as EndTextCommandThefeedPostVersusTu;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_override_button_text as EndTextCommandTimer;
pub use crate::natives::client::end_text_command_unparsed_scaleform_string as EndTextCommandUnparsedScaleformString;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_scaleform_string as EndTextComponent;
pub use crate::natives::client::ensure_entity_state_bag as EnsureEntityStateBag;
pub use crate::natives::client::enter_cursor_mode as EnterCursorMode;
#[doc(hidden)]
pub use crate::natives::client::update_lights_on_entity as EntityDescriptionText;
pub use crate::natives::client::execute_command as ExecuteCommand;
#[doc(hidden)]
pub use crate::natives::client::extend_world_boundary_for_player as ExpandWorldLimits;
pub use crate::natives::client::experimental_load_clone_create as ExperimentalLoadCloneCreate;
pub use crate::natives::client::experimental_load_clone_sync as ExperimentalLoadCloneSync;
pub use crate::natives::client::experimental_save_clone_create as ExperimentalSaveCloneCreate;
pub use crate::natives::client::experimental_save_clone_sync as ExperimentalSaveCloneSync;
pub use crate::natives::client::explode_ped_head as ExplodePedHead;
pub use crate::natives::client::explode_projectiles as ExplodeProjectiles;
pub use crate::natives::client::explode_vehicle as ExplodeVehicle;
pub use crate::natives::client::explode_vehicle_in_cutscene as ExplodeVehicleInCutscene;
pub use crate::natives::client::extend_world_boundary_for_player as ExtendWorldBoundaryForPlayer;
pub use crate::natives::client::facebook_do_unk_check as FacebookDoUnkCheck;
pub use crate::natives::client::facebook_is_available as FacebookIsAvailable;
pub use crate::natives::client::facebook_is_sending_data as FacebookIsSendingData;
pub use crate::natives::client::facebook_set_create_character_complete as FacebookSetCreateCharacterComplete;
pub use crate::natives::client::facebook_set_heist_complete as FacebookSetHeistComplete;
pub use crate::natives::client::facebook_set_milestone_complete as FacebookSetMilestoneComplete;
pub use crate::natives::client::fade_decals_in_range as FadeDecalsInRange;
pub use crate::natives::client::fade_out_local_player as FadeOutLocalPlayer;
pub use crate::natives::client::fade_up_ped_light as FadeUpPedLight;
pub use crate::natives::client::fillout_pm_player_list as FilloutPmPlayerList;
pub use crate::natives::client::fillout_pm_player_list_with_names as FilloutPmPlayerListWithNames;
pub use crate::natives::client::finalize_head_blend as FinalizeHeadBlend;
pub use crate::natives::client::find_anim_event_phase as FindAnimEventPhase;
pub use crate::natives::client::find_first_object as FindFirstObject;
pub use crate::natives::client::find_first_ped as FindFirstPed;
pub use crate::natives::client::find_first_pickup as FindFirstPickup;
pub use crate::natives::client::find_first_vehicle as FindFirstVehicle;
pub use crate::natives::client::find_kvp as FindKvp;
pub use crate::natives::client::find_next_object as FindNextObject;
pub use crate::natives::client::find_next_ped as FindNextPed;
pub use crate::natives::client::find_next_pickup as FindNextPickup;
pub use crate::natives::client::find_next_vehicle as FindNextVehicle;
pub use crate::natives::client::find_radio_station_index as FindRadioStationIndex;
pub use crate::natives::client::find_random_point_in_space as FindRandomPointInSpace;
pub use crate::natives::client::find_spawn_point_in_direction as FindSpawnPointInDirection;
pub use crate::natives::client::find_vehicle_carrying_this_entity as FindVehicleCarryingThisEntity;
pub use crate::natives::client::fire_air_defense_weapon as FireAirDefenseWeapon;
pub use crate::natives::client::fix_object_fragment as FixObjectFragment;
pub use crate::natives::client::fix_vehicle_window as FixVehicleWindow;
pub use crate::natives::client::flag_player_context_in_tournament as FlagPlayerContextInTournament;
pub use crate::natives::client::flash_ability_bar as FlashAbilityBar;
pub use crate::natives::client::flash_minimap_display as FlashMinimapDisplay;
pub use crate::natives::client::flash_minimap_display_with_color as FlashMinimapDisplayWithColor;
pub use crate::natives::client::flash_wanted_display as FlashWantedDisplay;
pub use crate::natives::client::floor as Floor;
#[doc(hidden)]
pub use crate::natives::client::distant_cop_car_sirens as ForceAmbientSiren;
pub use crate::natives::client::force_cinematic_rendering_this_update as ForceCinematicRenderingThisUpdate;
pub use crate::natives::client::force_cleanup as ForceCleanup;
pub use crate::natives::client::force_cleanup_for_all_threads_with_this_name as ForceCleanupForAllThreadsWithThisName;
pub use crate::natives::client::force_cleanup_for_thread_with_this_id as ForceCleanupForThreadWithThisId;
pub use crate::natives::client::force_close_reportugc_menu as ForceCloseReportugcMenu;
pub use crate::natives::client::force_close_text_input_box as ForceCloseTextInputBox;
pub use crate::natives::client::force_entity_ai_and_animation_update as ForceEntityAiAndAnimationUpdate;
pub use crate::natives::client::force_game_state_playing as ForceGameStatePlaying;
pub use crate::natives::client::force_lightning_flash as ForceLightningFlash;
pub use crate::natives::client::force_music_track_list as ForceMusicTrackList;
pub use crate::natives::client::force_ped_ai_and_animation_update as ForcePedAiAndAnimationUpdate;
pub use crate::natives::client::force_ped_motion_state as ForcePedMotionState;
pub use crate::natives::client::force_ped_panic_walla as ForcePedPanicWalla;
pub use crate::natives::client::force_ped_to_open_parachute as ForcePedToOpenParachute;
pub use crate::natives::client::force_pickup_regenerate as ForcePickupRegenerate;
pub use crate::natives::client::force_playback_recorded_vehicle_update as ForcePlaybackRecordedVehicleUpdate;
#[doc(hidden)]
pub use crate::natives::client::force_music_track_list as ForceRadioTrackListPosition;
pub use crate::natives::client::force_render_in_game_ui as ForceRenderInGameUi;
pub use crate::natives::client::force_room_for_entity as ForceRoomForEntity;
pub use crate::natives::client::force_room_for_game_viewport as ForceRoomForGameViewport;
pub use crate::natives::client::force_snow_pass as ForceSnowPass;
#[doc(hidden)]
pub use crate::natives::client::quit_game as ForceSocialClubUpdate;
pub use crate::natives::client::force_sonar_blips_this_frame as ForceSonarBlipsThisFrame;
pub use crate::natives::client::force_submarine_neurtal_buoyancy as ForceSubmarineNeurtalBuoyancy;
pub use crate::natives::client::force_submarine_surface_mode as ForceSubmarineSurfaceMode;
pub use crate::natives::client::force_use_audio_game_object as ForceUseAudioGameObject;
#[doc(hidden)]
pub use crate::natives::client::force_use_audio_game_object as ForceVehicleEngineAudio;
pub use crate::natives::client::force_vehicle_engine_synth as ForceVehicleEngineSynth;
#[doc(hidden)]
pub use crate::natives::client::streamvol_create_sphere as FormatFocusHeading;
pub use crate::natives::client::format_stack_trace as FormatStackTrace;
#[doc(hidden)]
pub use crate::natives::client::get_time_as_string as FormatTime;
pub use crate::natives::client::free_memory_for_high_quality_photo as FreeMemoryForHighQualityPhoto;
pub use crate::natives::client::free_memory_for_low_quality_photo as FreeMemoryForLowQualityPhoto;
pub use crate::natives::client::free_memory_for_mission_creator_photo as FreeMemoryForMissionCreatorPhoto;
pub use crate::natives::client::freeze_entity_position as FreezeEntityPosition;
pub use crate::natives::client::freeze_microphone as FreezeMicrophone;
pub use crate::natives::client::freeze_ped_camera_rotation as FreezePedCameraRotation;
pub use crate::natives::client::freeze_radio_station as FreezeRadioStation;
pub use crate::natives::client::fully_charge_nitrous as FullyChargeNitrous;
pub use crate::natives::client::generate_directions_to_coord as GenerateDirectionsToCoord;
pub use crate::natives::client::get_achievement_progress as GetAchievementProgress;
#[doc(hidden)]
pub use crate::natives::client::get_achievement_progress as GetAchievementProgression;
pub use crate::natives::client::get_active_players as GetActivePlayers;
#[doc(hidden)]
pub use crate::natives::client::get_actual_screen_resolution as GetActiveScreenResolution;
pub use crate::natives::client::get_active_vehicle_mission_type as GetActiveVehicleMissionType;
#[doc(hidden)]
pub use crate::natives::client::get_current_webpage_id as GetActiveWebsiteId;
pub use crate::natives::client::get_actual_screen_resolution as GetActualScreenResolution;
pub use crate::natives::client::get_ai_blip as GetAiBlip;
pub use crate::natives::client::get_ai_blip_2 as GetAiBlip_2;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_bomb_count as GetAircraftBombCount;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_countermeasure_count as GetAircraftCountermeasureCount;
pub use crate::natives::client::get_all_ropes as GetAllRopes;
pub use crate::natives::client::get_all_track_junctions as GetAllTrackJunctions;
pub use crate::natives::client::get_all_vehicle_models as GetAllVehicleModels;
pub use crate::natives::client::get_all_vehicles as GetAllVehicles;
pub use crate::natives::client::get_allocated_stack_size as GetAllocatedStackSize;
pub use crate::natives::client::get_allow_movement_while_zoomed as GetAllowMovementWhileZoomed;
pub use crate::natives::client::get_ambient_ped_range_multiplier as GetAmbientPedRangeMultiplier;
pub use crate::natives::client::get_ambient_vehicle_range_multiplier as GetAmbientVehicleRangeMultiplier;
pub use crate::natives::client::get_ambient_voice_name_hash as GetAmbientVoiceNameHash;
pub use crate::natives::client::get_ammo_in_clip as GetAmmoInClip;
pub use crate::natives::client::get_ammo_in_ped_weapon as GetAmmoInPedWeapon;
pub use crate::natives::client::get_ammo_in_vehicle_weapon_clip as GetAmmoInVehicleWeaponClip;
pub use crate::natives::client::get_angle_between_2d_vectors as GetAngleBetween_2dVectors;
pub use crate::natives::client::get_anim_duration as GetAnimDuration;
pub use crate::natives::client::get_anim_initial_offset_position as GetAnimInitialOffsetPosition;
pub use crate::natives::client::get_anim_initial_offset_rotation as GetAnimInitialOffsetRotation;
#[doc(hidden)]
pub use crate::natives::client::are_bomb_bay_doors_open as GetAreBombBayDoorsOpen;
pub use crate::natives::client::get_are_camera_controls_disabled as GetAreCameraControlsDisabled;
pub use crate::natives::client::get_aspect_ratio as GetAspectRatio;
pub use crate::natives::client::get_audible_music_track_text_id as GetAudibleMusicTrackTextId;
pub use crate::natives::client::get_base_element_metadata as GetBaseElementMetadata;
pub use crate::natives::client::get_benchmark_iterations_from_command_line as GetBenchmarkIterationsFromCommandLine;
pub use crate::natives::client::get_benchmark_pass_from_command_line as GetBenchmarkPassFromCommandLine;
pub use crate::natives::client::get_benchmark_time as GetBenchmarkTime;
pub use crate::natives::client::get_best_ped_weapon as GetBestPedWeapon;
pub use crate::natives::client::get_bink_movie_time as GetBinkMovieTime;
pub use crate::natives::client::get_bits_in_range as GetBitsInRange;
pub use crate::natives::client::get_blip_alpha as GetBlipAlpha;
pub use crate::natives::client::get_blip_colour as GetBlipColour;
pub use crate::natives::client::get_blip_coords as GetBlipCoords;
pub use crate::natives::client::get_blip_from_entity as GetBlipFromEntity;
pub use crate::natives::client::get_blip_hud_colour as GetBlipHudColour;
pub use crate::natives::client::get_blip_info_id_coord as GetBlipInfoIdCoord;
pub use crate::natives::client::get_blip_info_id_display as GetBlipInfoIdDisplay;
pub use crate::natives::client::get_blip_info_id_entity_index as GetBlipInfoIdEntityIndex;
#[doc(hidden)]
pub use crate::natives::client::get_waypoint_blip_enum_id as GetBlipInfoIdIterator;
pub use crate::natives::client::get_blip_info_id_pickup_index as GetBlipInfoIdPickupIndex;
pub use crate::natives::client::get_blip_info_id_type as GetBlipInfoIdType;
pub use crate::natives::client::get_blip_rotation as GetBlipRotation;
pub use crate::natives::client::get_blip_sprite as GetBlipSprite;
#[doc(hidden)]
pub use crate::natives::client::can_anchor_boat_here as GetBoatAnchor;
pub use crate::natives::client::get_boat_boom_position_ratio as GetBoatBoomPositionRatio;
pub use crate::natives::client::get_boat_boom_position_ratio_2 as GetBoatBoomPositionRatio_2;
pub use crate::natives::client::get_boat_boom_position_ratio_3 as GetBoatBoomPositionRatio_3;
pub use crate::natives::client::get_boat_vehicle_model_agility as GetBoatVehicleModelAgility;
#[doc(hidden)]
pub use crate::natives::client::loadingscreen_set_load_freemode as GetBroadcastFinshedLosSound;
pub use crate::natives::client::get_calming_quad_at_coords as GetCalmingQuadAtCoords;
pub use crate::natives::client::get_calming_quad_bounds as GetCalmingQuadBounds;
pub use crate::natives::client::get_calming_quad_count as GetCalmingQuadCount;
pub use crate::natives::client::get_calming_quad_dampening as GetCalmingQuadDampening;
pub use crate::natives::client::get_cam_active_view_mode_context as GetCamActiveViewModeContext;
pub use crate::natives::client::get_cam_anim_current_phase as GetCamAnimCurrentPhase;
pub use crate::natives::client::get_cam_coord as GetCamCoord;
pub use crate::natives::client::get_cam_dof_strength as GetCamDofStrength;
pub use crate::natives::client::get_cam_far_clip as GetCamFarClip;
pub use crate::natives::client::get_cam_far_dof as GetCamFarDof;
pub use crate::natives::client::get_cam_fov as GetCamFov;
pub use crate::natives::client::get_cam_matrix as GetCamMatrix;
pub use crate::natives::client::get_cam_near_clip as GetCamNearClip;
pub use crate::natives::client::get_cam_near_dof as GetCamNearDof;
pub use crate::natives::client::get_cam_rot as GetCamRot;
pub use crate::natives::client::get_cam_spline_node_index as GetCamSplineNodeIndex;
pub use crate::natives::client::get_cam_spline_node_phase as GetCamSplineNodePhase;
pub use crate::natives::client::get_cam_spline_phase as GetCamSplinePhase;
pub use crate::natives::client::get_cam_view_mode_for_context as GetCamViewModeForContext;
pub use crate::natives::client::get_can_vehicle_jump as GetCanVehicleJump;
pub use crate::natives::client::get_cargobob_hook_position as GetCargobobHookPosition;
pub use crate::natives::client::get_cause_of_most_recent_force_cleanup as GetCauseOfMostRecentForceCleanup;
pub use crate::natives::client::get_cgoffset as GetCgoffset;
pub use crate::natives::client::get_clip_set_for_scripted_gun_task as GetClipSetForScriptedGunTask;
pub use crate::natives::client::get_clock_day_of_month as GetClockDayOfMonth;
pub use crate::natives::client::get_clock_day_of_week as GetClockDayOfWeek;
pub use crate::natives::client::get_clock_hours as GetClockHours;
pub use crate::natives::client::get_clock_minutes as GetClockMinutes;
pub use crate::natives::client::get_clock_month as GetClockMonth;
pub use crate::natives::client::get_clock_seconds as GetClockSeconds;
pub use crate::natives::client::get_clock_year as GetClockYear;
pub use crate::natives::client::get_closest_blip_of_type as GetClosestBlipOfType;
pub use crate::natives::client::get_closest_fire_pos as GetClosestFirePos;
pub use crate::natives::client::get_closest_major_vehicle_node as GetClosestMajorVehicleNode;
pub use crate::natives::client::get_closest_object_of_type as GetClosestObjectOfType;
pub use crate::natives::client::get_closest_ped as GetClosestPed;
pub use crate::natives::client::get_closest_road as GetClosestRoad;
pub use crate::natives::client::get_closest_track_nodes as GetClosestTrackNodes;
pub use crate::natives::client::get_closest_vehicle as GetClosestVehicle;
pub use crate::natives::client::get_closest_vehicle_node as GetClosestVehicleNode;
pub use crate::natives::client::get_closest_vehicle_node_with_heading as GetClosestVehicleNodeWithHeading;
pub use crate::natives::client::get_cloud_hat_opacity as GetCloudHatOpacity;
pub use crate::natives::client::get_cloud_time_as_int as GetCloudTimeAsInt;
pub use crate::natives::client::get_cloud_time_as_string as GetCloudTimeAsString;
pub use crate::natives::client::get_collision_normal_of_last_hit_for_entity as GetCollisionNormalOfLastHitForEntity;
pub use crate::natives::client::get_colshape_circle_data as GetColshapeCircleData;
pub use crate::natives::client::get_colshape_cuboid_data as GetColshapeCuboidData;
pub use crate::natives::client::get_colshape_cylinder_data as GetColshapeCylinderData;
pub use crate::natives::client::get_colshape_polygon_data as GetColshapePolygonData;
pub use crate::natives::client::get_colshape_rectangle_data as GetColshapeRectangleData;
pub use crate::natives::client::get_colshape_sphere_data as GetColshapeSphereData;
pub use crate::natives::client::get_combat_float as GetCombatFloat;
pub use crate::natives::client::get_commerce_item_cat as GetCommerceItemCat;
pub use crate::natives::client::get_commerce_item_id as GetCommerceItemId;
pub use crate::natives::client::get_commerce_item_name as GetCommerceItemName;
pub use crate::natives::client::get_commerce_item_num_cats as GetCommerceItemNumCats;
pub use crate::natives::client::get_commerce_item_texturename as GetCommerceItemTexturename;
pub use crate::natives::client::get_commerce_product_price as GetCommerceProductPrice;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_category as GetContentCategory;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_description_hash as GetContentDescriptionHash;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_file_version as GetContentFileVersion;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_id as GetContentId;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_user_id as GetContentUserId;
pub use crate::natives::client::get_control_group_instructional_button as GetControlGroupInstructionalButton;
pub use crate::natives::client::get_control_instructional_button as GetControlInstructionalButton;
pub use crate::natives::client::get_control_normal as GetControlNormal;
pub use crate::natives::client::get_control_unbound_normal as GetControlUnboundNormal;
pub use crate::natives::client::get_control_value as GetControlValue;
pub use crate::natives::client::get_convar as GetConvar;
pub use crate::natives::client::get_convar_bool as GetConvarBool;
pub use crate::natives::client::get_convar_float as GetConvarFloat;
pub use crate::natives::client::get_convar_int as GetConvarInt;
pub use crate::natives::client::get_convertible_roof_state as GetConvertibleRoofState;
pub use crate::natives::client::get_coords_and_rotation_of_closest_object_of_type as GetCoordsAndRotationOfClosestObjectOfType;
pub use crate::natives::client::get_coords_of_projectile_type_in_area as GetCoordsOfProjectileTypeInArea;
pub use crate::natives::client::get_coords_of_projectile_type_within_distance as GetCoordsOfProjectileTypeWithinDistance;
#[doc(hidden)]
pub use crate::natives::client::get_current_frontend_menu_version as GetCurrentFrontendMenu;
pub use crate::natives::client::get_current_frontend_menu_version as GetCurrentFrontendMenuVersion;
pub use crate::natives::client::get_current_game_name as GetCurrentGameName;
#[doc(hidden)]
pub use crate::natives::client::get_deep_ocean_scaler as GetCurrentIntensity;
pub use crate::natives::client::get_current_language as GetCurrentLanguage;
#[doc(hidden)]
pub use crate::natives::client::get_current_language as GetCurrentLanguageId;
#[doc(hidden)]
pub use crate::natives::client::thefeed_get_first_visible_delete_remaining as GetCurrentNotification;
pub use crate::natives::client::get_current_number_of_cloud_photos as GetCurrentNumberOfCloudPhotos;
#[doc(hidden)]
pub use crate::natives::client::get_current_number_of_cloud_photos as GetCurrentNumberOfPhotos;
pub use crate::natives::client::get_current_ped_vehicle_weapon as GetCurrentPedVehicleWeapon;
pub use crate::natives::client::get_current_ped_weapon as GetCurrentPedWeapon;
pub use crate::natives::client::get_current_ped_weapon_entity_index as GetCurrentPedWeaponEntityIndex;
pub use crate::natives::client::get_current_playback_for_vehicle as GetCurrentPlaybackForVehicle;
#[doc(hidden)]
pub use crate::natives::client::get_current_radio_track_playback_time as GetCurrentRadioStationHash;
#[doc(hidden)]
pub use crate::natives::client::get_current_track_sound_name as GetCurrentRadioTrackName;
pub use crate::natives::client::get_current_radio_track_playback_time as GetCurrentRadioTrackPlaybackTime;
pub use crate::natives::client::get_current_resource_name as GetCurrentResourceName;
pub use crate::natives::client::get_current_scripted_conversation_line as GetCurrentScriptedConversationLine;
pub use crate::natives::client::get_current_server_endpoint as GetCurrentServerEndpoint;
pub use crate::natives::client::get_current_track_sound_name as GetCurrentTrackSoundName;
pub use crate::natives::client::get_current_webpage_id as GetCurrentWebpageId;
pub use crate::natives::client::get_current_website_id as GetCurrentWebsiteId;
pub use crate::natives::client::get_cut_file_num_sections as GetCutFileNumSections;
pub use crate::natives::client::get_cutscene_end_time as GetCutsceneEndTime;
pub use crate::natives::client::get_cutscene_play_time as GetCutscenePlayTime;
pub use crate::natives::client::get_cutscene_section_playing as GetCutsceneSectionPlaying;
pub use crate::natives::client::get_cutscene_time as GetCutsceneTime;
pub use crate::natives::client::get_cutscene_total_duration as GetCutsceneTotalDuration;
pub use crate::natives::client::get_damping as GetDamping;
#[doc(hidden)]
pub use crate::natives::client::convert_posix_time as GetDateAndTimeFromUnixEpoch;
pub use crate::natives::client::get_dead_ped_pickup_coords as GetDeadPedPickupCoords;
pub use crate::natives::client::get_debug_camera as GetDebugCamera;
pub use crate::natives::client::get_decal_wash_level as GetDecalWashLevel;
pub use crate::natives::client::get_deep_ocean_scaler as GetDeepOceanScaler;
pub use crate::natives::client::get_default_script_rendertarget_render_id as GetDefaultScriptRendertargetRenderId;
#[doc(hidden)]
pub use crate::natives::client::get_rayfire_map_object as GetDesObject;
#[doc(hidden)]
pub use crate::natives::client::get_rayfire_map_object_anim_phase as GetDesObjectAnimProgress;
#[doc(hidden)]
pub use crate::natives::client::get_state_of_rayfire_map_object as GetDesObjectState;
pub use crate::natives::client::get_disabled_control_normal as GetDisabledControlNormal;
pub use crate::natives::client::get_disabled_control_unbound_normal as GetDisabledControlUnboundNormal;
pub use crate::natives::client::get_display_name_from_vehicle_model as GetDisplayNameFromVehicleModel;
pub use crate::natives::client::get_distance_between_coords as GetDistanceBetweenCoords;
pub use crate::natives::client::get_dlc_vehicle_data as GetDlcVehicleData;
pub use crate::natives::client::get_dlc_vehicle_flags as GetDlcVehicleFlags;
pub use crate::natives::client::get_dlc_vehicle_mod_lock_hash as GetDlcVehicleModLockHash;
pub use crate::natives::client::get_dlc_vehicle_model as GetDlcVehicleModel;
pub use crate::natives::client::get_dlc_weapon_component_data as GetDlcWeaponComponentData;
pub use crate::natives::client::get_dlc_weapon_component_data_sp as GetDlcWeaponComponentDataSp;
pub use crate::natives::client::get_dlc_weapon_data as GetDlcWeaponData;
pub use crate::natives::client::get_dlc_weapon_data_sp as GetDlcWeaponDataSp;
pub use crate::natives::client::get_does_vehicle_have_tombstone as GetDoesVehicleHaveTombstone;
pub use crate::natives::client::get_drift_tyres_enabled as GetDriftTyresEnabled;
pub use crate::natives::client::get_dui_handle as GetDuiHandle;
pub use crate::natives::client::get_entities_in_radius as GetEntitiesInRadius;
pub use crate::natives::client::get_entity_address as GetEntityAddress;
pub use crate::natives::client::get_entity_alpha as GetEntityAlpha;
pub use crate::natives::client::get_entity_anim_current_time as GetEntityAnimCurrentTime;
pub use crate::natives::client::get_entity_anim_total_time as GetEntityAnimTotalTime;
pub use crate::natives::client::get_entity_archetype_name as GetEntityArchetypeName;
pub use crate::natives::client::get_entity_attached_to as GetEntityAttachedTo;
pub use crate::natives::client::get_entity_attached_to_cargobob as GetEntityAttachedToCargobob;
pub use crate::natives::client::get_entity_attached_to_tow_truck as GetEntityAttachedToTowTruck;
pub use crate::natives::client::get_entity_bone_count as GetEntityBoneCount;
pub use crate::natives::client::get_entity_bone_index_by_name as GetEntityBoneIndexByName;
pub use crate::natives::client::get_entity_bone_position_2 as GetEntityBonePosition_2;
pub use crate::natives::client::get_entity_bone_rotation as GetEntityBoneRotation;
pub use crate::natives::client::get_entity_bone_rotation_local as GetEntityBoneRotationLocal;
pub use crate::natives::client::get_entity_can_be_damaged as GetEntityCanBeDamaged;
pub use crate::natives::client::get_entity_collision_disabled as GetEntityCollisionDisabled;
#[doc(hidden)]
pub use crate::natives::client::get_entity_collision_disabled as GetEntityCollisonDisabled;
pub use crate::natives::client::get_entity_coords as GetEntityCoords;
pub use crate::natives::client::get_entity_forward_vector as GetEntityForwardVector;
pub use crate::natives::client::get_entity_forward_x as GetEntityForwardX;
pub use crate::natives::client::get_entity_forward_y as GetEntityForwardY;
pub use crate::natives::client::get_entity_from_state_bag_name as GetEntityFromStateBagName;
pub use crate::natives::client::get_entity_heading as GetEntityHeading;
pub use crate::natives::client::get_entity_heading_from_eulers as GetEntityHeadingFromEulers;
pub use crate::natives::client::get_entity_health as GetEntityHealth;
pub use crate::natives::client::get_entity_height as GetEntityHeight;
pub use crate::natives::client::get_entity_height_above_ground as GetEntityHeightAboveGround;
pub use crate::natives::client::get_entity_index_from_mapdata as GetEntityIndexFromMapdata;
pub use crate::natives::client::get_entity_index_of_cutscene_entity as GetEntityIndexOfCutsceneEntity;
pub use crate::natives::client::get_entity_index_of_registered_entity as GetEntityIndexOfRegisteredEntity;
pub use crate::natives::client::get_entity_inside_explosion_area as GetEntityInsideExplosionArea;
pub use crate::natives::client::get_entity_inside_explosion_sphere as GetEntityInsideExplosionSphere;
pub use crate::natives::client::get_entity_lod_dist as GetEntityLodDist;
pub use crate::natives::client::get_entity_mapdata_owner as GetEntityMapdataOwner;
pub use crate::natives::client::get_entity_matrix as GetEntityMatrix;
pub use crate::natives::client::get_entity_max_health as GetEntityMaxHealth;
pub use crate::natives::client::get_entity_model as GetEntityModel;
#[doc(hidden)]
pub use crate::natives::client::get_entity_heading_from_eulers as GetEntityPhysicsHeading;
pub use crate::natives::client::get_entity_pickup as GetEntityPickup;
pub use crate::natives::client::get_entity_pitch as GetEntityPitch;
pub use crate::natives::client::get_entity_player_is_free_aiming_at as GetEntityPlayerIsFreeAimingAt;
pub use crate::natives::client::get_entity_population_type as GetEntityPopulationType;
pub use crate::natives::client::get_entity_proofs as GetEntityProofs;
pub use crate::natives::client::get_entity_quaternion as GetEntityQuaternion;
pub use crate::natives::client::get_entity_roll as GetEntityRoll;
pub use crate::natives::client::get_entity_rotation as GetEntityRotation;
pub use crate::natives::client::get_entity_rotation_velocity as GetEntityRotationVelocity;
pub use crate::natives::client::get_entity_script as GetEntityScript;
pub use crate::natives::client::get_entity_speed as GetEntitySpeed;
pub use crate::natives::client::get_entity_speed_vector as GetEntitySpeedVector;
pub use crate::natives::client::get_entity_submerged_level as GetEntitySubmergedLevel;
pub use crate::natives::client::get_entity_type as GetEntityType;
pub use crate::natives::client::get_entity_upright_value as GetEntityUprightValue;
pub use crate::natives::client::get_entity_velocity as GetEntityVelocity;
pub use crate::natives::client::get_entry_position_of_door as GetEntryPositionOfDoor;
pub use crate::natives::client::get_event_at_index as GetEventAtIndex;
pub use crate::natives::client::get_event_data as GetEventData;
pub use crate::natives::client::get_event_exists as GetEventExists;
pub use crate::natives::client::get_external_kvp_float as GetExternalKvpFloat;
pub use crate::natives::client::get_external_kvp_int as GetExternalKvpInt;
pub use crate::natives::client::get_external_kvp_string as GetExternalKvpString;
pub use crate::natives::client::get_extra_content_pack_has_been_installed as GetExtraContentPackHasBeenInstalled;
pub use crate::natives::client::get_extra_timecycle_modifier_index as GetExtraTimecycleModifierIndex;
pub use crate::natives::client::get_fake_wanted_level as GetFakeWantedLevel;
pub use crate::natives::client::get_fall_damage_land_on_foot_multiplier as GetFallDamageLandOnFootMultiplier;
pub use crate::natives::client::get_fall_damage_multiplier as GetFallDamageMultiplier;
pub use crate::natives::client::get_filename_for_audio_conversation as GetFilenameForAudioConversation;
pub use crate::natives::client::get_final_rendered_cam_coord as GetFinalRenderedCamCoord;
pub use crate::natives::client::get_final_rendered_cam_far_clip as GetFinalRenderedCamFarClip;
pub use crate::natives::client::get_final_rendered_cam_far_dof as GetFinalRenderedCamFarDof;
pub use crate::natives::client::get_final_rendered_cam_fov as GetFinalRenderedCamFov;
pub use crate::natives::client::get_final_rendered_cam_motion_blur_strength as GetFinalRenderedCamMotionBlurStrength;
pub use crate::natives::client::get_final_rendered_cam_near_clip as GetFinalRenderedCamNearClip;
pub use crate::natives::client::get_final_rendered_cam_near_dof as GetFinalRenderedCamNearDof;
pub use crate::natives::client::get_final_rendered_cam_rot as GetFinalRenderedCamRot;
pub use crate::natives::client::get_final_rendered_in_when_friendly_fov as GetFinalRenderedInWhenFriendlyFov;
pub use crate::natives::client::get_final_rendered_in_when_friendly_rot as GetFinalRenderedInWhenFriendlyRot;
pub use crate::natives::client::get_first_blip_info_id as GetFirstBlipInfoId;
#[doc(hidden)]
pub use crate::natives::client::get_ped_head_blend_first_index as GetFirstParentIdForPedType;
pub use crate::natives::client::get_first_person_aim_cam_zoom_factor as GetFirstPersonAimCamZoomFactor;
pub use crate::natives::client::get_focus_ped_on_screen as GetFocusPedOnScreen;
pub use crate::natives::client::get_follow_ped_cam_view_mode as GetFollowPedCamViewMode;
pub use crate::natives::client::get_follow_ped_cam_zoom_level as GetFollowPedCamZoomLevel;
pub use crate::natives::client::get_follow_vehicle_cam_view_mode as GetFollowVehicleCamViewMode;
pub use crate::natives::client::get_follow_vehicle_cam_zoom_level as GetFollowVehicleCamZoomLevel;
pub use crate::natives::client::get_forced_component as GetForcedComponent;
pub use crate::natives::client::get_forced_prop as GetForcedProp;
pub use crate::natives::client::get_frame_count as GetFrameCount;
pub use crate::natives::client::get_frame_time as GetFrameTime;
#[doc(hidden)]
pub use crate::natives::client::get_number_of_free_stacks_of_this_size as GetFreeStackSlotsCount;
pub use crate::natives::client::get_fuel_consumption_rate_multiplier as GetFuelConsumptionRateMultiplier;
pub use crate::natives::client::get_fuel_consumption_state as GetFuelConsumptionState;
pub use crate::natives::client::get_game_build_number as GetGameBuildNumber;
pub use crate::natives::client::get_game_name as GetGameName;
pub use crate::natives::client::get_game_pool as GetGamePool;
pub use crate::natives::client::get_game_timer as GetGameTimer;
#[doc(hidden)]
pub use crate::natives::client::get_online_version as GetGameVersion;
pub use crate::natives::client::get_gameplay_cam_coord as GetGameplayCamCoord;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_cam_coord as GetGameplayCamCoords;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_cam_far_clip as GetGameplayCamFarClip;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_cam_motion_blur_strength as GetGameplayCamFarClip_2;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_cam_far_dof as GetGameplayCamFarDof;
pub use crate::natives::client::get_gameplay_cam_fov as GetGameplayCamFov;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_cam_near_clip as GetGameplayCamNearClip;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_cam_near_dof as GetGameplayCamNearDof;
pub use crate::natives::client::get_gameplay_cam_relative_heading as GetGameplayCamRelativeHeading;
pub use crate::natives::client::get_gameplay_cam_relative_pitch as GetGameplayCamRelativePitch;
pub use crate::natives::client::get_gameplay_cam_rot as GetGameplayCamRot;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_cam_rot as GetGameplayCamRot_2;
#[doc(hidden)]
pub use crate::natives::client::get_first_person_aim_cam_zoom_factor as GetGameplayCamZoom;
pub use crate::natives::client::get_global_actionscript_flag as GetGlobalActionscriptFlag;
pub use crate::natives::client::get_global_char_buffer as GetGlobalCharBuffer;
pub use crate::natives::client::get_global_passenger_mass_multiplier as GetGlobalPassengerMassMultiplier;
pub use crate::natives::client::get_global_water_type as GetGlobalWaterType;
pub use crate::natives::client::get_gps_blip_route_found as GetGpsBlipRouteFound;
pub use crate::natives::client::get_gps_blip_route_length as GetGpsBlipRouteLength;
#[doc(hidden)]
pub use crate::natives::client::get_pos_along_gps_type_route as GetGpsWaypointRouteEnd;
pub use crate::natives::client::get_ground_z_and_normal_for_3d_coord as GetGroundZAndNormalFor_3dCoord;
#[doc(hidden)]
pub use crate::natives::client::get_ground_z_and_normal_for_3d_coord as GetGroundZCoordWithOffsets;
pub use crate::natives::client::get_ground_z_excluding_objects_for_3d_coord as GetGroundZExcludingObjectsFor_3dCoord;
pub use crate::natives::client::get_ground_z_for_3d_coord as GetGroundZFor_3dCoord;
#[doc(hidden)]
pub use crate::natives::client::get_ground_z_excluding_objects_for_3d_coord as GetGroundZFor_3dCoord_2;
pub use crate::natives::client::get_group_size as GetGroupSize;
#[doc(hidden)]
pub use crate::natives::client::get_ped_hair_rgb_color as GetHairRgbColor;
#[doc(hidden)]
pub use crate::natives::client::get_has_retractable_wheels as GetHasLowerableWheels;
pub use crate::natives::client::get_has_object_frag_inst as GetHasObjectFragInst;
pub use crate::natives::client::get_has_retractable_wheels as GetHasRetractableWheels;
pub use crate::natives::client::get_has_rocket_boost as GetHasRocketBoost;
pub use crate::natives::client::get_hash_key as GetHashKey;
pub use crate::natives::client::get_hash_name_for_component as GetHashNameForComponent;
pub use crate::natives::client::get_hash_name_for_prop as GetHashNameForProp;
pub use crate::natives::client::get_hash_of_map_area_at_coords as GetHashOfMapAreaAtCoords;
pub use crate::natives::client::get_hash_of_this_script_name as GetHashOfThisScriptName;
pub use crate::natives::client::get_heading_from_vector_2d as GetHeadingFromVector_2d;
pub use crate::natives::client::get_heightmap_bottom_z_for_area as GetHeightmapBottomZForArea;
pub use crate::natives::client::get_heightmap_bottom_z_for_position as GetHeightmapBottomZForPosition;
pub use crate::natives::client::get_heightmap_top_z_for_area as GetHeightmapTopZForArea;
pub use crate::natives::client::get_heightmap_top_z_for_position as GetHeightmapTopZForPosition;
#[doc(hidden)]
pub use crate::natives::client::get_heli_tail_boom_health as GetHeliEngineHealth;
pub use crate::natives::client::get_heli_main_rotor_health as GetHeliMainRotorHealth;
pub use crate::natives::client::get_heli_tail_boom_health as GetHeliTailBoomHealth;
pub use crate::natives::client::get_heli_tail_rotor_health as GetHeliTailRotorHealth;
pub use crate::natives::client::get_hud_colour as GetHudColour;
pub use crate::natives::client::get_hud_component_align as GetHudComponentAlign;
pub use crate::natives::client::get_hud_component_name as GetHudComponentName;
pub use crate::natives::client::get_hud_component_position as GetHudComponentPosition;
pub use crate::natives::client::get_hud_component_size as GetHudComponentSize;
pub use crate::natives::client::get_hud_screen_position_from_world_position as GetHudScreenPositionFromWorldPosition;
pub use crate::natives::client::get_hydraulic_wheel_value as GetHydraulicWheelValue;
#[doc(hidden)]
pub use crate::natives::client::script_thread_iterator_get_next_thread_id as GetIdOfNextThreadInEnumeration;
pub use crate::natives::client::get_id_of_this_thread as GetIdOfThisThread;
pub use crate::natives::client::get_ideal_player_switch_type as GetIdealPlayerSwitchType;
pub use crate::natives::client::get_index_of_current_level as GetIndexOfCurrentLevel;
pub use crate::natives::client::get_indexed_item_in_itemset as GetIndexedItemInItemset;
pub use crate::natives::client::get_instance_id as GetInstanceId;
pub use crate::natives::client::get_interior_at_coords as GetInteriorAtCoords;
pub use crate::natives::client::get_interior_at_coords_with_type as GetInteriorAtCoordsWithType;
pub use crate::natives::client::get_interior_at_coords_with_typehash as GetInteriorAtCoordsWithTypehash;
pub use crate::natives::client::get_interior_entities_extents as GetInteriorEntitiesExtents;
pub use crate::natives::client::get_interior_from_collision as GetInteriorFromCollision;
pub use crate::natives::client::get_interior_from_entity as GetInteriorFromEntity;
#[doc(hidden)]
pub use crate::natives::client::get_interior_from_primary_view as GetInteriorFromGameplayCam;
pub use crate::natives::client::get_interior_from_primary_view as GetInteriorFromPrimaryView;
pub use crate::natives::client::get_interior_group_id as GetInteriorGroupId;
pub use crate::natives::client::get_interior_heading as GetInteriorHeading;
#[doc(hidden)]
pub use crate::natives::client::get_interior_location_and_namehash as GetInteriorInfo;
pub use crate::natives::client::get_interior_location_and_namehash as GetInteriorLocationAndNamehash;
pub use crate::natives::client::get_interior_portal_corner_position as GetInteriorPortalCornerPosition;
pub use crate::natives::client::get_interior_portal_count as GetInteriorPortalCount;
pub use crate::natives::client::get_interior_portal_entity_archetype as GetInteriorPortalEntityArchetype;
pub use crate::natives::client::get_interior_portal_entity_count as GetInteriorPortalEntityCount;
pub use crate::natives::client::get_interior_portal_entity_flag as GetInteriorPortalEntityFlag;
pub use crate::natives::client::get_interior_portal_entity_position as GetInteriorPortalEntityPosition;
pub use crate::natives::client::get_interior_portal_entity_rotation as GetInteriorPortalEntityRotation;
pub use crate::natives::client::get_interior_portal_flag as GetInteriorPortalFlag;
pub use crate::natives::client::get_interior_portal_room_from as GetInteriorPortalRoomFrom;
pub use crate::natives::client::get_interior_portal_room_to as GetInteriorPortalRoomTo;
pub use crate::natives::client::get_interior_position as GetInteriorPosition;
pub use crate::natives::client::get_interior_room_count as GetInteriorRoomCount;
pub use crate::natives::client::get_interior_room_extents as GetInteriorRoomExtents;
pub use crate::natives::client::get_interior_room_flag as GetInteriorRoomFlag;
pub use crate::natives::client::get_interior_room_index_by_hash as GetInteriorRoomIndexByHash;
pub use crate::natives::client::get_interior_room_name as GetInteriorRoomName;
pub use crate::natives::client::get_interior_room_timecycle as GetInteriorRoomTimecycle;
pub use crate::natives::client::get_interior_rotation as GetInteriorRotation;
pub use crate::natives::client::get_invoking_resource as GetInvokingResource;
pub use crate::natives::client::get_is_arena_prop_physics_disabled as GetIsArenaPropPhysicsDisabled;
pub use crate::natives::client::get_is_auto_save_off as GetIsAutoSaveOff;
pub use crate::natives::client::get_is_boat_capsized as GetIsBoatCapsized;
pub use crate::natives::client::get_is_door_valid as GetIsDoorValid;
pub use crate::natives::client::get_is_hidef as GetIsHidef;
pub use crate::natives::client::get_is_left_vehicle_headlight_damaged as GetIsLeftVehicleHeadlightDamaged;
pub use crate::natives::client::get_is_loading_screen_active as GetIsLoadingScreenActive;
#[doc(hidden)]
pub use crate::natives::client::set_gameplay_hint_anim_closeup as GetIsMultiplayerBrief;
pub use crate::natives::client::get_is_ped_gadget_equipped as GetIsPedGadgetEquipped;
pub use crate::natives::client::get_is_petrol_decal_in_range as GetIsPetrolDecalInRange;
pub use crate::natives::client::get_is_player_driving_on_highway as GetIsPlayerDrivingOnHighway;
pub use crate::natives::client::get_is_player_in_animal_form as GetIsPlayerInAnimalForm;
pub use crate::natives::client::get_is_preloaded_conversation_ready as GetIsPreloadedConversationReady;
#[doc(hidden)]
pub use crate::natives::client::get_coords_of_projectile_type_in_area as GetIsProjectileTypeInArea;
pub use crate::natives::client::get_is_right_vehicle_headlight_damaged as GetIsRightVehicleHeadlightDamaged;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_node_is_switched_off as GetIsSlowRoadFlag;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_in_submarine_mode as GetIsSubmarineVehicleTransformed;
pub use crate::natives::client::get_is_task_active as GetIsTaskActive;
pub use crate::natives::client::get_is_using_alternate_driveby as GetIsUsingAlternateDriveby;
pub use crate::natives::client::get_is_vehicle_electric as GetIsVehicleElectric;
pub use crate::natives::client::get_is_vehicle_emp_disabled as GetIsVehicleEmpDisabled;
pub use crate::natives::client::get_is_vehicle_engine_running as GetIsVehicleEngineRunning;
pub use crate::natives::client::get_is_vehicle_primary_colour_custom as GetIsVehiclePrimaryColourCustom;
pub use crate::natives::client::get_is_vehicle_secondary_colour_custom as GetIsVehicleSecondaryColourCustom;
pub use crate::natives::client::get_is_vehicle_shunt_boost_active as GetIsVehicleShuntBoostActive;
pub use crate::natives::client::get_is_waypoint_recording_loaded as GetIsWaypointRecordingLoaded;
pub use crate::natives::client::get_is_wheels_lowered_state_active as GetIsWheelsLoweredStateActive;
pub use crate::natives::client::get_is_widescreen as GetIsWidescreen;
pub use crate::natives::client::get_itemset_size as GetItemsetSize;
pub use crate::natives::client::get_jack_target as GetJackTarget;
pub use crate::natives::client::get_key_for_entity_in_room as GetKeyForEntityInRoom;
pub use crate::natives::client::get_kill_fall_height as GetKillFallHeight;
#[doc(hidden)]
pub use crate::natives::client::get_filename_for_audio_conversation as GetLabelText;
pub use crate::natives::client::get_landing_gear_state as GetLandingGearState;
pub use crate::natives::client::get_last_driven_vehicle as GetLastDrivenVehicle;
#[doc(hidden)]
pub use crate::natives::client::is_using_keyboard as GetLastInputMethod;
pub use crate::natives::client::get_last_material_hit_by_entity as GetLastMaterialHitByEntity;
pub use crate::natives::client::get_last_ped_in_vehicle_seat as GetLastPedInVehicleSeat;
pub use crate::natives::client::get_last_rammed_vehicle as GetLastRammedVehicle;
pub use crate::natives::client::get_length_of_literal_string as GetLengthOfLiteralString;
pub use crate::natives::client::get_length_of_literal_string_in_bytes as GetLengthOfLiteralStringInBytes;
#[doc(hidden)]
pub use crate::natives::client::get_length_of_literal_string_in_bytes as GetLengthOfString;
pub use crate::natives::client::get_length_of_string_with_this_text_label as GetLengthOfStringWithThisTextLabel;
#[doc(hidden)]
pub use crate::natives::client::get_standard_blip_enum_id as GetLevelBlipSprite;
pub use crate::natives::client::get_line_plane_intersection as GetLinePlaneIntersection;
pub use crate::natives::client::get_livery_name as GetLiveryName;
pub use crate::natives::client::get_local_player_aim_state as GetLocalPlayerAimState;
#[doc(hidden)]
pub use crate::natives::client::get_local_player_gamepad_aim_state as GetLocalPlayerAimState_2;
pub use crate::natives::client::get_local_player_gamepad_aim_state as GetLocalPlayerGamepadAimState;
pub use crate::natives::client::get_local_time as GetLocalTime;
pub use crate::natives::client::get_lockon_distance_of_current_ped_weapon as GetLockonDistanceOfCurrentPedWeapon;
#[doc(hidden)]
pub use crate::natives::client::get_lockon_distance_of_current_ped_weapon as GetLockonRangeOfCurrentPedWeapon;
pub use crate::natives::client::get_lodscale as GetLodscale;
pub use crate::natives::client::get_main_player_blip_id as GetMainPlayerBlipId;
pub use crate::natives::client::get_make_name_from_vehicle_model as GetMakeNameFromVehicleModel;
#[doc(hidden)]
pub use crate::natives::client::get_ped_makeup_rgb_color as GetMakeupRgbColor;
pub use crate::natives::client::get_map_zoom_data_level as GetMapZoomDataLevel;
pub use crate::natives::client::get_mapdata_entity_handle as GetMapdataEntityHandle;
pub use crate::natives::client::get_mapdata_entity_matrix as GetMapdataEntityMatrix;
pub use crate::natives::client::get_mapdata_from_hash_key as GetMapdataFromHashKey;
pub use crate::natives::client::get_max_ammo as GetMaxAmmo;
pub use crate::natives::client::get_max_ammo_by_type as GetMaxAmmoByType;
pub use crate::natives::client::get_max_ammo_in_clip as GetMaxAmmoInClip;
#[doc(hidden)]
pub use crate::natives::client::get_max_ammo_by_type as GetMaxAmmo_2;
pub use crate::natives::client::get_max_num_network_objects as GetMaxNumNetworkObjects;
pub use crate::natives::client::get_max_num_network_peds as GetMaxNumNetworkPeds;
pub use crate::natives::client::get_max_num_network_pickups as GetMaxNumNetworkPickups;
pub use crate::natives::client::get_max_num_network_vehicles as GetMaxNumNetworkVehicles;
pub use crate::natives::client::get_max_range_of_current_ped_weapon as GetMaxRangeOfCurrentPedWeapon;
pub use crate::natives::client::get_max_wanted_level as GetMaxWantedLevel;
pub use crate::natives::client::get_maximum_number_of_cloud_photos as GetMaximumNumberOfCloudPhotos;
pub use crate::natives::client::get_maximum_number_of_photos as GetMaximumNumberOfPhotos;
#[doc(hidden)]
pub use crate::natives::client::get_maximum_number_of_cloud_photos as GetMaximumNumberOfPhotos_2;
pub use crate::natives::client::get_melee_target_for_ped as GetMeleeTargetForPed;
pub use crate::natives::client::get_menu_layout_changed_event_details as GetMenuLayoutChangedEventDetails;
pub use crate::natives::client::get_menu_ped_bool_stat as GetMenuPedBoolStat;
pub use crate::natives::client::get_menu_ped_float_stat as GetMenuPedFloatStat;
pub use crate::natives::client::get_menu_ped_int_stat as GetMenuPedIntStat;
pub use crate::natives::client::get_menu_ped_masked_int_stat as GetMenuPedMaskedIntStat;
pub use crate::natives::client::get_milliseconds_per_game_minute as GetMillisecondsPerGameMinute;
pub use crate::natives::client::get_minimap_fow_coordinate_is_revealed as GetMinimapFowCoordinateIsRevealed;
pub use crate::natives::client::get_minimap_fow_discovery_ratio as GetMinimapFowDiscoveryRatio;
#[doc(hidden)]
pub use crate::natives::client::get_minimap_fow_discovery_ratio as GetMinimapRevealPercentage;
pub use crate::natives::client::get_mission_flag as GetMissionFlag;
pub use crate::natives::client::get_mobile_phone_position as GetMobilePhonePosition;
pub use crate::natives::client::get_mobile_phone_render_id as GetMobilePhoneRenderId;
pub use crate::natives::client::get_mobile_phone_rotation as GetMobilePhoneRotation;
pub use crate::natives::client::get_mod_slot_name as GetModSlotName;
pub use crate::natives::client::get_mod_text_label as GetModTextLabel;
pub use crate::natives::client::get_model_dimensions as GetModelDimensions;
pub use crate::natives::client::get_mount as GetMount;
pub use crate::natives::client::get_mouse_event as GetMouseEvent;
pub use crate::natives::client::get_music_playtime as GetMusicPlaytime;
pub use crate::natives::client::get_music_vol_slider as GetMusicVolSlider;
pub use crate::natives::client::get_name_of_thread as GetNameOfThread;
pub use crate::natives::client::get_name_of_zone as GetNameOfZone;
pub use crate::natives::client::get_named_rendertarget_render_id as GetNamedRendertargetRenderId;
pub use crate::natives::client::get_navmesh_route_distance_remaining as GetNavmeshRouteDistanceRemaining;
pub use crate::natives::client::get_navmesh_route_result as GetNavmeshRouteResult;
pub use crate::natives::client::get_nearest_player_to_entity as GetNearestPlayerToEntity;
pub use crate::natives::client::get_nearest_player_to_entity_on_team as GetNearestPlayerToEntityOnTeam;
pub use crate::natives::client::get_network_id_from_sound_id as GetNetworkIdFromSoundId;
pub use crate::natives::client::get_network_time as GetNetworkTime;
pub use crate::natives::client::get_network_time_accurate as GetNetworkTimeAccurate;
pub use crate::natives::client::get_new_selected_mission_creator_blip as GetNewSelectedMissionCreatorBlip;
pub use crate::natives::client::get_next_audible_beat as GetNextAudibleBeat;
pub use crate::natives::client::get_next_blip_info_id as GetNextBlipInfoId;
pub use crate::natives::client::get_next_gps_disabled_zone_index as GetNextGpsDisabledZoneIndex;
#[doc(hidden)]
pub use crate::natives::client::get_next_weather_type_hash_name as GetNextWeatherType;
pub use crate::natives::client::get_next_weather_type_hash_name as GetNextWeatherTypeHashName;
pub use crate::natives::client::get_ngstat_bool_hash as GetNgstatBoolHash;
pub use crate::natives::client::get_ngstat_int_hash as GetNgstatIntHash;
pub use crate::natives::client::get_no_loading_screen as GetNoLoadingScreen;
pub use crate::natives::client::get_north_radar_blip as GetNorthRadarBlip;
pub use crate::natives::client::get_nth_closest_vehicle_node as GetNthClosestVehicleNode;
pub use crate::natives::client::get_nth_closest_vehicle_node_favour_direction as GetNthClosestVehicleNodeFavourDirection;
pub use crate::natives::client::get_nth_closest_vehicle_node_id as GetNthClosestVehicleNodeId;
pub use crate::natives::client::get_nth_closest_vehicle_node_id_with_heading as GetNthClosestVehicleNodeIdWithHeading;
pub use crate::natives::client::get_nth_closest_vehicle_node_with_heading as GetNthClosestVehicleNodeWithHeading;
pub use crate::natives::client::get_nui_cursor_position as GetNuiCursorPosition;
pub use crate::natives::client::get_num_commerce_items as GetNumCommerceItems;
pub use crate::natives::client::get_num_created_mission_objects as GetNumCreatedMissionObjects;
pub use crate::natives::client::get_num_created_mission_peds as GetNumCreatedMissionPeds;
pub use crate::natives::client::get_num_created_mission_vehicles as GetNumCreatedMissionVehicles;
#[doc(hidden)]
pub use crate::natives::client::get_num_tattoo_shop_dlc_items as GetNumDecorations;
pub use crate::natives::client::get_num_dispatched_units_for_player as GetNumDispatchedUnitsForPlayer;
pub use crate::natives::client::get_num_dlc_vehicles as GetNumDlcVehicles;
pub use crate::natives::client::get_num_dlc_weapon_components as GetNumDlcWeaponComponents;
pub use crate::natives::client::get_num_dlc_weapon_components_sp as GetNumDlcWeaponComponentsSp;
pub use crate::natives::client::get_num_dlc_weapons as GetNumDlcWeapons;
pub use crate::natives::client::get_num_dlc_weapons_sp as GetNumDlcWeaponsSp;
#[doc(hidden)]
pub use crate::natives::client::get_shop_ped_apparel_forced_component_count as GetNumForcedComponents;
pub use crate::natives::client::get_num_hair_colors as GetNumHairColors;
#[doc(hidden)]
pub use crate::natives::client::get_ped_head_overlay_num as GetNumHeadOverlayValues;
pub use crate::natives::client::get_num_makeup_colors as GetNumMakeupColors;
#[doc(hidden)]
pub use crate::natives::client::network_clan_get_local_memberships_count as GetNumMembershipDesc;
pub use crate::natives::client::get_num_mod_colors as GetNumModColors;
pub use crate::natives::client::get_num_mod_kits as GetNumModKits;
pub use crate::natives::client::get_num_navmeshes_existing_in_area as GetNumNavmeshesExistingInArea;
#[doc(hidden)]
pub use crate::natives::client::get_ped_head_blend_num_heads as GetNumParentPedsOfType;
#[doc(hidden)]
pub use crate::natives::client::setup_shop_ped_apparel_query_tu as GetNumPropsFromOutfit;
pub use crate::natives::client::get_num_reserved_mission_objects as GetNumReservedMissionObjects;
pub use crate::natives::client::get_num_reserved_mission_peds as GetNumReservedMissionPeds;
pub use crate::natives::client::get_num_reserved_mission_vehicles as GetNumReservedMissionVehicles;
pub use crate::natives::client::get_num_resource_metadata as GetNumResourceMetadata;
pub use crate::natives::client::get_num_resources as GetNumResources;
pub use crate::natives::client::get_num_successful_stunt_jumps as GetNumSuccessfulStuntJumps;
pub use crate::natives::client::get_num_tattoo_shop_dlc_items as GetNumTattooShopDlcItems;
pub use crate::natives::client::get_num_unlocked_radio_stations as GetNumUnlockedRadioStations;
pub use crate::natives::client::get_num_vehicle_mods as GetNumVehicleMods;
pub use crate::natives::client::get_num_vehicle_window_tints as GetNumVehicleWindowTints;
pub use crate::natives::client::get_number_of_active_blips as GetNumberOfActiveBlips;
#[doc(hidden)]
pub use crate::natives::client::get_num_dispatched_units_for_player as GetNumberOfDispatchedUnitsForPlayer;
pub use crate::natives::client::get_number_of_events as GetNumberOfEvents;
pub use crate::natives::client::get_number_of_fires_in_range as GetNumberOfFiresInRange;
pub use crate::natives::client::get_number_of_free_stacks_of_this_size as GetNumberOfFreeStacksOfThisSize;
#[doc(hidden)]
pub use crate::natives::client::get_number_of_references_of_script_with_name_hash as GetNumberOfInstancesOfScriptWithNameHash;
#[doc(hidden)]
pub use crate::natives::client::get_number_of_references_of_script_with_name_hash as GetNumberOfInstancesOfStreamedScript;
#[doc(hidden)]
pub use crate::natives::client::is_mission_news_story_unlocked as GetNumberOfPassengerVoiceVariations;
pub use crate::natives::client::get_number_of_ped_collection_drawable_variations as GetNumberOfPedCollectionDrawableVariations;
pub use crate::natives::client::get_number_of_ped_collection_prop_drawable_variations as GetNumberOfPedCollectionPropDrawableVariations;
pub use crate::natives::client::get_number_of_ped_collection_prop_texture_variations as GetNumberOfPedCollectionPropTextureVariations;
pub use crate::natives::client::get_number_of_ped_collection_texture_variations as GetNumberOfPedCollectionTextureVariations;
pub use crate::natives::client::get_number_of_ped_drawable_variations as GetNumberOfPedDrawableVariations;
pub use crate::natives::client::get_number_of_ped_prop_drawable_variations as GetNumberOfPedPropDrawableVariations;
pub use crate::natives::client::get_number_of_ped_prop_texture_variations as GetNumberOfPedPropTextureVariations;
pub use crate::natives::client::get_number_of_ped_texture_variations as GetNumberOfPedTextureVariations;
#[doc(hidden)]
pub use crate::natives::client::get_current_number_of_cloud_photos as GetNumberOfPhotos;
pub use crate::natives::client::get_number_of_players as GetNumberOfPlayers;
pub use crate::natives::client::get_number_of_players_in_team as GetNumberOfPlayersInTeam;
pub use crate::natives::client::get_number_of_references_of_script_with_name_hash as GetNumberOfReferencesOfScriptWithNameHash;
pub use crate::natives::client::get_number_of_streaming_requests as GetNumberOfStreamingRequests;
pub use crate::natives::client::get_number_of_vehicle_colours as GetNumberOfVehicleColours;
pub use crate::natives::client::get_number_of_vehicle_doors as GetNumberOfVehicleDoors;
pub use crate::natives::client::get_number_of_vehicle_number_plates as GetNumberOfVehicleNumberPlates;
pub use crate::natives::client::get_object_fragment_damage_health as GetObjectFragmentDamageHealth;
pub use crate::natives::client::get_object_index_from_entity_index as GetObjectIndexFromEntityIndex;
#[doc(hidden)]
pub use crate::natives::client::get_offset_from_coord_and_heading_in_world_coords as GetObjectOffsetFromCoords;
pub use crate::natives::client::get_object_texture_variation as GetObjectTextureVariation;
pub use crate::natives::client::get_offset_from_coord_and_heading_in_world_coords as GetOffsetFromCoordAndHeadingInWorldCoords;
pub use crate::natives::client::get_offset_from_entity_given_world_coords as GetOffsetFromEntityGivenWorldCoords;
pub use crate::natives::client::get_offset_from_entity_in_world_coords as GetOffsetFromEntityInWorldCoords;
pub use crate::natives::client::get_offset_from_interior_in_world_coords as GetOffsetFromInteriorInWorldCoords;
pub use crate::natives::client::get_online_version as GetOnlineVersion;
pub use crate::natives::client::get_onscreen_keyboard_result as GetOnscreenKeyboardResult;
pub use crate::natives::client::get_packed_bool_stat_key as GetPackedBoolStatKey;
pub use crate::natives::client::get_packed_int_stat_key as GetPackedIntStatKey;
#[doc(hidden)]
pub use crate::natives::client::get_packed_tu_bool_stat_key as GetPackedTitleUpdateBoolStatKey;
#[doc(hidden)]
pub use crate::natives::client::get_packed_tu_int_stat_key as GetPackedTitleUpdateIntStatKey;
pub use crate::natives::client::get_packed_tu_bool_stat_key as GetPackedTuBoolStatKey;
pub use crate::natives::client::get_packed_tu_int_stat_key as GetPackedTuIntStatKey;
pub use crate::natives::client::get_parked_vehicle_density_multiplier as GetParkedVehicleDensityMultiplier;
pub use crate::natives::client::get_pause_map_pointer_world_position as GetPauseMapPointerWorldPosition;
#[doc(hidden)]
pub use crate::natives::client::get_pause_menu_position as GetPauseMenuCursorPosition;
pub use crate::natives::client::get_pause_menu_position as GetPauseMenuPosition;
pub use crate::natives::client::get_pause_menu_selection as GetPauseMenuSelection;
#[doc(hidden)]
pub use crate::natives::client::get_menu_layout_changed_event_details as GetPauseMenuSelectionData;
pub use crate::natives::client::get_pause_menu_state as GetPauseMenuState;
pub use crate::natives::client::get_ped_accuracy as GetPedAccuracy;
pub use crate::natives::client::get_ped_alertness as GetPedAlertness;
pub use crate::natives::client::get_ped_ammo_by_type as GetPedAmmoByType;
#[doc(hidden)]
pub use crate::natives::client::get_ped_ammo_type_from_weapon as GetPedAmmoType;
pub use crate::natives::client::get_ped_ammo_type_from_weapon as GetPedAmmoTypeFromWeapon;
pub use crate::natives::client::get_ped_ammo_type_from_weapon_2 as GetPedAmmoTypeFromWeapon_2;
pub use crate::natives::client::get_ped_armour as GetPedArmour;
pub use crate::natives::client::get_ped_as_group_leader as GetPedAsGroupLeader;
pub use crate::natives::client::get_ped_as_group_member as GetPedAsGroupMember;
pub use crate::natives::client::get_ped_bone_coords as GetPedBoneCoords;
pub use crate::natives::client::get_ped_bone_index as GetPedBoneIndex;
pub use crate::natives::client::get_ped_cause_of_death as GetPedCauseOfDeath;
pub use crate::natives::client::get_ped_collection_local_index_from_drawable as GetPedCollectionLocalIndexFromDrawable;
pub use crate::natives::client::get_ped_collection_local_index_from_prop as GetPedCollectionLocalIndexFromProp;
pub use crate::natives::client::get_ped_collection_name as GetPedCollectionName;
pub use crate::natives::client::get_ped_collection_name_from_drawable as GetPedCollectionNameFromDrawable;
pub use crate::natives::client::get_ped_collection_name_from_prop as GetPedCollectionNameFromProp;
pub use crate::natives::client::get_ped_collections_count as GetPedCollectionsCount;
pub use crate::natives::client::get_ped_combat_movement as GetPedCombatMovement;
pub use crate::natives::client::get_ped_combat_range as GetPedCombatRange;
pub use crate::natives::client::get_ped_config_flag as GetPedConfigFlag;
pub use crate::natives::client::get_ped_current_movement_speed as GetPedCurrentMovementSpeed;
pub use crate::natives::client::get_ped_decoration_zone_from_hashes as GetPedDecorationZoneFromHashes;
pub use crate::natives::client::get_ped_decorations as GetPedDecorations;
pub use crate::natives::client::get_ped_decorations_state as GetPedDecorationsState;
pub use crate::natives::client::get_ped_defensive_area_position as GetPedDefensiveAreaPosition;
pub use crate::natives::client::get_ped_density_multiplier as GetPedDensityMultiplier;
pub use crate::natives::client::get_ped_desired_move_blend_ratio as GetPedDesiredMoveBlendRatio;
pub use crate::natives::client::get_ped_dies_in_water as GetPedDiesInWater;
pub use crate::natives::client::get_ped_drawable_global_index_from_collection as GetPedDrawableGlobalIndexFromCollection;
pub use crate::natives::client::get_ped_drawable_variation as GetPedDrawableVariation;
pub use crate::natives::client::get_ped_drawable_variation_collection_local_index as GetPedDrawableVariationCollectionLocalIndex;
pub use crate::natives::client::get_ped_drawable_variation_collection_name as GetPedDrawableVariationCollectionName;
pub use crate::natives::client::get_ped_emissive_intensity as GetPedEmissiveIntensity;
pub use crate::natives::client::get_ped_enveff_scale as GetPedEnveffScale;
pub use crate::natives::client::get_ped_event_data as GetPedEventData;
pub use crate::natives::client::get_ped_extracted_displacement as GetPedExtractedDisplacement;
pub use crate::natives::client::get_ped_eye_color as GetPedEyeColor;
pub use crate::natives::client::get_ped_face_feature as GetPedFaceFeature;
#[doc(hidden)]
pub use crate::natives::client::request_ped_vehicle_visibility_tracking as GetPedFloodInvincibility;
pub use crate::natives::client::get_ped_group_index as GetPedGroupIndex;
pub use crate::natives::client::get_ped_hair_color as GetPedHairColor;
pub use crate::natives::client::get_ped_hair_highlight_color as GetPedHairHighlightColor;
pub use crate::natives::client::get_ped_hair_rgb_color as GetPedHairRgbColor;
pub use crate::natives::client::get_ped_head_blend_data as GetPedHeadBlendData;
pub use crate::natives::client::get_ped_head_blend_first_index as GetPedHeadBlendFirstIndex;
pub use crate::natives::client::get_ped_head_blend_num_heads as GetPedHeadBlendNumHeads;
pub use crate::natives::client::get_ped_head_overlay_data as GetPedHeadOverlayData;
pub use crate::natives::client::get_ped_head_overlay_num as GetPedHeadOverlayNum;
pub use crate::natives::client::get_ped_head_overlay_value as GetPedHeadOverlayValue;
pub use crate::natives::client::get_ped_helmet_stored_hat_prop_index as GetPedHelmetStoredHatPropIndex;
pub use crate::natives::client::get_ped_helmet_stored_hat_tex_index as GetPedHelmetStoredHatTexIndex;
#[doc(hidden)]
pub use crate::natives::client::get_ped_emissive_intensity as GetPedIlluminatedClothingGlowIntensity;
pub use crate::natives::client::get_ped_in_vehicle_seat as GetPedInVehicleSeat;
pub use crate::natives::client::get_ped_index_from_entity_index as GetPedIndexFromEntityIndex;
#[doc(hidden)]
pub use crate::natives::client::get_entity_inside_explosion_area as GetPedInsideExplosionArea;
#[doc(hidden)]
pub use crate::natives::client::get_ped_source_of_death as GetPedKiller;
pub use crate::natives::client::get_ped_last_damage_bone as GetPedLastDamageBone;
pub use crate::natives::client::get_ped_last_weapon_impact_coord as GetPedLastWeaponImpactCoord;
pub use crate::natives::client::get_ped_makeup_rgb_color as GetPedMakeupRgbColor;
pub use crate::natives::client::get_ped_max_health as GetPedMaxHealth;
pub use crate::natives::client::get_ped_model_health_config as GetPedModelHealthConfig;
pub use crate::natives::client::get_ped_model_personality as GetPedModelPersonality;
pub use crate::natives::client::get_ped_money as GetPedMoney;
pub use crate::natives::client::get_ped_movement_clipset as GetPedMovementClipset;
pub use crate::natives::client::get_ped_nearby_peds as GetPedNearbyPeds;
pub use crate::natives::client::get_ped_nearby_vehicles as GetPedNearbyVehicles;
pub use crate::natives::client::get_ped_palette_variation as GetPedPaletteVariation;
pub use crate::natives::client::get_ped_parachute_landing_type as GetPedParachuteLandingType;
pub use crate::natives::client::get_ped_parachute_state as GetPedParachuteState;
pub use crate::natives::client::get_ped_parachute_tint_index as GetPedParachuteTintIndex;
pub use crate::natives::client::get_ped_prop_collection_local_index as GetPedPropCollectionLocalIndex;
pub use crate::natives::client::get_ped_prop_collection_name as GetPedPropCollectionName;
pub use crate::natives::client::get_ped_prop_global_index_from_collection as GetPedPropGlobalIndexFromCollection;
pub use crate::natives::client::get_ped_prop_index as GetPedPropIndex;
pub use crate::natives::client::get_ped_prop_texture_index as GetPedPropTextureIndex;
pub use crate::natives::client::get_ped_ragdoll_bone_index as GetPedRagdollBoneIndex;
pub use crate::natives::client::get_ped_relationship_group_default_hash as GetPedRelationshipGroupDefaultHash;
pub use crate::natives::client::get_ped_relationship_group_hash as GetPedRelationshipGroupHash;
pub use crate::natives::client::get_ped_reset_flag as GetPedResetFlag;
pub use crate::natives::client::get_ped_source_of_death as GetPedSourceOfDeath;
pub use crate::natives::client::get_ped_stealth_movement as GetPedStealthMovement;
pub use crate::natives::client::get_ped_sweat as GetPedSweat;
pub use crate::natives::client::get_ped_task_combat_target as GetPedTaskCombatTarget;
pub use crate::natives::client::get_ped_texture_variation as GetPedTextureVariation;
pub use crate::natives::client::get_ped_time_of_death as GetPedTimeOfDeath;
pub use crate::natives::client::get_ped_type as GetPedType;
pub use crate::natives::client::get_ped_using_vehicle_door as GetPedUsingVehicleDoor;
pub use crate::natives::client::get_ped_visual_field_center_angle as GetPedVisualFieldCenterAngle;
pub use crate::natives::client::get_ped_waypoint_distance as GetPedWaypointDistance;
pub use crate::natives::client::get_ped_waypoint_progress as GetPedWaypointProgress;
pub use crate::natives::client::get_ped_weapon_livery_color as GetPedWeaponLiveryColor;
pub use crate::natives::client::get_ped_weapon_tint_index as GetPedWeaponTintIndex;
pub use crate::natives::client::get_ped_weapontype_in_slot as GetPedWeapontypeInSlot;
pub use crate::natives::client::get_pedheadshot_txd_string as GetPedheadshotTxdString;
pub use crate::natives::client::get_peds_jacker as GetPedsJacker;
pub use crate::natives::client::get_phone_gesture_anim_current_time as GetPhoneGestureAnimCurrentTime;
pub use crate::natives::client::get_phone_gesture_anim_total_time as GetPhoneGestureAnimTotalTime;
pub use crate::natives::client::get_pickup_coords as GetPickupCoords;
pub use crate::natives::client::get_pickup_generation_range_multiplier as GetPickupGenerationRangeMultiplier;
pub use crate::natives::client::get_pickup_hash as GetPickupHash;
pub use crate::natives::client::get_pickup_hash_from_weapon as GetPickupHashFromWeapon;
pub use crate::natives::client::get_pickup_object as GetPickupObject;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_flight_nozzle_position as GetPlaneHoverModePercentage;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_flight_nozzle_position as GetPlaneVtolDirection;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_user_id as GetPlayerAdvancedModifierPrivileges;
pub use crate::natives::client::get_player_current_stealth_noise as GetPlayerCurrentStealthNoise;
pub use crate::natives::client::get_player_fake_wanted_level as GetPlayerFakeWantedLevel;
pub use crate::natives::client::get_player_from_server_id as GetPlayerFromServerId;
pub use crate::natives::client::get_player_from_state_bag_name as GetPlayerFromStateBagName;
pub use crate::natives::client::get_player_group as GetPlayerGroup;
pub use crate::natives::client::get_player_has_reserve_parachute as GetPlayerHasReserveParachute;
#[doc(hidden)]
pub use crate::natives::client::set_variable_on_cutscene_audio as GetPlayerHeadsetSoundAlternate;
pub use crate::natives::client::get_player_health_recharge_limit as GetPlayerHealthRechargeLimit;
pub use crate::natives::client::get_player_index as GetPlayerIndex;
pub use crate::natives::client::get_player_invincible as GetPlayerInvincible;
pub use crate::natives::client::get_player_invincible_2 as GetPlayerInvincible_2;
pub use crate::natives::client::get_player_kill_fall_height as GetPlayerKillFallHeight;
pub use crate::natives::client::get_player_max_armour as GetPlayerMaxArmour;
pub use crate::natives::client::get_player_max_stamina as GetPlayerMaxStamina;
pub use crate::natives::client::get_player_melee_weapon_damage_modifier as GetPlayerMeleeWeaponDamageModifier;
pub use crate::natives::client::get_player_melee_weapon_defense_modifier as GetPlayerMeleeWeaponDefenseModifier;
pub use crate::natives::client::get_player_name as GetPlayerName;
pub use crate::natives::client::get_player_parachute_model_override as GetPlayerParachuteModelOverride;
pub use crate::natives::client::get_player_parachute_pack_tint_index as GetPlayerParachutePackTintIndex;
pub use crate::natives::client::get_player_parachute_smoke_trail_color as GetPlayerParachuteSmokeTrailColor;
pub use crate::natives::client::get_player_parachute_tint_index as GetPlayerParachuteTintIndex;
pub use crate::natives::client::get_player_ped as GetPlayerPed;
pub use crate::natives::client::get_player_ped_is_following as GetPlayerPedIsFollowing;
pub use crate::natives::client::get_player_ped_script_index as GetPlayerPedScriptIndex;
pub use crate::natives::client::get_player_radio_station_genre as GetPlayerRadioStationGenre;
pub use crate::natives::client::get_player_radio_station_index as GetPlayerRadioStationIndex;
pub use crate::natives::client::get_player_radio_station_name as GetPlayerRadioStationName;
pub use crate::natives::client::get_player_reserve_parachute_model_override as GetPlayerReserveParachuteModelOverride;
pub use crate::natives::client::get_player_reserve_parachute_tint_index as GetPlayerReserveParachuteTintIndex;
pub use crate::natives::client::get_player_rgb_colour as GetPlayerRgbColour;
pub use crate::natives::client::get_player_server_id as GetPlayerServerId;
pub use crate::natives::client::get_player_short_switch_state as GetPlayerShortSwitchState;
pub use crate::natives::client::get_player_sprint_stamina_remaining as GetPlayerSprintStaminaRemaining;
pub use crate::natives::client::get_player_sprint_time_remaining as GetPlayerSprintTimeRemaining;
pub use crate::natives::client::get_player_stamina as GetPlayerStamina;
pub use crate::natives::client::get_player_switch_interp_out_current_time as GetPlayerSwitchInterpOutCurrentTime;
pub use crate::natives::client::get_player_switch_interp_out_duration as GetPlayerSwitchInterpOutDuration;
pub use crate::natives::client::get_player_switch_jump_cut_index as GetPlayerSwitchJumpCutIndex;
pub use crate::natives::client::get_player_switch_state as GetPlayerSwitchState;
pub use crate::natives::client::get_player_switch_type as GetPlayerSwitchType;
pub use crate::natives::client::get_player_target_entity as GetPlayerTargetEntity;
pub use crate::natives::client::get_player_team as GetPlayerTeam;
pub use crate::natives::client::get_player_underwater_time_remaining as GetPlayerUnderwaterTimeRemaining;
pub use crate::natives::client::get_player_vehicle_damage_modifier as GetPlayerVehicleDamageModifier;
pub use crate::natives::client::get_player_vehicle_defense_modifier as GetPlayerVehicleDefenseModifier;
pub use crate::natives::client::get_player_wanted_centre_position as GetPlayerWantedCentrePosition;
pub use crate::natives::client::get_player_wanted_level as GetPlayerWantedLevel;
pub use crate::natives::client::get_player_weapon_damage_modifier as GetPlayerWeaponDamageModifier;
pub use crate::natives::client::get_player_weapon_defense_modifier as GetPlayerWeaponDefenseModifier;
pub use crate::natives::client::get_player_weapon_defense_modifier_2 as GetPlayerWeaponDefenseModifier_2;
pub use crate::natives::client::get_players_last_vehicle as GetPlayersLastVehicle;
pub use crate::natives::client::get_point_on_road_side as GetPointOnRoadSide;
pub use crate::natives::client::get_pos_along_gps_type_route as GetPosAlongGpsTypeRoute;
pub use crate::natives::client::get_position_in_recording as GetPositionInRecording;
pub use crate::natives::client::get_position_of_vehicle_recording_at_time as GetPositionOfVehicleRecordingAtTime;
pub use crate::natives::client::get_position_of_vehicle_recording_id_at_time as GetPositionOfVehicleRecordingIdAtTime;
pub use crate::natives::client::get_posix_time as GetPosixTime;
pub use crate::natives::client::get_power_saving_mode_duration as GetPowerSavingModeDuration;
#[doc(hidden)]
pub use crate::natives::client::get_prev_weather_type_hash_name as GetPrevWeatherType;
pub use crate::natives::client::get_prev_weather_type_hash_name as GetPrevWeatherTypeHashName;
pub use crate::natives::client::get_profile_setting as GetProfileSetting;
pub use crate::natives::client::get_projectile_near_ped as GetProjectileNearPed;
#[doc(hidden)]
pub use crate::natives::client::get_coords_of_projectile_type_within_distance as GetProjectileNearPedCoords;
#[doc(hidden)]
pub use crate::natives::client::get_shop_ped_outfit_component_variant as GetPropFromOutfit;
#[doc(hidden)]
pub use crate::natives::client::get_packed_bool_stat_key as GetPstatBoolHash;
#[doc(hidden)]
pub use crate::natives::client::get_packed_int_stat_key as GetPstatIntHash;
pub use crate::natives::client::get_radio_station_name as GetRadioStationName;
pub use crate::natives::client::get_rain_level as GetRainLevel;
pub use crate::natives::client::get_random_event_flag as GetRandomEventFlag;
pub use crate::natives::client::get_random_float_in_range as GetRandomFloatInRange;
pub use crate::natives::client::get_random_int_in_range as GetRandomIntInRange;
pub use crate::natives::client::get_random_int_in_range_2 as GetRandomIntInRange_2;
pub use crate::natives::client::get_random_ped_at_coord as GetRandomPedAtCoord;
pub use crate::natives::client::get_random_vehicle_back_bumper_in_sphere as GetRandomVehicleBackBumperInSphere;
pub use crate::natives::client::get_random_vehicle_density_multiplier as GetRandomVehicleDensityMultiplier;
pub use crate::natives::client::get_random_vehicle_front_bumper_in_sphere as GetRandomVehicleFrontBumperInSphere;
pub use crate::natives::client::get_random_vehicle_in_sphere as GetRandomVehicleInSphere;
pub use crate::natives::client::get_random_vehicle_model_in_memory as GetRandomVehicleModelInMemory;
pub use crate::natives::client::get_random_vehicle_node as GetRandomVehicleNode;
#[doc(hidden)]
pub use crate::natives::client::get_shape_test_result as GetRaycastResult;
pub use crate::natives::client::get_rayfire_map_object as GetRayfireMapObject;
pub use crate::natives::client::get_rayfire_map_object_anim_phase as GetRayfireMapObjectAnimPhase;
pub use crate::natives::client::get_registered_commands as GetRegisteredCommands;
pub use crate::natives::client::get_relationship_between_groups as GetRelationshipBetweenGroups;
pub use crate::natives::client::get_relationship_between_peds as GetRelationshipBetweenPeds;
pub use crate::natives::client::get_remaining_nitrous_duration as GetRemainingNitrousDuration;
pub use crate::natives::client::get_rendered_character_height as GetRenderedCharacterHeight;
pub use crate::natives::client::get_rendering_cam as GetRenderingCam;
pub use crate::natives::client::get_replay_stat_at_index as GetReplayStatAtIndex;
pub use crate::natives::client::get_replay_stat_count as GetReplayStatCount;
pub use crate::natives::client::get_replay_stat_mission_type as GetReplayStatMissionType;
pub use crate::natives::client::get_requestingnightvision as GetRequestingnightvision;
pub use crate::natives::client::get_resource_by_find_index as GetResourceByFindIndex;
pub use crate::natives::client::get_resource_commands as GetResourceCommands;
pub use crate::natives::client::get_resource_kvp_float as GetResourceKvpFloat;
pub use crate::natives::client::get_resource_kvp_int as GetResourceKvpInt;
pub use crate::natives::client::get_resource_kvp_string as GetResourceKvpString;
pub use crate::natives::client::get_resource_metadata as GetResourceMetadata;
pub use crate::natives::client::get_resource_state as GetResourceState;
pub use crate::natives::client::get_road_boundary_using_heading as GetRoadBoundaryUsingHeading;
#[doc(hidden)]
pub use crate::natives::client::get_road_boundary_using_heading as GetRoadSidePointWithHeading;
pub use crate::natives::client::get_room_key_for_game_viewport as GetRoomKeyForGameViewport;
pub use crate::natives::client::get_room_key_from_entity as GetRoomKeyFromEntity;
#[doc(hidden)]
pub use crate::natives::client::get_room_key_for_game_viewport as GetRoomKeyFromGameplayCam;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_root_content_id as GetRootContentId;
pub use crate::natives::client::get_rope_flags as GetRopeFlags;
pub use crate::natives::client::get_rope_last_vertex_coord as GetRopeLastVertexCoord;
#[doc(hidden)]
pub use crate::natives::client::rope_get_distance_between_ends as GetRopeLength;
pub use crate::natives::client::get_rope_length_change_rate as GetRopeLengthChangeRate;
pub use crate::natives::client::get_rope_time_multiplier as GetRopeTimeMultiplier;
pub use crate::natives::client::get_rope_update_order as GetRopeUpdateOrder;
pub use crate::natives::client::get_rope_vertex_coord as GetRopeVertexCoord;
pub use crate::natives::client::get_rope_vertex_count as GetRopeVertexCount;
pub use crate::natives::client::get_rotation_of_vehicle_recording_at_time as GetRotationOfVehicleRecordingAtTime;
pub use crate::natives::client::get_rotation_of_vehicle_recording_id_at_time as GetRotationOfVehicleRecordingIdAtTime;
pub use crate::natives::client::get_runtime_texture_height as GetRuntimeTextureHeight;
pub use crate::natives::client::get_runtime_texture_pitch as GetRuntimeTexturePitch;
pub use crate::natives::client::get_runtime_texture_width as GetRuntimeTextureWidth;
pub use crate::natives::client::get_safe_coord_for_ped as GetSafeCoordForPed;
pub use crate::natives::client::get_safe_pickup_coords as GetSafePickupCoords;
pub use crate::natives::client::get_safe_zone_size as GetSafeZoneSize;
#[doc(hidden)]
pub use crate::natives::client::get_mouse_event as GetScaleformMovieCursorSelection;
#[doc(hidden)]
pub use crate::natives::client::is_scaleform_movie_method_return_value_ready as GetScaleformMovieFunctionReturnBool;
#[doc(hidden)]
pub use crate::natives::client::get_scaleform_movie_method_return_value_int as GetScaleformMovieFunctionReturnInt;
#[doc(hidden)]
pub use crate::natives::client::get_scaleform_movie_method_return_value_string as GetScaleformMovieFunctionReturnString;
pub use crate::natives::client::get_scaleform_movie_method_return_value_bool as GetScaleformMovieMethodReturnValueBool;
pub use crate::natives::client::get_scaleform_movie_method_return_value_int as GetScaleformMovieMethodReturnValueInt;
pub use crate::natives::client::get_scaleform_movie_method_return_value_string as GetScaleformMovieMethodReturnValueString;
pub use crate::natives::client::get_scenario_ped_density_multiplier as GetScenarioPedDensityMultiplier;
#[doc(hidden)]
pub use crate::natives::client::get_actual_screen_resolution as GetScreenActiveResolution;
#[doc(hidden)]
pub use crate::natives::client::get_aspect_ratio as GetScreenAspectRatio;
pub use crate::natives::client::get_screen_coord_from_world_coord as GetScreenCoordFromWorldCoord;
#[doc(hidden)]
pub use crate::natives::client::animpostfx_is_running as GetScreenEffectIsActive;
pub use crate::natives::client::get_screen_resolution as GetScreenResolution;
pub use crate::natives::client::get_screenblur_fade_current_time as GetScreenblurFadeCurrentTime;
pub use crate::natives::client::get_script_gfx_position as GetScriptGfxPosition;
pub use crate::natives::client::get_script_task_status as GetScriptTaskStatus;
pub use crate::natives::client::get_scripted_cover_point_coords as GetScriptedCoverPointCoords;
pub use crate::natives::client::get_seat_ped_is_trying_to_enter as GetSeatPedIsTryingToEnter;
pub use crate::natives::client::get_selected_ped_weapon as GetSelectedPedWeapon;
pub use crate::natives::client::get_sequence_progress as GetSequenceProgress;
pub use crate::natives::client::get_shape_test_result as GetShapeTestResult;
#[doc(hidden)]
pub use crate::natives::client::get_shape_test_result_including_material as GetShapeTestResultEx;
pub use crate::natives::client::get_shape_test_result_including_material as GetShapeTestResultIncludingMaterial;
pub use crate::natives::client::get_shop_ped_apparel_forced_component_count as GetShopPedApparelForcedComponentCount;
pub use crate::natives::client::get_shop_ped_apparel_forced_prop_count as GetShopPedApparelForcedPropCount;
pub use crate::natives::client::get_shop_ped_apparel_variant_component_count as GetShopPedApparelVariantComponentCount;
pub use crate::natives::client::get_shop_ped_apparel_variant_prop_count as GetShopPedApparelVariantPropCount;
pub use crate::natives::client::get_shop_ped_component as GetShopPedComponent;
pub use crate::natives::client::get_shop_ped_outfit as GetShopPedOutfit;
pub use crate::natives::client::get_shop_ped_outfit_component_variant as GetShopPedOutfitComponentVariant;
pub use crate::natives::client::get_shop_ped_outfit_locate as GetShopPedOutfitLocate;
pub use crate::natives::client::get_shop_ped_outfit_prop_variant as GetShopPedOutfitPropVariant;
pub use crate::natives::client::get_shop_ped_prop as GetShopPedProp;
pub use crate::natives::client::get_shop_ped_query_component as GetShopPedQueryComponent;
pub use crate::natives::client::get_shop_ped_query_outfit as GetShopPedQueryOutfit;
pub use crate::natives::client::get_shop_ped_query_prop as GetShopPedQueryProp;
pub use crate::natives::client::get_size_of_save_data as GetSizeOfSaveData;
pub use crate::natives::client::get_snow_level as GetSnowLevel;
pub use crate::natives::client::get_sound_id as GetSoundId;
pub use crate::natives::client::get_sound_id_from_network_id as GetSoundIdFromNetworkId;
pub use crate::natives::client::get_standard_blip_enum_id as GetStandardBlipEnumId;
pub use crate::natives::client::get_state_bag_keys as GetStateBagKeys;
pub use crate::natives::client::get_state_bag_value as GetStateBagValue;
pub use crate::natives::client::get_state_of_closest_door_of_type as GetStateOfClosestDoorOfType;
pub use crate::natives::client::get_state_of_rayfire_map_object as GetStateOfRayfireMapObject;
pub use crate::natives::client::get_status_of_load_mission_creator_photo as GetStatusOfLoadMissionCreatorPhoto;
pub use crate::natives::client::get_status_of_mission_repeat_save as GetStatusOfMissionRepeatSave;
pub use crate::natives::client::get_status_of_save_high_quality_photo as GetStatusOfSaveHighQualityPhoto;
pub use crate::natives::client::get_status_of_sorted_list_operation as GetStatusOfSortedListOperation;
pub use crate::natives::client::get_status_of_take_high_quality_photo as GetStatusOfTakeHighQualityPhoto;
pub use crate::natives::client::get_status_of_take_mission_creator_photo as GetStatusOfTakeMissionCreatorPhoto;
pub use crate::natives::client::get_status_of_texture_download as GetStatusOfTextureDownload;
pub use crate::natives::client::get_stream_play_time as GetStreamPlayTime;
pub use crate::natives::client::get_street_name_at_coord as GetStreetNameAtCoord;
pub use crate::natives::client::get_street_name_from_hash_key as GetStreetNameFromHashKey;
#[doc(hidden)]
pub use crate::natives::client::get_submarine_number_of_air_leaks as GetSubmarineCrushDepthWarningState;
#[doc(hidden)]
pub use crate::natives::client::get_submarine_is_under_design_depth as GetSubmarineIsBelowFirstCrushDepth;
pub use crate::natives::client::get_submarine_is_under_design_depth as GetSubmarineIsUnderDesignDepth;
pub use crate::natives::client::get_submarine_number_of_air_leaks as GetSubmarineNumberOfAirLeaks;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_node_is_gps_allowed as GetSupportsGpsRouteFlag;
pub use crate::natives::client::get_synchronized_scene_phase as GetSynchronizedScenePhase;
pub use crate::natives::client::get_synchronized_scene_rate as GetSynchronizedSceneRate;
pub use crate::natives::client::get_task_move_network_event as GetTaskMoveNetworkEvent;
pub use crate::natives::client::get_task_move_network_signal_bool as GetTaskMoveNetworkSignalBool;
pub use crate::natives::client::get_task_move_network_signal_float as GetTaskMoveNetworkSignalFloat;
pub use crate::natives::client::get_task_move_network_state as GetTaskMoveNetworkState;
#[doc(hidden)]
pub use crate::natives::client::get_tattoo_shop_dlc_item_data as GetTattooCollectionData;
pub use crate::natives::client::get_tattoo_shop_dlc_item_data as GetTattooShopDlcItemData;
pub use crate::natives::client::get_tattoo_shop_dlc_item_index as GetTattooShopDlcItemIndex;
#[doc(hidden)]
pub use crate::natives::client::get_ped_decoration_zone_from_hashes as GetTattooZone;
pub use crate::natives::client::get_tennis_swing_anim_complete as GetTennisSwingAnimComplete;
#[doc(hidden)]
pub use crate::natives::client::get_rendered_character_height as GetTextScaleHeight;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_line_count as GetTextScreenLineCount;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_get_width as GetTextScreenWidth;
pub use crate::natives::client::get_text_substring as GetTextSubstring;
pub use crate::natives::client::get_text_substring_safe as GetTextSubstringSafe;
pub use crate::natives::client::get_text_substring_slice as GetTextSubstringSlice;
pub use crate::natives::client::get_texture_resolution as GetTextureResolution;
#[doc(hidden)]
pub use crate::natives::client::get_hash_of_this_script_name as GetThisScriptHash;
pub use crate::natives::client::get_this_script_name as GetThisScriptName;
#[doc(hidden)]
pub use crate::natives::client::get_name_of_thread as GetThreadName;
pub use crate::natives::client::get_time_as_string as GetTimeAsString;
pub use crate::natives::client::get_time_before_vehicle_weapon_reload_finishes as GetTimeBeforeVehicleWeaponReloadFinishes;
pub use crate::natives::client::get_time_difference as GetTimeDifference;
pub use crate::natives::client::get_time_of_last_ped_weapon_damage as GetTimeOfLastPedWeaponDamage;
pub use crate::natives::client::get_time_offset as GetTimeOffset;
pub use crate::natives::client::get_time_position_in_recording as GetTimePositionInRecording;
pub use crate::natives::client::get_time_since_last_arrest as GetTimeSinceLastArrest;
pub use crate::natives::client::get_time_since_last_death as GetTimeSinceLastDeath;
pub use crate::natives::client::get_time_since_last_input as GetTimeSinceLastInput;
pub use crate::natives::client::get_time_since_player_drove_against_traffic as GetTimeSincePlayerDroveAgainstTraffic;
pub use crate::natives::client::get_time_since_player_drove_on_pavement as GetTimeSincePlayerDroveOnPavement;
pub use crate::natives::client::get_time_since_player_hit_ped as GetTimeSincePlayerHitPed;
pub use crate::natives::client::get_time_since_player_hit_vehicle as GetTimeSincePlayerHitVehicle;
pub use crate::natives::client::get_timecycle_modifier_count as GetTimecycleModifierCount;
pub use crate::natives::client::get_timecycle_modifier_index as GetTimecycleModifierIndex;
pub use crate::natives::client::get_timecycle_modifier_index_by_name as GetTimecycleModifierIndexByName;
pub use crate::natives::client::get_timecycle_modifier_name_by_index as GetTimecycleModifierNameByIndex;
pub use crate::natives::client::get_timecycle_modifier_strength as GetTimecycleModifierStrength;
pub use crate::natives::client::get_timecycle_modifier_var as GetTimecycleModifierVar;
pub use crate::natives::client::get_timecycle_modifier_var_count as GetTimecycleModifierVarCount;
pub use crate::natives::client::get_timecycle_modifier_var_name_by_index as GetTimecycleModifierVarNameByIndex;
pub use crate::natives::client::get_timecycle_transition_modifier_index as GetTimecycleTransitionModifierIndex;
pub use crate::natives::client::get_timecycle_var_count as GetTimecycleVarCount;
pub use crate::natives::client::get_timecycle_var_default_value_by_index as GetTimecycleVarDefaultValueByIndex;
pub use crate::natives::client::get_timecycle_var_name_by_index as GetTimecycleVarNameByIndex;
pub use crate::natives::client::get_toggle_paused_renderphases_status as GetTogglePausedRenderphasesStatus;
pub use crate::natives::client::get_total_duration_of_vehicle_recording as GetTotalDurationOfVehicleRecording;
pub use crate::natives::client::get_total_duration_of_vehicle_recording_id as GetTotalDurationOfVehicleRecordingId;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_get_total_num_messages as GetTotalScInboxIds;
pub use crate::natives::client::get_total_successful_stunt_jumps as GetTotalSuccessfulStuntJumps;
pub use crate::natives::client::get_track_braking_distance as GetTrackBrakingDistance;
pub use crate::natives::client::get_track_max_speed as GetTrackMaxSpeed;
pub use crate::natives::client::get_track_node_coords as GetTrackNodeCoords;
pub use crate::natives::client::get_track_node_count as GetTrackNodeCount;
pub use crate::natives::client::get_train_carriage as GetTrainCarriage;
pub use crate::natives::client::get_train_cruise_speed as GetTrainCruiseSpeed;
pub use crate::natives::client::get_train_current_track_node as GetTrainCurrentTrackNode;
pub use crate::natives::client::get_train_direction as GetTrainDirection;
pub use crate::natives::client::get_train_door_count as GetTrainDoorCount;
pub use crate::natives::client::get_train_door_open_ratio as GetTrainDoorOpenRatio;
pub use crate::natives::client::get_train_speed as GetTrainSpeed;
pub use crate::natives::client::get_train_state as GetTrainState;
pub use crate::natives::client::get_train_track_index as GetTrainTrackIndex;
#[doc(hidden)]
pub use crate::natives::client::network_get_content_modifier_list_id as GetTunablesContentModifierId;
#[doc(hidden)]
pub use crate::natives::client::get_packed_tu_bool_stat_key as GetTupstatBoolHash;
#[doc(hidden)]
pub use crate::natives::client::get_packed_tu_int_stat_key as GetTupstatIntHash;
pub use crate::natives::client::get_tv_channel as GetTvChannel;
pub use crate::natives::client::get_tv_volume as GetTvVolume;
pub use crate::natives::client::get_tyre_health as GetTyreHealth;
pub use crate::natives::client::get_tyre_wear_multiplier as GetTyreWearMultiplier;
#[doc(hidden)]
pub use crate::natives::client::get_current_language as GetUiLanguageId;
pub use crate::natives::client::get_used_creator_model_memory_percentage as GetUsedCreatorModelMemoryPercentage;
#[doc(hidden)]
pub use crate::natives::client::localization_get_system_date_format as GetUserLanguageId;
pub use crate::natives::client::get_usingnightvision as GetUsingnightvision;
pub use crate::natives::client::get_usingseethrough as GetUsingseethrough;
pub use crate::natives::client::get_utc_time as GetUtcTime;
pub use crate::natives::client::get_variant_component as GetVariantComponent;
pub use crate::natives::client::get_variant_prop as GetVariantProp;
pub use crate::natives::client::get_variation_chosen_for_scripted_line as GetVariationChosenForScriptedLine;
pub use crate::natives::client::get_vehicle_acceleration as GetVehicleAcceleration;
pub use crate::natives::client::get_vehicle_alarm_time_left as GetVehicleAlarmTimeLeft;
pub use crate::natives::client::get_vehicle_attached_to_cargobob as GetVehicleAttachedToCargobob;
#[doc(hidden)]
pub use crate::natives::client::find_vehicle_carrying_this_entity as GetVehicleAttachedToEntity;
pub use crate::natives::client::get_vehicle_body_health as GetVehicleBodyHealth;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_health_percentage as GetVehicleBodyHealth_2;
pub use crate::natives::client::get_vehicle_bomb_count as GetVehicleBombCount;
pub use crate::natives::client::get_vehicle_can_activate_parachute as GetVehicleCanActivateParachute;
pub use crate::natives::client::get_vehicle_cause_of_destruction as GetVehicleCauseOfDestruction;
pub use crate::natives::client::get_vehicle_cheat_power_increase as GetVehicleCheatPowerIncrease;
pub use crate::natives::client::get_vehicle_class as GetVehicleClass;
pub use crate::natives::client::get_vehicle_class_estimated_max_speed as GetVehicleClassEstimatedMaxSpeed;
pub use crate::natives::client::get_vehicle_class_from_name as GetVehicleClassFromName;
pub use crate::natives::client::get_vehicle_class_max_acceleration as GetVehicleClassMaxAcceleration;
pub use crate::natives::client::get_vehicle_class_max_agility as GetVehicleClassMaxAgility;
pub use crate::natives::client::get_vehicle_class_max_braking as GetVehicleClassMaxBraking;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_class_estimated_max_speed as GetVehicleClassMaxSpeed;
pub use crate::natives::client::get_vehicle_class_max_traction as GetVehicleClassMaxTraction;
pub use crate::natives::client::get_vehicle_clutch as GetVehicleClutch;
pub use crate::natives::client::get_vehicle_color as GetVehicleColor;
pub use crate::natives::client::get_vehicle_colour_combination as GetVehicleColourCombination;
pub use crate::natives::client::get_vehicle_colours as GetVehicleColours;
pub use crate::natives::client::get_vehicle_colours_which_can_be_set as GetVehicleColoursWhichCanBeSet;
pub use crate::natives::client::get_vehicle_countermeasure_count as GetVehicleCountermeasureCount;
pub use crate::natives::client::get_vehicle_crew_emblem_request_state as GetVehicleCrewEmblemRequestState;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_throttle_offset as GetVehicleCurrentAcceleration;
pub use crate::natives::client::get_vehicle_current_gear as GetVehicleCurrentGear;
pub use crate::natives::client::get_vehicle_current_rpm as GetVehicleCurrentRpm;
pub use crate::natives::client::get_vehicle_current_slipstream_draft as GetVehicleCurrentSlipstreamDraft;
pub use crate::natives::client::get_vehicle_custom_primary_colour as GetVehicleCustomPrimaryColour;
pub use crate::natives::client::get_vehicle_custom_secondary_colour as GetVehicleCustomSecondaryColour;
pub use crate::natives::client::get_vehicle_dashboard_boost as GetVehicleDashboardBoost;
pub use crate::natives::client::get_vehicle_dashboard_color as GetVehicleDashboardColor;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_dashboard_color as GetVehicleDashboardColour;
pub use crate::natives::client::get_vehicle_dashboard_current_gear as GetVehicleDashboardCurrentGear;
pub use crate::natives::client::get_vehicle_dashboard_fuel as GetVehicleDashboardFuel;
pub use crate::natives::client::get_vehicle_dashboard_lights as GetVehicleDashboardLights;
pub use crate::natives::client::get_vehicle_dashboard_oil_pressure as GetVehicleDashboardOilPressure;
pub use crate::natives::client::get_vehicle_dashboard_oil_temp as GetVehicleDashboardOilTemp;
pub use crate::natives::client::get_vehicle_dashboard_rpm as GetVehicleDashboardRpm;
pub use crate::natives::client::get_vehicle_dashboard_speed as GetVehicleDashboardSpeed;
pub use crate::natives::client::get_vehicle_dashboard_temp as GetVehicleDashboardTemp;
pub use crate::natives::client::get_vehicle_dashboard_vacuum as GetVehicleDashboardVacuum;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_dashboard_current_gear as GetVehicleDashboardWaterTemp;
pub use crate::natives::client::get_vehicle_default_horn as GetVehicleDefaultHorn;
pub use crate::natives::client::get_vehicle_default_horn_ignore_mods as GetVehicleDefaultHornIgnoreMods;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_horn_sound_index as GetVehicleDefaultHornVariation;
pub use crate::natives::client::get_vehicle_deformation_at_pos as GetVehicleDeformationAtPos;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_ceiling_height as GetVehicleDeformationGetTree;
pub use crate::natives::client::get_vehicle_density_multiplier as GetVehicleDensityMultiplier;
pub use crate::natives::client::get_vehicle_dirt_level as GetVehicleDirtLevel;
pub use crate::natives::client::get_vehicle_door_angle_ratio as GetVehicleDoorAngleRatio;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_individual_door_lock_status as GetVehicleDoorDestroyType;
pub use crate::natives::client::get_vehicle_door_lock_status as GetVehicleDoorLockStatus;
pub use crate::natives::client::get_vehicle_doors_locked_for_player as GetVehicleDoorsLockedForPlayer;
pub use crate::natives::client::get_vehicle_drawn_wheel_angle_mult as GetVehicleDrawnWheelAngleMult;
pub use crate::natives::client::get_vehicle_drivetrain_type as GetVehicleDrivetrainType;
pub use crate::natives::client::get_vehicle_engine_health as GetVehicleEngineHealth;
pub use crate::natives::client::get_vehicle_engine_temperature as GetVehicleEngineTemperature;
pub use crate::natives::client::get_vehicle_enveff_scale as GetVehicleEnveffScale;
pub use crate::natives::client::get_vehicle_estimated_max_speed as GetVehicleEstimatedMaxSpeed;
pub use crate::natives::client::get_vehicle_extra_colours as GetVehicleExtraColours;
pub use crate::natives::client::get_vehicle_flight_nozzle_position as GetVehicleFlightNozzlePosition;
pub use crate::natives::client::get_vehicle_fuel_level as GetVehicleFuelLevel;
pub use crate::natives::client::get_vehicle_gear_ratio as GetVehicleGearRatio;
pub use crate::natives::client::get_vehicle_gravity_amount as GetVehicleGravityAmount;
pub use crate::natives::client::get_vehicle_handbrake as GetVehicleHandbrake;
pub use crate::natives::client::get_vehicle_handling_float as GetVehicleHandlingFloat;
pub use crate::natives::client::get_vehicle_handling_int as GetVehicleHandlingInt;
pub use crate::natives::client::get_vehicle_handling_vector as GetVehicleHandlingVector;
pub use crate::natives::client::get_vehicle_has_flag as GetVehicleHasFlag;
pub use crate::natives::client::get_vehicle_has_kers as GetVehicleHasKers;
#[doc(hidden)]
pub use crate::natives::client::does_vehicle_have_landing_gear as GetVehicleHasLandingGear;
pub use crate::natives::client::get_vehicle_has_parachute as GetVehicleHasParachute;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_xenon_lights_color as GetVehicleHeadlightsColour;
pub use crate::natives::client::get_vehicle_health_percentage as GetVehicleHealthPercentage;
pub use crate::natives::client::get_vehicle_high_gear as GetVehicleHighGear;
pub use crate::natives::client::get_vehicle_homing_lockon_state as GetVehicleHomingLockonState;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_default_horn_ignore_mods as GetVehicleHornHash;
pub use crate::natives::client::get_vehicle_horn_sound_index as GetVehicleHornSoundIndex;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_flight_nozzle_position as GetVehicleHoverModePercentage;
pub use crate::natives::client::get_vehicle_index_from_entity_index as GetVehicleIndexFromEntityIndex;
pub use crate::natives::client::get_vehicle_indicator_lights as GetVehicleIndicatorLights;
pub use crate::natives::client::get_vehicle_individual_door_lock_status as GetVehicleIndividualDoorLockStatus;
pub use crate::natives::client::get_vehicle_interior_color as GetVehicleInteriorColor;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_interior_color as GetVehicleInteriorColour;
pub use crate::natives::client::get_vehicle_is_mercenary as GetVehicleIsMercenary;
#[doc(hidden)]
pub use crate::natives::client::get_landing_gear_state as GetVehicleLandingGear;
pub use crate::natives::client::get_vehicle_layout_hash as GetVehicleLayoutHash;
pub use crate::natives::client::get_vehicle_light_multiplier as GetVehicleLightMultiplier;
pub use crate::natives::client::get_vehicle_lights_state as GetVehicleLightsState;
pub use crate::natives::client::get_vehicle_livery as GetVehicleLivery;
pub use crate::natives::client::get_vehicle_livery_count as GetVehicleLiveryCount;
pub use crate::natives::client::get_vehicle_lock_on_target as GetVehicleLockOnTarget;
pub use crate::natives::client::get_vehicle_max_braking as GetVehicleMaxBraking;
pub use crate::natives::client::get_vehicle_max_number_of_passengers as GetVehicleMaxNumberOfPassengers;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_estimated_max_speed as GetVehicleMaxSpeed;
pub use crate::natives::client::get_vehicle_max_traction as GetVehicleMaxTraction;
pub use crate::natives::client::get_vehicle_mod as GetVehicleMod;
pub use crate::natives::client::get_vehicle_mod_color_1 as GetVehicleModColor_1;
pub use crate::natives::client::get_vehicle_mod_color_1_name as GetVehicleModColor_1Name;
pub use crate::natives::client::get_vehicle_mod_color_2 as GetVehicleModColor_2;
pub use crate::natives::client::get_vehicle_mod_color_2_name as GetVehicleModColor_2Name;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_mod_identifier_hash as GetVehicleModData;
pub use crate::natives::client::get_vehicle_mod_identifier_hash as GetVehicleModIdentifierHash;
pub use crate::natives::client::get_vehicle_mod_kit as GetVehicleModKit;
pub use crate::natives::client::get_vehicle_mod_kit_type as GetVehicleModKitType;
pub use crate::natives::client::get_vehicle_mod_modifier_value as GetVehicleModModifierValue;
pub use crate::natives::client::get_vehicle_mod_variation as GetVehicleModVariation;
pub use crate::natives::client::get_vehicle_model_acceleration as GetVehicleModelAcceleration;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_model_estimated_agility as GetVehicleModelDownForce;
pub use crate::natives::client::get_vehicle_model_estimated_agility as GetVehicleModelEstimatedAgility;
pub use crate::natives::client::get_vehicle_model_estimated_max_speed as GetVehicleModelEstimatedMaxSpeed;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_model_max_braking_max_mods as GetVehicleModelHandBrake;
pub use crate::natives::client::get_vehicle_model_max_braking as GetVehicleModelMaxBraking;
pub use crate::natives::client::get_vehicle_model_max_braking_max_mods as GetVehicleModelMaxBrakingMaxMods;
pub use crate::natives::client::get_vehicle_model_max_knots as GetVehicleModelMaxKnots;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_model_number_of_seats as GetVehicleModelMaxNumberOfPassengers;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_model_estimated_max_speed as GetVehicleModelMaxSpeed;
pub use crate::natives::client::get_vehicle_model_max_traction as GetVehicleModelMaxTraction;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_model_value as GetVehicleModelMonetaryValue;
#[doc(hidden)]
pub use crate::natives::client::get_boat_vehicle_model_agility as GetVehicleModelMoveResistance;
pub use crate::natives::client::get_vehicle_model_number_of_seats as GetVehicleModelNumberOfSeats;
pub use crate::natives::client::get_vehicle_model_value as GetVehicleModelValue;
pub use crate::natives::client::get_vehicle_neon_lights_colour as GetVehicleNeonLightsColour;
pub use crate::natives::client::get_vehicle_next_gear as GetVehicleNextGear;
pub use crate::natives::client::get_vehicle_node_is_gps_allowed as GetVehicleNodeIsGpsAllowed;
pub use crate::natives::client::get_vehicle_node_is_switched_off as GetVehicleNodeIsSwitchedOff;
pub use crate::natives::client::get_vehicle_node_position as GetVehicleNodePosition;
pub use crate::natives::client::get_vehicle_node_properties as GetVehicleNodeProperties;
pub use crate::natives::client::get_vehicle_number_of_broken_bones as GetVehicleNumberOfBrokenBones;
pub use crate::natives::client::get_vehicle_number_of_broken_off_bones as GetVehicleNumberOfBrokenOffBones;
pub use crate::natives::client::get_vehicle_number_of_passengers as GetVehicleNumberOfPassengers;
pub use crate::natives::client::get_vehicle_number_of_wheels as GetVehicleNumberOfWheels;
pub use crate::natives::client::get_vehicle_number_plate_text as GetVehicleNumberPlateText;
pub use crate::natives::client::get_vehicle_number_plate_text_index as GetVehicleNumberPlateTextIndex;
pub use crate::natives::client::get_vehicle_oil_level as GetVehicleOilLevel;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_lock_on_target as GetVehicleOwner;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_enveff_scale as GetVehiclePaintFade;
pub use crate::natives::client::get_vehicle_ped_is_entering as GetVehiclePedIsEntering;
pub use crate::natives::client::get_vehicle_ped_is_in as GetVehiclePedIsIn;
pub use crate::natives::client::get_vehicle_ped_is_trying_to_enter as GetVehiclePedIsTryingToEnter;
pub use crate::natives::client::get_vehicle_ped_is_using as GetVehiclePedIsUsing;
pub use crate::natives::client::get_vehicle_petrol_tank_health as GetVehiclePetrolTankHealth;
pub use crate::natives::client::get_vehicle_plate_type as GetVehiclePlateType;
pub use crate::natives::client::get_vehicle_recording_id as GetVehicleRecordingId;
pub use crate::natives::client::get_vehicle_roof_livery as GetVehicleRoofLivery;
pub use crate::natives::client::get_vehicle_roof_livery_count as GetVehicleRoofLiveryCount;
pub use crate::natives::client::get_vehicle_steering_angle as GetVehicleSteeringAngle;
pub use crate::natives::client::get_vehicle_steering_scale as GetVehicleSteeringScale;
pub use crate::natives::client::get_vehicle_suspension_bounds as GetVehicleSuspensionBounds;
pub use crate::natives::client::get_vehicle_suspension_height as GetVehicleSuspensionHeight;
pub use crate::natives::client::get_vehicle_throttle_offset as GetVehicleThrottleOffset;
pub use crate::natives::client::get_vehicle_top_speed_modifier as GetVehicleTopSpeedModifier;
pub use crate::natives::client::get_vehicle_trailer_vehicle as GetVehicleTrailerVehicle;
pub use crate::natives::client::get_vehicle_turbo_pressure as GetVehicleTurboPressure;
pub use crate::natives::client::get_vehicle_type as GetVehicleType;
pub use crate::natives::client::get_vehicle_type_raw as GetVehicleTypeRaw;
pub use crate::natives::client::get_vehicle_tyre_smoke_color as GetVehicleTyreSmokeColor;
pub use crate::natives::client::get_vehicle_tyres_can_burst as GetVehicleTyresCanBurst;
pub use crate::natives::client::get_vehicle_waypoint_progress as GetVehicleWaypointProgress;
pub use crate::natives::client::get_vehicle_waypoint_target_point as GetVehicleWaypointTargetPoint;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_weapon_restricted_ammo as GetVehicleWeaponCapacity;
pub use crate::natives::client::get_vehicle_weapon_reload_time as GetVehicleWeaponReloadTime;
pub use crate::natives::client::get_vehicle_weapon_restricted_ammo as GetVehicleWeaponRestrictedAmmo;
pub use crate::natives::client::get_vehicle_wheel_brake_pressure as GetVehicleWheelBrakePressure;
pub use crate::natives::client::get_vehicle_wheel_flags as GetVehicleWheelFlags;
pub use crate::natives::client::get_vehicle_wheel_health as GetVehicleWheelHealth;
pub use crate::natives::client::get_vehicle_wheel_is_powered as GetVehicleWheelIsPowered;
pub use crate::natives::client::get_vehicle_wheel_power as GetVehicleWheelPower;
pub use crate::natives::client::get_vehicle_wheel_rim_collider_size as GetVehicleWheelRimColliderSize;
pub use crate::natives::client::get_vehicle_wheel_rotation_speed as GetVehicleWheelRotationSpeed;
pub use crate::natives::client::get_vehicle_wheel_size as GetVehicleWheelSize;
pub use crate::natives::client::get_vehicle_wheel_speed as GetVehicleWheelSpeed;
pub use crate::natives::client::get_vehicle_wheel_steering_angle as GetVehicleWheelSteeringAngle;
pub use crate::natives::client::get_vehicle_wheel_surface_material as GetVehicleWheelSurfaceMaterial;
pub use crate::natives::client::get_vehicle_wheel_suspension_compression as GetVehicleWheelSuspensionCompression;
pub use crate::natives::client::get_vehicle_wheel_tire_collider_size as GetVehicleWheelTireColliderSize;
pub use crate::natives::client::get_vehicle_wheel_tire_collider_width as GetVehicleWheelTireColliderWidth;
pub use crate::natives::client::get_vehicle_wheel_traction_vector_length as GetVehicleWheelTractionVectorLength;
pub use crate::natives::client::get_vehicle_wheel_type as GetVehicleWheelType;
pub use crate::natives::client::get_vehicle_wheel_width as GetVehicleWheelWidth;
pub use crate::natives::client::get_vehicle_wheel_x_offset as GetVehicleWheelXOffset;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_wheel_y_rotation as GetVehicleWheelXrot;
pub use crate::natives::client::get_vehicle_wheel_y_rotation as GetVehicleWheelYRotation;
pub use crate::natives::client::get_vehicle_wheelie_state as GetVehicleWheelieState;
pub use crate::natives::client::get_vehicle_window_tint as GetVehicleWindowTint;
pub use crate::natives::client::get_vehicle_xenon_lights_color as GetVehicleXenonLightsColor;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_xenon_lights_color as GetVehicleXenonLightsColour;
pub use crate::natives::client::get_vehicle_xenon_lights_custom_color as GetVehicleXenonLightsCustomColor;
pub use crate::natives::client::get_vehicle_xmas_snow_factor as GetVehicleXmasSnowFactor;
pub use crate::natives::client::get_visual_setting_float as GetVisualSettingFloat;
pub use crate::natives::client::get_wanted_level_parole_duration as GetWantedLevelParoleDuration;
pub use crate::natives::client::get_wanted_level_radius as GetWantedLevelRadius;
pub use crate::natives::client::get_wanted_level_threshold as GetWantedLevelThreshold;
pub use crate::natives::client::get_warning_message_title_hash as GetWarningMessageTitleHash;
pub use crate::natives::client::get_water_height as GetWaterHeight;
pub use crate::natives::client::get_water_height_no_waves as GetWaterHeightNoWaves;
pub use crate::natives::client::get_water_quad_alpha as GetWaterQuadAlpha;
pub use crate::natives::client::get_water_quad_at_coords as GetWaterQuadAtCoords;
pub use crate::natives::client::get_water_quad_at_coords_3d as GetWaterQuadAtCoords_3d;
pub use crate::natives::client::get_water_quad_bounds as GetWaterQuadBounds;
pub use crate::natives::client::get_water_quad_count as GetWaterQuadCount;
pub use crate::natives::client::get_water_quad_has_limited_depth as GetWaterQuadHasLimitedDepth;
pub use crate::natives::client::get_water_quad_is_invisible as GetWaterQuadIsInvisible;
pub use crate::natives::client::get_water_quad_level as GetWaterQuadLevel;
pub use crate::natives::client::get_water_quad_no_stencil as GetWaterQuadNoStencil;
pub use crate::natives::client::get_water_quad_type as GetWaterQuadType;
pub use crate::natives::client::get_wave_quad_amplitude as GetWaveQuadAmplitude;
pub use crate::natives::client::get_wave_quad_at_coords as GetWaveQuadAtCoords;
pub use crate::natives::client::get_wave_quad_bounds as GetWaveQuadBounds;
pub use crate::natives::client::get_wave_quad_count as GetWaveQuadCount;
pub use crate::natives::client::get_wave_quad_direction as GetWaveQuadDirection;
#[doc(hidden)]
pub use crate::natives::client::get_deep_ocean_scaler as GetWavesIntensity;
pub use crate::natives::client::get_waypoint_blip_enum_id as GetWaypointBlipEnumId;
pub use crate::natives::client::get_waypoint_distance_along_route as GetWaypointDistanceAlongRoute;
pub use crate::natives::client::get_weapon_accuracy_spread as GetWeaponAccuracySpread;
pub use crate::natives::client::get_weapon_animation_override as GetWeaponAnimationOverride;
pub use crate::natives::client::get_weapon_clip_size as GetWeaponClipSize;
pub use crate::natives::client::get_weapon_component_accuracy_modifier as GetWeaponComponentAccuracyModifier;
pub use crate::natives::client::get_weapon_component_camera_hash as GetWeaponComponentCameraHash;
pub use crate::natives::client::get_weapon_component_clip_size as GetWeaponComponentClipSize;
pub use crate::natives::client::get_weapon_component_damage_modifier as GetWeaponComponentDamageModifier;
pub use crate::natives::client::get_weapon_component_hud_stats as GetWeaponComponentHudStats;
pub use crate::natives::client::get_weapon_component_range_damage_modifier as GetWeaponComponentRangeDamageModifier;
pub use crate::natives::client::get_weapon_component_range_modifier as GetWeaponComponentRangeModifier;
pub use crate::natives::client::get_weapon_component_reticule_hash as GetWeaponComponentReticuleHash;
pub use crate::natives::client::get_weapon_component_type_model as GetWeaponComponentTypeModel;
pub use crate::natives::client::get_weapon_component_variant_extra_component_count as GetWeaponComponentVariantExtraComponentCount;
pub use crate::natives::client::get_weapon_component_variant_extra_component_model as GetWeaponComponentVariantExtraComponentModel;
pub use crate::natives::client::get_weapon_damage as GetWeaponDamage;
pub use crate::natives::client::get_weapon_damage_modifier as GetWeaponDamageModifier;
pub use crate::natives::client::get_weapon_damage_type as GetWeaponDamageType;
#[doc(hidden)]
pub use crate::natives::client::get_weapon_type_from_pickup_type as GetWeaponHashFromPickup;
pub use crate::natives::client::get_weapon_hud_stats as GetWeaponHudStats;
pub use crate::natives::client::get_weapon_object_from_ped as GetWeaponObjectFromPed;
pub use crate::natives::client::get_weapon_object_livery_color as GetWeaponObjectLiveryColor;
pub use crate::natives::client::get_weapon_object_tint_index as GetWeaponObjectTintIndex;
pub use crate::natives::client::get_weapon_recoil_shake_amplitude as GetWeaponRecoilShakeAmplitude;
pub use crate::natives::client::get_weapon_time_between_shots as GetWeaponTimeBetweenShots;
pub use crate::natives::client::get_weapon_tint_count as GetWeaponTintCount;
pub use crate::natives::client::get_weapon_type_from_pickup_type as GetWeaponTypeFromPickupType;
pub use crate::natives::client::get_weapontype_group as GetWeapontypeGroup;
pub use crate::natives::client::get_weapontype_model as GetWeapontypeModel;
pub use crate::natives::client::get_weapontype_slot as GetWeapontypeSlot;
pub use crate::natives::client::get_weather_type_transition as GetWeatherTypeTransition;
pub use crate::natives::client::get_wind_direction as GetWindDirection;
pub use crate::natives::client::get_wind_speed as GetWindSpeed;
pub use crate::natives::client::get_world_coord_from_screen_coord as GetWorldCoordFromScreenCoord;
pub use crate::natives::client::get_world_position_of_entity_bone as GetWorldPositionOfEntityBone;
#[doc(hidden)]
pub use crate::natives::client::get_entity_bone_position_2 as GetWorldPositionOfEntityBone_2;
#[doc(hidden)]
pub use crate::natives::client::get_entity_bone_rotation as GetWorldRotationOfEntityBone;
pub use crate::natives::client::get_zone_at_coords as GetZoneAtCoords;
pub use crate::natives::client::get_zone_from_name_id as GetZoneFromNameId;
pub use crate::natives::client::get_zone_popschedule as GetZonePopschedule;
pub use crate::natives::client::get_zone_scumminess as GetZoneScumminess;
#[doc(hidden)]
pub use crate::natives::client::get_hud_screen_position_from_world_position as Get_2dCoordFrom_3dCoord;
pub use crate::natives::client::give_achievement_to_player as GiveAchievementToPlayer;
pub use crate::natives::client::give_delayed_weapon_to_ped as GiveDelayedWeaponToPed;
pub use crate::natives::client::give_loadout_to_ped as GiveLoadoutToPed;
pub use crate::natives::client::give_ped_helmet as GivePedHelmet;
pub use crate::natives::client::give_ped_nm_message as GivePedNmMessage;
pub use crate::natives::client::give_ped_to_pause_menu as GivePedToPauseMenu;
pub use crate::natives::client::give_player_ragdoll_control as GivePlayerRagdollControl;
pub use crate::natives::client::give_weapon_component_to_ped as GiveWeaponComponentToPed;
pub use crate::natives::client::give_weapon_component_to_weapon_object as GiveWeaponComponentToWeaponObject;
pub use crate::natives::client::give_weapon_object_to_ped as GiveWeaponObjectToPed;
pub use crate::natives::client::give_weapon_to_ped as GiveWeaponToPed;
pub use crate::natives::client::golf_trail_get_max_height as GolfTrailGetMaxHeight;
pub use crate::natives::client::golf_trail_get_visual_control_point as GolfTrailGetVisualControlPoint;
pub use crate::natives::client::golf_trail_set_colour as GolfTrailSetColour;
pub use crate::natives::client::golf_trail_set_enabled as GolfTrailSetEnabled;
pub use crate::natives::client::golf_trail_set_facing as GolfTrailSetFacing;
pub use crate::natives::client::golf_trail_set_fixed_control_point as GolfTrailSetFixedControlPoint;
pub use crate::natives::client::golf_trail_set_path as GolfTrailSetPath;
pub use crate::natives::client::golf_trail_set_radius as GolfTrailSetRadius;
pub use crate::natives::client::golf_trail_set_shader_params as GolfTrailSetShaderParams;
pub use crate::natives::client::golf_trail_set_tessellation as GolfTrailSetTessellation;
pub use crate::natives::client::grass_lod_reset_script_areas as GrassLodResetScriptAreas;
pub use crate::natives::client::grass_lod_shrink_script_areas as GrassLodShrinkScriptAreas;
pub use crate::natives::client::hard_attach_cam_to_entity as HardAttachCamToEntity;
pub use crate::natives::client::hard_attach_cam_to_ped_bone as HardAttachCamToPedBone;
pub use crate::natives::client::has_achievement_been_passed as HasAchievementBeenPassed;
pub use crate::natives::client::has_action_mode_asset_loaded as HasActionModeAssetLoaded;
pub use crate::natives::client::has_additional_text_loaded as HasAdditionalTextLoaded;
pub use crate::natives::client::has_anim_dict_loaded as HasAnimDictLoaded;
pub use crate::natives::client::has_anim_event_fired as HasAnimEventFired;
pub use crate::natives::client::has_anim_set_loaded as HasAnimSetLoaded;
pub use crate::natives::client::has_async_install_finished as HasAsyncInstallFinished;
#[doc(hidden)]
pub use crate::natives::client::network_is_cloud_background_script_request_pending as HasBgScriptBeenDownloaded;
pub use crate::natives::client::has_bullet_impacted_in_area as HasBulletImpactedInArea;
pub use crate::natives::client::has_bullet_impacted_in_box as HasBulletImpactedInBox;
pub use crate::natives::client::has_button_combination_just_been_entered as HasButtonCombinationJustBeenEntered;
pub use crate::natives::client::has_cheat_string_just_been_entered as HasCheatStringJustBeenEntered;
pub use crate::natives::client::has_clip_set_loaded as HasClipSetLoaded;
pub use crate::natives::client::has_closest_object_of_type_been_broken as HasClosestObjectOfTypeBeenBroken;
pub use crate::natives::client::has_closest_object_of_type_been_completely_destroyed as HasClosestObjectOfTypeBeenCompletelyDestroyed;
pub use crate::natives::client::has_cloud_requests_finished as HasCloudRequestsFinished;
pub use crate::natives::client::has_collision_for_model_loaded as HasCollisionForModelLoaded;
pub use crate::natives::client::has_collision_loaded_around_entity as HasCollisionLoadedAroundEntity;
pub use crate::natives::client::has_cut_file_loaded as HasCutFileLoaded;
pub use crate::natives::client::has_cutscene_cut_this_frame as HasCutsceneCutThisFrame;
pub use crate::natives::client::has_cutscene_finished as HasCutsceneFinished;
pub use crate::natives::client::has_cutscene_loaded as HasCutsceneLoaded;
pub use crate::natives::client::has_director_mode_been_triggered as HasDirectorModeBeenTriggered;
pub use crate::natives::client::has_entity_anim_finished as HasEntityAnimFinished;
pub use crate::natives::client::has_entity_been_damaged_by_any_object as HasEntityBeenDamagedByAnyObject;
pub use crate::natives::client::has_entity_been_damaged_by_any_ped as HasEntityBeenDamagedByAnyPed;
pub use crate::natives::client::has_entity_been_damaged_by_any_vehicle as HasEntityBeenDamagedByAnyVehicle;
pub use crate::natives::client::has_entity_been_damaged_by_entity as HasEntityBeenDamagedByEntity;
pub use crate::natives::client::has_entity_been_damaged_by_weapon as HasEntityBeenDamagedByWeapon;
pub use crate::natives::client::has_entity_clear_los_to_entity as HasEntityClearLosToEntity;
pub use crate::natives::client::has_entity_clear_los_to_entity_in_front as HasEntityClearLosToEntityInFront;
pub use crate::natives::client::has_entity_clear_los_to_entity_2 as HasEntityClearLosToEntity_2;
pub use crate::natives::client::has_entity_collided_with_anything as HasEntityCollidedWithAnything;
pub use crate::natives::client::has_filled_vehicle_population as HasFilledVehiclePopulation;
pub use crate::natives::client::has_force_cleanup_occurred as HasForceCleanupOccurred;
#[doc(hidden)]
pub use crate::natives::client::has_scaleform_script_hud_movie_loaded as HasHudScaleformLoaded;
pub use crate::natives::client::has_loaded_mp_data_set as HasLoadedMpDataSet;
pub use crate::natives::client::has_loaded_sp_data_set as HasLoadedSpDataSet;
pub use crate::natives::client::has_menu_layout_changed_event_occurred as HasMenuLayoutChangedEventOccurred;
pub use crate::natives::client::has_minimap_overlay_loaded as HasMinimapOverlayLoaded;
pub use crate::natives::client::has_model_loaded as HasModelLoaded;
#[doc(hidden)]
pub use crate::natives::client::is_mp_gamer_tag_movie_active as HasMpGamerTag;
#[doc(hidden)]
pub use crate::natives::client::is_updating_mp_gamer_tag_name_and_crew_details as HasMpGamerTagCrewFlagsSet;
#[doc(hidden)]
pub use crate::natives::client::is_updating_mp_gamer_tag_name_and_crew_details as HasMpGamerTag_2;
#[doc(hidden)]
pub use crate::natives::client::has_loaded_mp_data_set as HasMultiplayerAudioDataLoaded;
#[doc(hidden)]
pub use crate::natives::client::has_loaded_sp_data_set as HasMultiplayerAudioDataUnloaded;
pub use crate::natives::client::has_named_ptfx_asset_loaded as HasNamedPtfxAssetLoaded;
#[doc(hidden)]
pub use crate::natives::client::has_scaleform_movie_filename_loaded as HasNamedScaleformMovieLoaded;
pub use crate::natives::client::has_network_time_started as HasNetworkTimeStarted;
pub use crate::natives::client::has_object_been_broken as HasObjectBeenBroken;
pub use crate::natives::client::has_ped_been_damaged_by_weapon as HasPedBeenDamagedByWeapon;
pub use crate::natives::client::has_ped_got_weapon as HasPedGotWeapon;
pub use crate::natives::client::has_ped_got_weapon_component as HasPedGotWeaponComponent;
pub use crate::natives::client::has_ped_head_blend_finished as HasPedHeadBlendFinished;
pub use crate::natives::client::has_ped_preload_prop_data_finished as HasPedPreloadPropDataFinished;
pub use crate::natives::client::has_ped_preload_variation_data_finished as HasPedPreloadVariationDataFinished;
pub use crate::natives::client::has_ped_received_event as HasPedReceivedEvent;
pub use crate::natives::client::has_pedheadshot_img_upload_failed as HasPedheadshotImgUploadFailed;
pub use crate::natives::client::has_pedheadshot_img_upload_succeeded as HasPedheadshotImgUploadSucceeded;
pub use crate::natives::client::has_pickup_been_collected as HasPickupBeenCollected;
pub use crate::natives::client::has_player_been_shot_by_cop as HasPlayerBeenShotByCop;
pub use crate::natives::client::has_player_been_spotted_in_stolen_vehicle as HasPlayerBeenSpottedInStolenVehicle;
pub use crate::natives::client::has_player_damaged_at_least_one_non_animal_ped as HasPlayerDamagedAtLeastOneNonAnimalPed;
pub use crate::natives::client::has_player_damaged_at_least_one_ped as HasPlayerDamagedAtLeastOnePed;
pub use crate::natives::client::has_player_left_the_world as HasPlayerLeftTheWorld;
#[doc(hidden)]
pub use crate::natives::client::update_player_teleport as HasPlayerTeleportFinished;
pub use crate::natives::client::has_preload_mods_finished as HasPreloadModsFinished;
pub use crate::natives::client::has_ptfx_asset_loaded as HasPtfxAssetLoaded;
pub use crate::natives::client::has_resumed_from_suspend as HasResumedFromSuspend;
pub use crate::natives::client::has_scaleform_container_movie_loaded_into_parent as HasScaleformContainerMovieLoadedIntoParent;
pub use crate::natives::client::has_scaleform_movie_filename_loaded as HasScaleformMovieFilenameLoaded;
pub use crate::natives::client::has_scaleform_movie_loaded as HasScaleformMovieLoaded;
pub use crate::natives::client::has_scaleform_movie_named_loaded as HasScaleformMovieNamedLoaded;
pub use crate::natives::client::has_scaleform_script_hud_movie_loaded as HasScaleformScriptHudMovieLoaded;
pub use crate::natives::client::has_script_loaded as HasScriptLoaded;
pub use crate::natives::client::has_script_with_name_hash_loaded as HasScriptWithNameHashLoaded;
pub use crate::natives::client::has_sound_finished as HasSoundFinished;
pub use crate::natives::client::has_stealth_mode_asset_loaded as HasStealthModeAssetLoaded;
#[doc(hidden)]
pub use crate::natives::client::have_all_streaming_requests_completed as HasStreamedPedAssetsLoaded;
#[doc(hidden)]
pub use crate::natives::client::has_script_with_name_hash_loaded as HasStreamedScriptLoaded;
pub use crate::natives::client::has_streamed_texture_dict_loaded as HasStreamedTextureDictLoaded;
pub use crate::natives::client::has_this_additional_text_loaded as HasThisAdditionalTextLoaded;
pub use crate::natives::client::has_this_cutscene_loaded as HasThisCutsceneLoaded;
#[doc(hidden)]
pub use crate::natives::client::network_is_tunable_cloud_request_pending as HasTunablesBeenDownloaded;
pub use crate::natives::client::has_vehicle_asset_loaded as HasVehicleAssetLoaded;
#[doc(hidden)]
pub use crate::natives::client::does_vehicle_have_crew_emblem as HasVehicleGotDecal;
pub use crate::natives::client::has_vehicle_got_projectile_attached as HasVehicleGotProjectileAttached;
#[doc(hidden)]
pub use crate::natives::client::get_can_vehicle_jump as HasVehicleJumpingAbility;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_has_kers as HasVehicleKersBoost;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_has_parachute as HasVehicleParachute;
pub use crate::natives::client::has_vehicle_phone_explosive_device as HasVehiclePhoneExplosiveDevice;
pub use crate::natives::client::has_vehicle_recording_been_loaded as HasVehicleRecordingBeenLoaded;
#[doc(hidden)]
pub use crate::natives::client::get_has_rocket_boost as HasVehicleRocketBoost;
pub use crate::natives::client::has_weapon_asset_loaded as HasWeaponAssetLoaded;
pub use crate::natives::client::has_weapon_got_weapon_component as HasWeaponGotWeaponComponent;
pub use crate::natives::client::has_weapon_reloading_in_vehicle as HasWeaponReloadingInVehicle;
pub use crate::natives::client::have_all_streaming_requests_completed as HaveAllStreamingRequestsCompleted;
pub use crate::natives::client::have_credits_reached_end as HaveCreditsReachedEnd;
pub use crate::natives::client::have_vehicle_mods_streamed_in as HaveVehicleModsStreamedIn;
pub use crate::natives::client::hide_area_and_vehicle_name_this_frame as HideAreaAndVehicleNameThisFrame;
pub use crate::natives::client::hide_help_text_this_frame as HideHelpTextThisFrame;
pub use crate::natives::client::hide_hud_and_radar_this_frame as HideHudAndRadarThisFrame;
pub use crate::natives::client::hide_hud_component_this_frame as HideHudComponentThisFrame;
#[doc(hidden)]
pub use crate::natives::client::thefeed_hide_this_frame as HideHudNotificationsThisFrame;
pub use crate::natives::client::hide_loading_on_fade_this_frame as HideLoadingOnFadeThisFrame;
#[doc(hidden)]
pub use crate::natives::client::enable_exterior_cull_model_this_frame as HideMapObjectThisFrame;
pub use crate::natives::client::hide_minimap_exterior_map_this_frame as HideMinimapExteriorMapThisFrame;
pub use crate::natives::client::hide_minimap_interior_map_this_frame as HideMinimapInteriorMapThisFrame;
pub use crate::natives::client::hide_number_on_blip as HideNumberOnBlip;
pub use crate::natives::client::hide_ped_blood_damage_by_zone as HidePedBloodDamageByZone;
pub use crate::natives::client::hide_ped_weapon_for_scripted_cutscene as HidePedWeaponForScriptedCutscene;
#[doc(hidden)]
pub use crate::natives::client::hide_portable_pickup_when_detached as HidePickup;
pub use crate::natives::client::hide_portable_pickup_when_detached as HidePortablePickupWhenDetached;
pub use crate::natives::client::hide_scripted_hud_component_this_frame as HideScriptedHudComponentThisFrame;
#[doc(hidden)]
pub use crate::natives::client::set_ped_ai_blip_has_cone as HideSpecialAbilityLockonOperation;
pub use crate::natives::client::hide_vehicle_tombstone as HideVehicleTombstone;
#[doc(hidden)]
pub use crate::natives::client::render_fake_pickup_glow as HighlightPlacementCoords;
pub use crate::natives::client::hint_ambient_audio_bank as HintAmbientAudioBank;
pub use crate::natives::client::hint_mission_audio_bank as HintMissionAudioBank;
pub use crate::natives::client::hint_script_audio_bank as HintScriptAudioBank;
pub use crate::natives::client::hired_limo as HiredLimo;
pub use crate::natives::client::hud_display_loading_screen_tips as HudDisplayLoadingScreenTips;
pub use crate::natives::client::hud_force_weapon_wheel as HudForceWeaponWheel;
pub use crate::natives::client::hud_set_weapon_wheel_top_slot as HudSetWeaponWheelTopSlot;
pub use crate::natives::client::hud_weapon_wheel_get_selected_hash as HudWeaponWheelGetSelectedHash;
pub use crate::natives::client::hud_weapon_wheel_get_slot_hash as HudWeaponWheelGetSlotHash;
pub use crate::natives::client::hud_weapon_wheel_ignore_control_input as HudWeaponWheelIgnoreControlInput;
pub use crate::natives::client::hud_weapon_wheel_ignore_selection as HudWeaponWheelIgnoreSelection;
#[doc(hidden)]
pub use crate::natives::client::hud_set_weapon_wheel_top_slot as HudWeaponWheelSetSlotHash;
pub use crate::natives::client::ignore_menu_preference_for_bonnet_camera_this_update as IgnoreMenuPreferenceForBonnetCameraThisUpdate;
pub use crate::natives::client::ignore_next_restart as IgnoreNextRestart;
pub use crate::natives::client::init_creator_budget as InitCreatorBudget;
pub use crate::natives::client::init_shop_ped_component as InitShopPedComponent;
pub use crate::natives::client::init_shop_ped_prop as InitShopPedProp;
pub use crate::natives::client::init_synch_scene_audio_with_entity as InitSynchSceneAudioWithEntity;
pub use crate::natives::client::init_synch_scene_audio_with_position as InitSynchSceneAudioWithPosition;
pub use crate::natives::client::instantly_fill_ped_population as InstantlyFillPedPopulation;
pub use crate::natives::client::instantly_fill_vehicle_population as InstantlyFillVehiclePopulation;
pub use crate::natives::client::int_to_participantindex as IntToParticipantindex;
pub use crate::natives::client::int_to_playerindex as IntToPlayerindex;
pub use crate::natives::client::interpolate_cam_with_params as InterpolateCamWithParams;
pub use crate::natives::client::interrupt_conversation as InterruptConversation;
pub use crate::natives::client::interrupt_conversation_and_pause as InterruptConversationAndPause;
pub use crate::natives::client::invalidate_idle_cam as InvalidateIdleCam;
pub use crate::natives::client::invalidate_vehicle_idle_cam as InvalidateVehicleIdleCam;
pub use crate::natives::client::is_ace_allowed as IsAceAllowed;
#[doc(hidden)]
pub use crate::natives::client::set_ped_ai_blip_forced_on as IsAiBlipAlwaysShown;
pub use crate::natives::client::is_aim_cam_active as IsAimCamActive;
pub use crate::natives::client::is_aim_cam_third_person_active as IsAimCamThirdPersonActive;
#[doc(hidden)]
pub use crate::natives::client::is_any_air_defense_zone_inside_sphere as IsAirDefenseZoneInsideSphere;
pub use crate::natives::client::is_alarm_playing as IsAlarmPlaying;
pub use crate::natives::client::is_allowed_independent_camera_modes as IsAllowedIndependentCameraModes;
pub use crate::natives::client::is_ambient_speech_disabled as IsAmbientSpeechDisabled;
pub use crate::natives::client::is_ambient_speech_playing as IsAmbientSpeechPlaying;
pub use crate::natives::client::is_ambient_zone_enabled as IsAmbientZoneEnabled;
pub use crate::natives::client::is_an_entity as IsAnEntity;
pub use crate::natives::client::is_animal_vocalization_playing as IsAnimalVocalizationPlaying;
pub use crate::natives::client::is_any_air_defense_zone_inside_sphere as IsAnyAirDefenseZoneInsideSphere;
pub use crate::natives::client::is_any_entity_attached_to_handler_frame as IsAnyEntityAttachedToHandlerFrame;
pub use crate::natives::client::is_any_entity_entirely_inside_garage as IsAnyEntityEntirelyInsideGarage;
pub use crate::natives::client::is_any_hostile_ped_near_point as IsAnyHostilePedNearPoint;
pub use crate::natives::client::is_any_object_near_point as IsAnyObjectNearPoint;
#[doc(hidden)]
pub use crate::natives::client::is_any_ped_rappelling_from_heli as IsAnyPassengerRappelingFromVehicle;
pub use crate::natives::client::is_any_ped_near_point as IsAnyPedNearPoint;
pub use crate::natives::client::is_any_ped_rappelling_from_heli as IsAnyPedRappellingFromHeli;
pub use crate::natives::client::is_any_ped_shooting_in_area as IsAnyPedShootingInArea;
pub use crate::natives::client::is_any_positional_speech_playing as IsAnyPositionalSpeechPlaying;
pub use crate::natives::client::is_any_speech_playing as IsAnySpeechPlaying;
pub use crate::natives::client::is_any_vehicle_near_point as IsAnyVehicleNearPoint;
#[doc(hidden)]
pub use crate::natives::client::are_any_vehicle_seats_free as IsAnyVehicleSeatEmpty;
pub use crate::natives::client::is_area_occupied as IsAreaOccupied;
pub use crate::natives::client::is_audio_scene_active as IsAudioSceneActive;
pub use crate::natives::client::is_aussie_version as IsAussieVersion;
pub use crate::natives::client::is_auto_save_in_progress as IsAutoSaveInProgress;
pub use crate::natives::client::is_big_vehicle as IsBigVehicle;
pub use crate::natives::client::is_bigmap_active as IsBigmapActive;
pub use crate::natives::client::is_bigmap_full as IsBigmapFull;
pub use crate::natives::client::is_bit_set as IsBitSet;
pub use crate::natives::client::is_blip_flashing as IsBlipFlashing;
pub use crate::natives::client::is_blip_on_minimap as IsBlipOnMinimap;
pub use crate::natives::client::is_blip_short_range as IsBlipShortRange;
pub use crate::natives::client::is_boat_anchored as IsBoatAnchored;
#[doc(hidden)]
pub use crate::natives::client::is_boat_anchored as IsBoatAnchoredAndFrozen;
pub use crate::natives::client::is_bonnet_cinematic_cam_rendering as IsBonnetCinematicCamRendering;
pub use crate::natives::client::is_bullet_in_angled_area as IsBulletInAngledArea;
pub use crate::natives::client::is_bullet_in_area as IsBulletInArea;
pub use crate::natives::client::is_bullet_in_box as IsBulletInBox;
pub use crate::natives::client::is_cam_active as IsCamActive;
pub use crate::natives::client::is_cam_interpolating as IsCamInterpolating;
pub use crate::natives::client::is_cam_playing_anim as IsCamPlayingAnim;
pub use crate::natives::client::is_cam_rendering as IsCamRendering;
pub use crate::natives::client::is_cam_shaking as IsCamShaking;
pub use crate::natives::client::is_cam_spline_paused as IsCamSplinePaused;
#[doc(hidden)]
pub use crate::natives::client::does_cargobob_have_pick_up_rope as IsCargobobHookActive;
#[doc(hidden)]
pub use crate::natives::client::does_cargobob_have_pickup_magnet as IsCargobobMagnetActive;
#[doc(hidden)]
pub use crate::natives::client::is_cinematic_cam_input_active as IsCinematicCamActive;
pub use crate::natives::client::is_cinematic_cam_input_active as IsCinematicCamInputActive;
pub use crate::natives::client::is_cinematic_cam_rendering as IsCinematicCamRendering;
pub use crate::natives::client::is_cinematic_cam_shaking as IsCinematicCamShaking;
pub use crate::natives::client::is_cinematic_idle_cam_rendering as IsCinematicIdleCamRendering;
pub use crate::natives::client::is_cinematic_shot_active as IsCinematicShotActive;
pub use crate::natives::client::is_collision_marked_outside as IsCollisionMarkedOutside;
pub use crate::natives::client::is_colshape_circle as IsColshapeCircle;
pub use crate::natives::client::is_colshape_cuboid as IsColshapeCuboid;
pub use crate::natives::client::is_colshape_cylinder as IsColshapeCylinder;
pub use crate::natives::client::is_colshape_entity_type_set as IsColshapeEntityTypeSet;
pub use crate::natives::client::is_colshape_polygon as IsColshapePolygon;
pub use crate::natives::client::is_colshape_rectangle as IsColshapeRectangle;
pub use crate::natives::client::is_colshape_sphere as IsColshapeSphere;
pub use crate::natives::client::is_command_line_benchmark_value_set as IsCommandLineBenchmarkValueSet;
pub use crate::natives::client::is_commerce_data_valid as IsCommerceDataValid;
pub use crate::natives::client::is_commerce_store_open as IsCommerceStoreOpen;
pub use crate::natives::client::is_content_item_locked as IsContentItemLocked;
pub use crate::natives::client::is_control_enabled as IsControlEnabled;
pub use crate::natives::client::is_control_just_pressed as IsControlJustPressed;
pub use crate::natives::client::is_control_just_released as IsControlJustReleased;
pub use crate::natives::client::is_control_pressed as IsControlPressed;
pub use crate::natives::client::is_control_released as IsControlReleased;
pub use crate::natives::client::is_conversation_ped_dead as IsConversationPedDead;
pub use crate::natives::client::is_cop_ped_in_area_3d as IsCopPedInArea_3d;
pub use crate::natives::client::is_cop_vehicle_in_area_3d as IsCopVehicleInArea_3d;
pub use crate::natives::client::is_cutscene_active as IsCutsceneActive;
pub use crate::natives::client::is_cutscene_playback_flag_set as IsCutscenePlaybackFlagSet;
pub use crate::natives::client::is_cutscene_playing as IsCutscenePlaying;
pub use crate::natives::client::is_damage_tracker_active_on_network_id as IsDamageTrackerActiveOnNetworkId;
pub use crate::natives::client::is_damage_tracker_active_on_player as IsDamageTrackerActiveOnPlayer;
pub use crate::natives::client::is_decal_alive as IsDecalAlive;
pub use crate::natives::client::is_disabled_control_just_pressed as IsDisabledControlJustPressed;
pub use crate::natives::client::is_disabled_control_just_released as IsDisabledControlJustReleased;
pub use crate::natives::client::is_disabled_control_pressed as IsDisabledControlPressed;
pub use crate::natives::client::is_disabled_control_released as IsDisabledControlReleased;
pub use crate::natives::client::is_disabled_raw_key_down as IsDisabledRawKeyDown;
pub use crate::natives::client::is_disabled_raw_key_pressed as IsDisabledRawKeyPressed;
pub use crate::natives::client::is_disabled_raw_key_released as IsDisabledRawKeyReleased;
pub use crate::natives::client::is_disabled_raw_key_up as IsDisabledRawKeyUp;
#[doc(hidden)]
pub use crate::natives::client::is_content_item_locked as IsDlcDataEmpty;
pub use crate::natives::client::is_dlc_present as IsDlcPresent;
pub use crate::natives::client::is_dlc_vehicle_mod as IsDlcVehicleMod;
pub use crate::natives::client::is_door_closed as IsDoorClosed;
pub use crate::natives::client::is_door_registered_with_system as IsDoorRegisteredWithSystem;
pub use crate::natives::client::is_driveby_task_underneath_driving_task as IsDrivebyTaskUnderneathDrivingTask;
pub use crate::natives::client::is_dui_available as IsDuiAvailable;
pub use crate::natives::client::is_duplicity_version as IsDuplicityVersion;
pub use crate::natives::client::is_durango_version as IsDurangoVersion;
#[doc(hidden)]
pub use crate::natives::client::is_entity_ghosted_to_local_player as IsEntityAGhost;
pub use crate::natives::client::is_entity_a_mission_entity as IsEntityAMissionEntity;
pub use crate::natives::client::is_entity_a_ped as IsEntityAPed;
pub use crate::natives::client::is_entity_a_vehicle as IsEntityAVehicle;
pub use crate::natives::client::is_entity_an_object as IsEntityAnObject;
pub use crate::natives::client::is_entity_at_coord as IsEntityAtCoord;
pub use crate::natives::client::is_entity_at_entity as IsEntityAtEntity;
pub use crate::natives::client::is_entity_attached as IsEntityAttached;
pub use crate::natives::client::is_entity_attached_to_any_object as IsEntityAttachedToAnyObject;
pub use crate::natives::client::is_entity_attached_to_any_ped as IsEntityAttachedToAnyPed;
pub use crate::natives::client::is_entity_attached_to_any_vehicle as IsEntityAttachedToAnyVehicle;
pub use crate::natives::client::is_entity_attached_to_entity as IsEntityAttachedToEntity;
pub use crate::natives::client::is_entity_attached_to_handler_frame as IsEntityAttachedToHandlerFrame;
pub use crate::natives::client::is_entity_dead as IsEntityDead;
pub use crate::natives::client::is_entity_focus as IsEntityFocus;
pub use crate::natives::client::is_entity_ghosted_to_local_player as IsEntityGhostedToLocalPlayer;
pub use crate::natives::client::is_entity_in_air as IsEntityInAir;
pub use crate::natives::client::is_entity_in_angled_area as IsEntityInAngledArea;
pub use crate::natives::client::is_entity_in_area as IsEntityInArea;
pub use crate::natives::client::is_entity_in_water as IsEntityInWater;
pub use crate::natives::client::is_entity_in_zone as IsEntityInZone;
pub use crate::natives::client::is_entity_occluded as IsEntityOccluded;
pub use crate::natives::client::is_entity_on_fire as IsEntityOnFire;
pub use crate::natives::client::is_entity_on_screen as IsEntityOnScreen;
pub use crate::natives::client::is_entity_playing_anim as IsEntityPlayingAnim;
pub use crate::natives::client::is_entity_position_frozen as IsEntityPositionFrozen;
pub use crate::natives::client::is_entity_static as IsEntityStatic;
pub use crate::natives::client::is_entity_touching_entity as IsEntityTouchingEntity;
pub use crate::natives::client::is_entity_touching_model as IsEntityTouchingModel;
pub use crate::natives::client::is_entity_upright as IsEntityUpright;
pub use crate::natives::client::is_entity_upsidedown as IsEntityUpsidedown;
pub use crate::natives::client::is_entity_visible as IsEntityVisible;
pub use crate::natives::client::is_entity_visible_to_script as IsEntityVisibleToScript;
pub use crate::natives::client::is_entity_waiting_for_world_collision as IsEntityWaitingForWorldCollision;
pub use crate::natives::client::is_entry_point_for_seat_clear as IsEntryPointForSeatClear;
pub use crate::natives::client::is_explosion_active_in_area as IsExplosionActiveInArea;
pub use crate::natives::client::is_explosion_in_angled_area as IsExplosionInAngledArea;
pub use crate::natives::client::is_explosion_in_area as IsExplosionInArea;
pub use crate::natives::client::is_explosion_in_sphere as IsExplosionInSphere;
pub use crate::natives::client::is_first_person_aim_cam_active as IsFirstPersonAimCamActive;
pub use crate::natives::client::is_flash_light_on as IsFlashLightOn;
pub use crate::natives::client::is_floating_help_text_on_screen as IsFloatingHelpTextOnScreen;
pub use crate::natives::client::is_follow_ped_cam_active as IsFollowPedCamActive;
pub use crate::natives::client::is_follow_vehicle_cam_active as IsFollowVehicleCamActive;
pub use crate::natives::client::is_frontend_fading as IsFrontendFading;
pub use crate::natives::client::is_frontend_ready_for_control as IsFrontendReadyForControl;
pub use crate::natives::client::is_game_enhanced_version as IsGameEnhancedVersion;
pub use crate::natives::client::is_game_in_control_of_music as IsGameInControlOfMusic;
#[doc(hidden)]
pub use crate::natives::client::should_use_metric_measurements as IsGameUsingMetricMeasurementSystem;
pub use crate::natives::client::is_gameplay_cam_looking_behind as IsGameplayCamLookingBehind;
pub use crate::natives::client::is_gameplay_cam_rendering as IsGameplayCamRendering;
pub use crate::natives::client::is_gameplay_cam_shaking as IsGameplayCamShaking;
pub use crate::natives::client::is_gameplay_hint_active as IsGameplayHintActive;
pub use crate::natives::client::is_garage_empty as IsGarageEmpty;
pub use crate::natives::client::is_handler_frame_above_container as IsHandlerFrameAboveContainer;
#[doc(hidden)]
pub use crate::natives::client::get_is_left_vehicle_headlight_damaged as IsHeadlightLBroken;
#[doc(hidden)]
pub use crate::natives::client::get_is_right_vehicle_headlight_damaged as IsHeadlightRBroken;
pub use crate::natives::client::is_heli_landing_area_blocked as IsHeliLandingAreaBlocked;
pub use crate::natives::client::is_heli_part_broken as IsHeliPartBroken;
pub use crate::natives::client::is_help_message_being_displayed as IsHelpMessageBeingDisplayed;
pub use crate::natives::client::is_help_message_fading_out as IsHelpMessageFadingOut;
pub use crate::natives::client::is_help_message_on_screen as IsHelpMessageOnScreen;
pub use crate::natives::client::is_horn_active as IsHornActive;
pub use crate::natives::client::is_hovering_over_mission_creator_blip as IsHoveringOverMissionCreatorBlip;
pub use crate::natives::client::is_hud_component_active as IsHudComponentActive;
pub use crate::natives::client::is_hud_hidden as IsHudHidden;
pub use crate::natives::client::is_hud_preference_switched_on as IsHudPreferenceSwitchedOn;
pub use crate::natives::client::is_in_itemset as IsInItemset;
#[doc(hidden)]
pub use crate::natives::client::loadingscreen_set_load_freemode_with_event_name as IsInLoadingScreen;
pub use crate::natives::client::is_in_power_saving_mode as IsInPowerSavingMode;
pub use crate::natives::client::is_in_vehicle_cam_disabled as IsInVehicleCamDisabled;
pub use crate::natives::client::is_incident_valid as IsIncidentValid;
#[doc(hidden)]
pub use crate::natives::client::is_using_keyboard as IsInputDisabled;
#[doc(hidden)]
pub use crate::natives::client::is_using_keyboard_2 as IsInputJustDisabled;
pub use crate::natives::client::is_interior_capped as IsInteriorCapped;
pub use crate::natives::client::is_interior_disabled as IsInteriorDisabled;
pub use crate::natives::client::is_interior_entity_set_active as IsInteriorEntitySetActive;
#[doc(hidden)]
pub use crate::natives::client::is_interior_entity_set_active as IsInteriorPropEnabled;
pub use crate::natives::client::is_interior_ready as IsInteriorReady;
pub use crate::natives::client::is_interior_rendering_disabled as IsInteriorRenderingDisabled;
pub use crate::natives::client::is_interior_scene as IsInteriorScene;
pub use crate::natives::client::is_ipl_active as IsIplActive;
pub use crate::natives::client::is_itemset_valid as IsItemsetValid;
pub use crate::natives::client::is_japanese_version as IsJapaneseVersion;
#[doc(hidden)]
pub use crate::natives::client::busyspinner_is_on as IsLoadingPromptBeingDisplayed;
pub use crate::natives::client::is_look_inverted as IsLookInverted;
#[doc(hidden)]
pub use crate::natives::client::is_warning_message_active as IsMedicalDisabled;
pub use crate::natives::client::is_memory_card_in_use as IsMemoryCardInUse;
pub use crate::natives::client::is_message_being_displayed as IsMessageBeingDisplayed;
pub use crate::natives::client::is_minigame_in_progress as IsMinigameInProgress;
#[doc(hidden)]
pub use crate::natives::client::get_minimap_fow_coordinate_is_revealed as IsMinimapAreaRevealed;
#[doc(hidden)]
pub use crate::natives::client::is_pausemap_in_interior_mode as IsMinimapInInterior;
pub use crate::natives::client::is_minimap_rendering as IsMinimapRendering;
pub use crate::natives::client::is_mission_complete_playing as IsMissionCompletePlaying;
pub use crate::natives::client::is_mission_complete_ready_for_ui as IsMissionCompleteReadyForUi;
pub use crate::natives::client::is_mission_creator_blip as IsMissionCreatorBlip;
pub use crate::natives::client::is_mission_news_story_unlocked as IsMissionNewsStoryUnlocked;
pub use crate::natives::client::is_mission_train as IsMissionTrain;
pub use crate::natives::client::is_mobile_interference_active as IsMobileInterferenceActive;
pub use crate::natives::client::is_mobile_phone_call_ongoing as IsMobilePhoneCallOngoing;
pub use crate::natives::client::is_mobile_phone_radio_active as IsMobilePhoneRadioActive;
pub use crate::natives::client::is_model_a_ped as IsModelAPed;
pub use crate::natives::client::is_model_a_vehicle as IsModelAVehicle;
pub use crate::natives::client::is_model_in_cdimage as IsModelInCdimage;
pub use crate::natives::client::is_model_valid as IsModelValid;
pub use crate::natives::client::is_mounted_weapon_task_underneath_driving_task as IsMountedWeaponTaskUnderneathDrivingTask;
#[doc(hidden)]
pub use crate::natives::client::is_mouse_rolled_over_instructional_buttons as IsMouseCursorAboveInstructionalButtons;
pub use crate::natives::client::is_mouse_rolled_over_instructional_buttons as IsMouseRolledOverInstructionalButtons;
pub use crate::natives::client::is_move_blend_ratio_running as IsMoveBlendRatioRunning;
pub use crate::natives::client::is_move_blend_ratio_sprinting as IsMoveBlendRatioSprinting;
pub use crate::natives::client::is_move_blend_ratio_still as IsMoveBlendRatioStill;
pub use crate::natives::client::is_move_blend_ratio_walking as IsMoveBlendRatioWalking;
pub use crate::natives::client::is_mp_gamer_tag_active as IsMpGamerTagActive;
pub use crate::natives::client::is_mp_gamer_tag_free as IsMpGamerTagFree;
pub use crate::natives::client::is_mp_gamer_tag_movie_active as IsMpGamerTagMovieActive;
pub use crate::natives::client::is_multiplayer_chat_active as IsMultiplayerChatActive;
pub use crate::natives::client::is_music_oneshot_playing as IsMusicOneshotPlaying;
pub use crate::natives::client::is_named_rendertarget_linked as IsNamedRendertargetLinked;
pub use crate::natives::client::is_named_rendertarget_registered as IsNamedRendertargetRegistered;
pub use crate::natives::client::is_navigating_menu_content as IsNavigatingMenuContent;
pub use crate::natives::client::is_navmesh_loaded_in_area as IsNavmeshLoadedInArea;
pub use crate::natives::client::is_navmesh_required_region_owned_by_any_thread as IsNavmeshRequiredRegionOwnedByAnyThread;
pub use crate::natives::client::is_network_id_owned_by_participant as IsNetworkIdOwnedByParticipant;
pub use crate::natives::client::is_network_loading_scene as IsNetworkLoadingScene;
#[doc(hidden)]
pub use crate::natives::client::network_apply_voice_proximity_override as IsNetworkVehicleBeenDamagedByAnyObject;
pub use crate::natives::client::is_new_load_scene_active as IsNewLoadSceneActive;
pub use crate::natives::client::is_new_load_scene_loaded as IsNewLoadSceneLoaded;
pub use crate::natives::client::is_next_weather_type as IsNextWeatherType;
#[doc(hidden)]
pub use crate::natives::client::get_usingnightvision as IsNightvisionActive;
#[doc(hidden)]
pub use crate::natives::client::get_usingnightvision as IsNightvisionInactive;
pub use crate::natives::client::is_nitrous_active as IsNitrousActive;
pub use crate::natives::client::is_nui_focus_keeping_input as IsNuiFocusKeepingInput;
pub use crate::natives::client::is_nui_focused as IsNuiFocused;
pub use crate::natives::client::is_object_a_pickup as IsObjectAPickup;
pub use crate::natives::client::is_object_a_portable_pickup as IsObjectAPortablePickup;
pub use crate::natives::client::is_object_entirely_inside_garage as IsObjectEntirelyInsideGarage;
pub use crate::natives::client::is_object_near_point as IsObjectNearPoint;
pub use crate::natives::client::is_object_partially_inside_garage as IsObjectPartiallyInsideGarage;
pub use crate::natives::client::is_object_visible as IsObjectVisible;
pub use crate::natives::client::is_object_within_brain_activation_range as IsObjectWithinBrainActivationRange;
pub use crate::natives::client::is_online_policies_menu_active as IsOnlinePoliciesMenuActive;
pub use crate::natives::client::is_orbis_version as IsOrbisVersion;
#[doc(hidden)]
pub use crate::natives::client::is_content_item_locked as IsOutfitEmpty;
#[doc(hidden)]
pub use crate::natives::client::get_screenblur_fade_current_time as IsParticleFxDelayedBlink;
pub use crate::natives::client::is_pause_menu_active as IsPauseMenuActive;
pub use crate::natives::client::is_pause_menu_restarting as IsPauseMenuRestarting;
pub use crate::natives::client::is_pausemap_in_interior_mode as IsPausemapInInteriorMode;
pub use crate::natives::client::is_pc_version as IsPcVersion;
pub use crate::natives::client::is_ped_a_player as IsPedAPlayer;
pub use crate::natives::client::is_ped_active_in_scenario as IsPedActiveInScenario;
pub use crate::natives::client::is_ped_aiming_from_cover as IsPedAimingFromCover;
pub use crate::natives::client::is_ped_armed as IsPedArmed;
pub use crate::natives::client::is_ped_being_arrested as IsPedBeingArrested;
pub use crate::natives::client::is_ped_being_jacked as IsPedBeingJacked;
pub use crate::natives::client::is_ped_being_stealth_killed as IsPedBeingStealthKilled;
pub use crate::natives::client::is_ped_being_stunned as IsPedBeingStunned;
pub use crate::natives::client::is_ped_blush_color_valid as IsPedBlushColorValid;
pub use crate::natives::client::is_ped_blush_color_valid_2 as IsPedBlushColorValid_2;
pub use crate::natives::client::is_ped_body_blemish_valid as IsPedBodyBlemishValid;
pub use crate::natives::client::is_ped_climbing as IsPedClimbing;
pub use crate::natives::client::is_ped_collection_component_variation_gen9_exclusive as IsPedCollectionComponentVariationGen9Exclusive;
pub use crate::natives::client::is_ped_collection_component_variation_valid as IsPedCollectionComponentVariationValid;
pub use crate::natives::client::is_ped_component_variation_gen9_exclusive as IsPedComponentVariationGen9Exclusive;
pub use crate::natives::client::is_ped_component_variation_valid as IsPedComponentVariationValid;
pub use crate::natives::client::is_ped_cuffed as IsPedCuffed;
pub use crate::natives::client::is_ped_current_weapon_silenced as IsPedCurrentWeaponSilenced;
pub use crate::natives::client::is_ped_dead_or_dying as IsPedDeadOrDying;
pub use crate::natives::client::is_ped_defensive_area_active as IsPedDefensiveAreaActive;
pub use crate::natives::client::is_ped_diving as IsPedDiving;
pub use crate::natives::client::is_ped_doing_beast_jump as IsPedDoingBeastJump;
pub use crate::natives::client::is_ped_doing_driveby as IsPedDoingDriveby;
pub use crate::natives::client::is_ped_ducking as IsPedDucking;
pub use crate::natives::client::is_ped_evasive_diving as IsPedEvasiveDiving;
pub use crate::natives::client::is_ped_exclusive_driver_of_vehicle as IsPedExclusiveDriverOfVehicle;
pub use crate::natives::client::is_ped_facing_ped as IsPedFacingPed;
pub use crate::natives::client::is_ped_falling as IsPedFalling;
pub use crate::natives::client::is_ped_fatally_injured as IsPedFatallyInjured;
pub use crate::natives::client::is_ped_fleeing as IsPedFleeing;
pub use crate::natives::client::is_ped_getting_into_a_vehicle as IsPedGettingIntoAVehicle;
pub use crate::natives::client::is_ped_getting_up as IsPedGettingUp;
pub use crate::natives::client::is_ped_going_into_cover as IsPedGoingIntoCover;
pub use crate::natives::client::is_ped_group_member as IsPedGroupMember;
pub use crate::natives::client::is_ped_hair_color_valid as IsPedHairColorValid;
pub use crate::natives::client::is_ped_hair_color_valid_2 as IsPedHairColorValid_2;
pub use crate::natives::client::is_ped_hanging_on_to_vehicle as IsPedHangingOnToVehicle;
pub use crate::natives::client::is_ped_heading_towards_position as IsPedHeadingTowardsPosition;
pub use crate::natives::client::is_ped_headtracking_entity as IsPedHeadtrackingEntity;
pub use crate::natives::client::is_ped_headtracking_ped as IsPedHeadtrackingPed;
pub use crate::natives::client::is_ped_helmet_unk as IsPedHelmetUnk;
pub use crate::natives::client::is_ped_human as IsPedHuman;
pub use crate::natives::client::is_ped_hurt as IsPedHurt;
pub use crate::natives::client::is_ped_in_any_boat as IsPedInAnyBoat;
pub use crate::natives::client::is_ped_in_any_heli as IsPedInAnyHeli;
pub use crate::natives::client::is_ped_in_any_plane as IsPedInAnyPlane;
pub use crate::natives::client::is_ped_in_any_police_vehicle as IsPedInAnyPoliceVehicle;
pub use crate::natives::client::is_ped_in_any_sub as IsPedInAnySub;
pub use crate::natives::client::is_ped_in_any_taxi as IsPedInAnyTaxi;
pub use crate::natives::client::is_ped_in_any_train as IsPedInAnyTrain;
pub use crate::natives::client::is_ped_in_any_vehicle as IsPedInAnyVehicle;
pub use crate::natives::client::is_ped_in_combat as IsPedInCombat;
pub use crate::natives::client::is_ped_in_cover as IsPedInCover;
pub use crate::natives::client::is_ped_in_cover_facing_left as IsPedInCoverFacingLeft;
pub use crate::natives::client::is_ped_in_current_conversation as IsPedInCurrentConversation;
pub use crate::natives::client::is_ped_in_flying_vehicle as IsPedInFlyingVehicle;
pub use crate::natives::client::is_ped_in_group as IsPedInGroup;
pub use crate::natives::client::is_ped_in_high_cover as IsPedInHighCover;
pub use crate::natives::client::is_ped_in_melee_combat as IsPedInMeleeCombat;
pub use crate::natives::client::is_ped_in_model as IsPedInModel;
pub use crate::natives::client::is_ped_in_parachute_free_fall as IsPedInParachuteFreeFall;
pub use crate::natives::client::is_ped_in_sphere_area_of_any_enemy_peds as IsPedInSphereAreaOfAnyEnemyPeds;
pub use crate::natives::client::is_ped_in_vehicle as IsPedInVehicle;
pub use crate::natives::client::is_ped_in_writhe as IsPedInWrithe;
pub use crate::natives::client::is_ped_injured as IsPedInjured;
pub use crate::natives::client::is_ped_jacking as IsPedJacking;
pub use crate::natives::client::is_ped_jumping as IsPedJumping;
pub use crate::natives::client::is_ped_jumping_out_of_vehicle as IsPedJumpingOutOfVehicle;
pub use crate::natives::client::is_ped_lipstick_color_valid as IsPedLipstickColorValid;
pub use crate::natives::client::is_ped_lipstick_color_valid_2 as IsPedLipstickColorValid_2;
pub use crate::natives::client::is_ped_male as IsPedMale;
pub use crate::natives::client::is_ped_model as IsPedModel;
pub use crate::natives::client::is_ped_on_any_bike as IsPedOnAnyBike;
pub use crate::natives::client::is_ped_on_foot as IsPedOnFoot;
pub use crate::natives::client::is_ped_on_mount as IsPedOnMount;
pub use crate::natives::client::is_ped_on_specific_vehicle as IsPedOnSpecificVehicle;
pub use crate::natives::client::is_ped_on_vehicle as IsPedOnVehicle;
pub use crate::natives::client::is_ped_opening_a_door as IsPedOpeningADoor;
pub use crate::natives::client::is_ped_performing_dependent_combo_limit as IsPedPerformingDependentComboLimit;
pub use crate::natives::client::is_ped_performing_melee_action as IsPedPerformingMeleeAction;
pub use crate::natives::client::is_ped_performing_stealth_kill as IsPedPerformingStealthKill;
pub use crate::natives::client::is_ped_planting_bomb as IsPedPlantingBomb;
pub use crate::natives::client::is_ped_playing_base_clip_in_scenario as IsPedPlayingBaseClipInScenario;
pub use crate::natives::client::is_ped_prone as IsPedProne;
#[doc(hidden)]
pub use crate::natives::client::set_ped_preload_prop_data as IsPedPropValid;
pub use crate::natives::client::is_ped_ragdoll as IsPedRagdoll;
pub use crate::natives::client::is_ped_reloading as IsPedReloading;
pub use crate::natives::client::is_ped_responding_to_event as IsPedRespondingToEvent;
pub use crate::natives::client::is_ped_ringtone_playing as IsPedRingtonePlaying;
pub use crate::natives::client::is_ped_running as IsPedRunning;
pub use crate::natives::client::is_ped_running_arrest_task as IsPedRunningArrestTask;
pub use crate::natives::client::is_ped_running_melee_task as IsPedRunningMeleeTask;
pub use crate::natives::client::is_ped_running_mobile_phone_task as IsPedRunningMobilePhoneTask;
pub use crate::natives::client::is_ped_running_ragdoll_task as IsPedRunningRagdollTask;
pub use crate::natives::client::is_ped_shader_effect_valid as IsPedShaderEffectValid;
pub use crate::natives::client::is_ped_sheltered as IsPedSheltered;
pub use crate::natives::client::is_ped_shooting as IsPedShooting;
pub use crate::natives::client::is_ped_shooting_in_area as IsPedShootingInArea;
pub use crate::natives::client::is_ped_sitting_in_any_vehicle as IsPedSittingInAnyVehicle;
pub use crate::natives::client::is_ped_sitting_in_vehicle as IsPedSittingInVehicle;
pub use crate::natives::client::is_ped_sprinting as IsPedSprinting;
#[doc(hidden)]
pub use crate::natives::client::is_ped_in_high_cover as IsPedStandingInCover;
pub use crate::natives::client::is_ped_still as IsPedStill;
pub use crate::natives::client::is_ped_stopped as IsPedStopped;
pub use crate::natives::client::is_ped_strafing as IsPedStrafing;
pub use crate::natives::client::is_ped_swapping_weapon as IsPedSwappingWeapon;
pub use crate::natives::client::is_ped_swimming as IsPedSwimming;
pub use crate::natives::client::is_ped_swimming_under_water as IsPedSwimmingUnderWater;
pub use crate::natives::client::is_ped_taking_off_helmet as IsPedTakingOffHelmet;
pub use crate::natives::client::is_ped_tracked as IsPedTracked;
pub use crate::natives::client::is_ped_trying_to_enter_a_locked_vehicle as IsPedTryingToEnterALockedVehicle;
pub use crate::natives::client::is_ped_using_action_mode as IsPedUsingActionMode;
pub use crate::natives::client::is_ped_using_any_scenario as IsPedUsingAnyScenario;
pub use crate::natives::client::is_ped_using_scenario as IsPedUsingScenario;
pub use crate::natives::client::is_ped_vaulting as IsPedVaulting;
pub use crate::natives::client::is_ped_walking as IsPedWalking;
pub use crate::natives::client::is_ped_weapon_component_active as IsPedWeaponComponentActive;
pub use crate::natives::client::is_ped_weapon_ready_to_shoot as IsPedWeaponReadyToShoot;
pub use crate::natives::client::is_ped_wearing_helmet as IsPedWearingHelmet;
pub use crate::natives::client::is_pedheadshot_img_upload_available as IsPedheadshotImgUploadAvailable;
pub use crate::natives::client::is_pedheadshot_ready as IsPedheadshotReady;
pub use crate::natives::client::is_pedheadshot_valid as IsPedheadshotValid;
pub use crate::natives::client::is_pickup_weapon_object_valid as IsPickupWeaponObjectValid;
#[doc(hidden)]
pub use crate::natives::client::does_pickup_of_type_exist_in_area as IsPickupWithinRadius;
pub use crate::natives::client::is_plane_landing_gear_intact as IsPlaneLandingGearIntact;
pub use crate::natives::client::is_playback_going_on_for_vehicle as IsPlaybackGoingOnForVehicle;
pub use crate::natives::client::is_playback_using_ai_going_on_for_vehicle as IsPlaybackUsingAiGoingOnForVehicle;
#[doc(hidden)]
pub use crate::natives::client::network_have_ros_multiplayer_priv as IsPlayerBanned;
pub use crate::natives::client::is_player_battle_aware as IsPlayerBattleAware;
pub use crate::natives::client::is_player_being_arrested as IsPlayerBeingArrested;
pub use crate::natives::client::is_player_bluetooth_enable as IsPlayerBluetoothEnable;
#[doc(hidden)]
pub use crate::natives::client::get_are_camera_controls_disabled as IsPlayerCamControlDisabled;
pub use crate::natives::client::is_player_climbing as IsPlayerClimbing;
pub use crate::natives::client::is_player_control_on as IsPlayerControlOn;
pub use crate::natives::client::is_player_dead as IsPlayerDead;
pub use crate::natives::client::is_player_driving_dangerously as IsPlayerDrivingDangerously;
pub use crate::natives::client::is_player_entirely_inside_garage as IsPlayerEntirelyInsideGarage;
pub use crate::natives::client::is_player_free_aiming as IsPlayerFreeAiming;
pub use crate::natives::client::is_player_free_aiming_at_entity as IsPlayerFreeAimingAtEntity;
pub use crate::natives::client::is_player_free_for_ambient_task as IsPlayerFreeForAmbientTask;
pub use crate::natives::client::is_player_in_cutscene as IsPlayerInCutscene;
pub use crate::natives::client::is_player_logging_in_np as IsPlayerLoggingInNp;
pub use crate::natives::client::is_player_online as IsPlayerOnline;
pub use crate::natives::client::is_player_partially_inside_garage as IsPlayerPartiallyInsideGarage;
pub use crate::natives::client::is_player_playing as IsPlayerPlaying;
pub use crate::natives::client::is_player_pressing_horn as IsPlayerPressingHorn;
pub use crate::natives::client::is_player_ready_for_cutscene as IsPlayerReadyForCutscene;
pub use crate::natives::client::is_player_riding_train as IsPlayerRidingTrain;
pub use crate::natives::client::is_player_script_control_on as IsPlayerScriptControlOn;
pub use crate::natives::client::is_player_switch_in_progress as IsPlayerSwitchInProgress;
pub use crate::natives::client::is_player_targetting_anything as IsPlayerTargettingAnything;
pub use crate::natives::client::is_player_targetting_entity as IsPlayerTargettingEntity;
pub use crate::natives::client::is_player_teleport_active as IsPlayerTeleportActive;
pub use crate::natives::client::is_player_veh_radio_enable as IsPlayerVehRadioEnable;
#[doc(hidden)]
pub use crate::natives::client::is_player_veh_radio_enable as IsPlayerVehicleRadioEnabled;
pub use crate::natives::client::is_player_wanted_level_greater as IsPlayerWantedLevelGreater;
pub use crate::natives::client::is_playing_phone_gesture_anim as IsPlayingPhoneGestureAnim;
pub use crate::natives::client::is_playlist_unk as IsPlaylistUnk;
pub use crate::natives::client::is_point_in_angled_area as IsPointInAngledArea;
pub use crate::natives::client::is_point_inside_colshape as IsPointInsideColshape;
pub use crate::natives::client::is_point_obscured_by_a_mission_entity as IsPointObscuredByAMissionEntity;
pub use crate::natives::client::is_point_on_road as IsPointOnRoad;
pub use crate::natives::client::is_pop_multiplier_area_unk as IsPopMultiplierAreaUnk;
pub use crate::natives::client::is_position_occupied as IsPositionOccupied;
pub use crate::natives::client::is_prev_weather_type as IsPrevWeatherType;
pub use crate::natives::client::is_principal_ace_allowed as IsPrincipalAceAllowed;
pub use crate::natives::client::is_projectile_in_area as IsProjectileInArea;
pub use crate::natives::client::is_projectile_type_in_angled_area as IsProjectileTypeInAngledArea;
pub use crate::natives::client::is_projectile_type_in_area as IsProjectileTypeInArea;
#[doc(hidden)]
pub use crate::natives::client::is_projectile_type_within_distance as IsProjectileTypeInRadius;
pub use crate::natives::client::is_projectile_type_within_distance as IsProjectileTypeWithinDistance;
pub use crate::natives::client::is_ps3_version as IsPs3Version;
#[doc(hidden)]
pub use crate::natives::client::is_minimap_rendering as IsRadarEnabled;
pub use crate::natives::client::is_radar_hidden as IsRadarHidden;
pub use crate::natives::client::is_radar_preference_switched_on as IsRadarPreferenceSwitchedOn;
pub use crate::natives::client::is_radio_faded_out as IsRadioFadedOut;
pub use crate::natives::client::is_radio_retuning as IsRadioRetuning;
pub use crate::natives::client::is_radio_station_favourited as IsRadioStationFavourited;
#[doc(hidden)]
pub use crate::natives::client::is_radio_station_favourited as IsRadioStationVisible;
pub use crate::natives::client::is_raw_key_down as IsRawKeyDown;
pub use crate::natives::client::is_raw_key_pressed as IsRawKeyPressed;
pub use crate::natives::client::is_raw_key_released as IsRawKeyReleased;
pub use crate::natives::client::is_raw_key_up as IsRawKeyUp;
pub use crate::natives::client::is_recording as IsRecording;
pub use crate::natives::client::is_reportugc_menu_open as IsReportugcMenuOpen;
#[doc(hidden)]
pub use crate::natives::client::network_have_ros_banned_priv as IsRockstarBanned;
pub use crate::natives::client::is_rockstar_message_ready_for_script as IsRockstarMessageReadyForScript;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_get_message_is_read_at_index as IsScInboxValid;
pub use crate::natives::client::is_scaleform_movie_deleting as IsScaleformMovieDeleting;
pub use crate::natives::client::is_scaleform_movie_method_return_value_ready as IsScaleformMovieMethodReturnValueReady;
pub use crate::natives::client::is_scenario_group_enabled as IsScenarioGroupEnabled;
pub use crate::natives::client::is_scenario_occupied as IsScenarioOccupied;
pub use crate::natives::client::is_scenario_type_enabled as IsScenarioTypeEnabled;
pub use crate::natives::client::is_screen_faded_in as IsScreenFadedIn;
pub use crate::natives::client::is_screen_faded_out as IsScreenFadedOut;
pub use crate::natives::client::is_screen_fading_in as IsScreenFadingIn;
pub use crate::natives::client::is_screen_fading_out as IsScreenFadingOut;
pub use crate::natives::client::is_screenblur_fade_running as IsScreenblurFadeRunning;
pub use crate::natives::client::is_script_global_shaking as IsScriptGlobalShaking;
pub use crate::natives::client::is_scripted_conversation_loaded as IsScriptedConversationLoaded;
pub use crate::natives::client::is_scripted_conversation_ongoing as IsScriptedConversationOngoing;
pub use crate::natives::client::is_scripted_hud_component_active as IsScriptedHudComponentActive;
pub use crate::natives::client::is_scripted_hud_component_hidden_this_frame as IsScriptedHudComponentHiddenThisFrame;
pub use crate::natives::client::is_scripted_scenario_ped_using_conditional_anim as IsScriptedScenarioPedUsingConditionalAnim;
pub use crate::natives::client::is_scripted_speech_playing as IsScriptedSpeechPlaying;
pub use crate::natives::client::is_scuba_gear_light_enabled as IsScubaGearLightEnabled;
pub use crate::natives::client::is_seat_warp_only as IsSeatWarpOnly;
#[doc(hidden)]
pub use crate::natives::client::get_usingseethrough as IsSeethroughActive;
pub use crate::natives::client::is_shocking_event_in_sphere as IsShockingEventInSphere;
pub use crate::natives::client::is_sniper_bullet_in_area as IsSniperBulletInArea;
pub use crate::natives::client::is_sniper_inverted as IsSniperInverted;
pub use crate::natives::client::is_social_club_active as IsSocialClubActive;
#[doc(hidden)]
pub use crate::natives::client::network_have_ros_create_ticket_priv as IsSocialclubBanned;
pub use crate::natives::client::is_special_ability_active as IsSpecialAbilityActive;
pub use crate::natives::client::is_special_ability_enabled as IsSpecialAbilityEnabled;
pub use crate::natives::client::is_special_ability_meter_full as IsSpecialAbilityMeterFull;
pub use crate::natives::client::is_special_ability_unlocked as IsSpecialAbilityUnlocked;
pub use crate::natives::client::is_sphere_visible as IsSphereVisible;
pub use crate::natives::client::is_sphere_visible_to_another_machine as IsSphereVisibleToAnotherMachine;
pub use crate::natives::client::is_sphere_visible_to_player as IsSphereVisibleToPlayer;
pub use crate::natives::client::is_srl_loaded as IsSrlLoaded;
pub use crate::natives::client::is_steam_version as IsSteamVersion;
pub use crate::natives::client::is_store_available_to_user as IsStoreAvailableToUser;
pub use crate::natives::client::is_stream_playing as IsStreamPlaying;
pub use crate::natives::client::is_streaming_additional_text as IsStreamingAdditionalText;
pub use crate::natives::client::is_streaming_file_ready as IsStreamingFileReady;
pub use crate::natives::client::is_streamvol_active as IsStreamvolActive;
pub use crate::natives::client::is_string_null as IsStringNull;
pub use crate::natives::client::is_string_null_or_empty as IsStringNullOrEmpty;
pub use crate::natives::client::is_stunt_jump_in_progress as IsStuntJumpInProgress;
pub use crate::natives::client::is_stunt_jump_message_showing as IsStuntJumpMessageShowing;
pub use crate::natives::client::is_subtitle_preference_switched_on as IsSubtitlePreferenceSwitchedOn;
pub use crate::natives::client::is_switch_ready_for_descent as IsSwitchReadyForDescent;
pub use crate::natives::client::is_switch_skipping_descent as IsSwitchSkippingDescent;
pub use crate::natives::client::is_synchronized_scene_hold_last_frame as IsSynchronizedSceneHoldLastFrame;
pub use crate::natives::client::is_synchronized_scene_looped as IsSynchronizedSceneLooped;
pub use crate::natives::client::is_synchronized_scene_running as IsSynchronizedSceneRunning;
pub use crate::natives::client::is_system_ui_being_displayed as IsSystemUiBeingDisplayed;
pub use crate::natives::client::is_task_move_network_active as IsTaskMoveNetworkActive;
pub use crate::natives::client::is_task_move_network_ready_for_transition as IsTaskMoveNetworkReadyForTransition;
pub use crate::natives::client::is_taxi_light_on as IsTaxiLightOn;
pub use crate::natives::client::is_tennis_mode as IsTennisMode;
#[doc(hidden)]
pub use crate::natives::client::is_multiplayer_chat_active as IsTextChatActive;
pub use crate::natives::client::is_this_a_minigame_script as IsThisAMinigameScript;
pub use crate::natives::client::is_this_model_a_bicycle as IsThisModelABicycle;
pub use crate::natives::client::is_this_model_a_bike as IsThisModelABike;
pub use crate::natives::client::is_this_model_a_boat as IsThisModelABoat;
pub use crate::natives::client::is_this_model_a_car as IsThisModelACar;
pub use crate::natives::client::is_this_model_a_heli as IsThisModelAHeli;
pub use crate::natives::client::is_this_model_a_jetski as IsThisModelAJetski;
pub use crate::natives::client::is_this_model_a_plane as IsThisModelAPlane;
pub use crate::natives::client::is_this_model_a_quadbike as IsThisModelAQuadbike;
#[doc(hidden)]
pub use crate::natives::client::is_this_model_a_jetski as IsThisModelASubmersible;
pub use crate::natives::client::is_this_model_a_train as IsThisModelATrain;
pub use crate::natives::client::is_this_model_an_amphibious_car as IsThisModelAnAmphibiousCar;
pub use crate::natives::client::is_this_model_an_amphibious_quadbike as IsThisModelAnAmphibiousQuadbike;
#[doc(hidden)]
pub use crate::natives::client::is_this_model_a_jetski as IsThisModelAnEmergencyBoat;
pub use crate::natives::client::is_thread_active as IsThreadActive;
pub use crate::natives::client::is_time_equal_to as IsTimeEqualTo;
pub use crate::natives::client::is_time_less_than as IsTimeLessThan;
pub use crate::natives::client::is_time_more_than as IsTimeMoreThan;
pub use crate::natives::client::is_toggle_mod_on as IsToggleModOn;
pub use crate::natives::client::is_track_enabled as IsTrackEnabled;
pub use crate::natives::client::is_track_switched_off as IsTrackSwitchedOff;
pub use crate::natives::client::is_tracked_ped_visible as IsTrackedPedVisible;
pub use crate::natives::client::is_tracked_point_visible as IsTrackedPointVisible;
pub use crate::natives::client::is_turret_seat as IsTurretSeat;
pub use crate::natives::client::is_tv_playlist_item_playing as IsTvPlaylistItemPlaying;
#[doc(hidden)]
pub use crate::natives::client::loadingscreen_is_loading_freemode as IsUiLoadingMultiplayer;
pub use crate::natives::client::is_updating_mp_gamer_tag_name_and_crew_details as IsUpdatingMpGamerTagNameAndCrewDetails;
pub use crate::natives::client::is_using_keyboard as IsUsingKeyboard;
pub use crate::natives::client::is_using_keyboard_2 as IsUsingKeyboard_2;
pub use crate::natives::client::is_valid_interior as IsValidInterior;
#[doc(hidden)]
pub use crate::natives::client::is_updating_mp_gamer_tag_name_and_crew_details as IsValidMpGamerTagMovie;
pub use crate::natives::client::is_vehicle_a_convertible as IsVehicleAConvertible;
pub use crate::natives::client::is_vehicle_alarm_activated as IsVehicleAlarmActivated;
pub use crate::natives::client::is_vehicle_alarm_set as IsVehicleAlarmSet;
pub use crate::natives::client::is_vehicle_attached_to_cargobob as IsVehicleAttachedToCargobob;
pub use crate::natives::client::is_vehicle_attached_to_tow_truck as IsVehicleAttachedToTowTruck;
pub use crate::natives::client::is_vehicle_attached_to_trailer as IsVehicleAttachedToTrailer;
pub use crate::natives::client::is_vehicle_audibly_damaged as IsVehicleAudiblyDamaged;
pub use crate::natives::client::is_vehicle_being_halted as IsVehicleBeingHalted;
pub use crate::natives::client::is_vehicle_bumper_bouncing as IsVehicleBumperBouncing;
pub use crate::natives::client::is_vehicle_bumper_broken_off as IsVehicleBumperBrokenOff;
pub use crate::natives::client::is_vehicle_damaged as IsVehicleDamaged;
pub use crate::natives::client::is_vehicle_door_damaged as IsVehicleDoorDamaged;
pub use crate::natives::client::is_vehicle_door_fully_open as IsVehicleDoorFullyOpen;
pub use crate::natives::client::is_vehicle_driveable as IsVehicleDriveable;
#[doc(hidden)]
pub use crate::natives::client::get_is_vehicle_engine_running as IsVehicleEngineOn;
pub use crate::natives::client::is_vehicle_engine_on_fire as IsVehicleEngineOnFire;
pub use crate::natives::client::is_vehicle_engine_starting as IsVehicleEngineStarting;
pub use crate::natives::client::is_vehicle_extra_turned_on as IsVehicleExtraTurnedOn;
pub use crate::natives::client::is_vehicle_high_detail as IsVehicleHighDetail;
pub use crate::natives::client::is_vehicle_in_burnout as IsVehicleInBurnout;
pub use crate::natives::client::is_vehicle_in_garage_area as IsVehicleInGarageArea;
pub use crate::natives::client::is_vehicle_in_submarine_mode as IsVehicleInSubmarineMode;
pub use crate::natives::client::is_vehicle_interior_light_on as IsVehicleInteriorLightOn;
pub use crate::natives::client::is_vehicle_mod_gen9_exclusive as IsVehicleModGen9Exclusive;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_mod_gen9_exclusive as IsVehicleModHswExclusive;
#[doc(hidden)]
pub use crate::natives::client::have_vehicle_mods_streamed_in as IsVehicleModLoadDone;
pub use crate::natives::client::is_vehicle_model as IsVehicleModel;
#[doc(hidden)]
pub use crate::natives::client::is_entity_attached_to_handler_frame as IsVehicleNearEntity;
pub use crate::natives::client::is_vehicle_needs_to_be_hotwired as IsVehicleNeedsToBeHotwired;
pub use crate::natives::client::is_vehicle_neon_light_enabled as IsVehicleNeonLightEnabled;
pub use crate::natives::client::is_vehicle_node_id_valid as IsVehicleNodeIdValid;
pub use crate::natives::client::is_vehicle_on_all_wheels as IsVehicleOnAllWheels;
pub use crate::natives::client::is_vehicle_on_boost_pad as IsVehicleOnBoostPad;
pub use crate::natives::client::is_vehicle_parachute_active as IsVehicleParachuteActive;
pub use crate::natives::client::is_vehicle_previously_owned_by_player as IsVehiclePreviouslyOwnedByPlayer;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_radio_on as IsVehicleRadioEnabled;
#[doc(hidden)]
pub use crate::natives::client::can_vehicle_receive_cb_radio as IsVehicleRadioLoud;
pub use crate::natives::client::is_vehicle_radio_on as IsVehicleRadioOn;
pub use crate::natives::client::is_vehicle_rocket_boost_active as IsVehicleRocketBoostActive;
pub use crate::natives::client::is_vehicle_searchlight_on as IsVehicleSearchlightOn;
#[doc(hidden)]
pub use crate::natives::client::is_entry_point_for_seat_clear as IsVehicleSeatAccessible;
pub use crate::natives::client::is_vehicle_seat_free as IsVehicleSeatFree;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_sprayable as IsVehicleShopResprayAllowed;
pub use crate::natives::client::is_vehicle_siren_audio_on as IsVehicleSirenAudioOn;
pub use crate::natives::client::is_vehicle_siren_on as IsVehicleSirenOn;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_siren_audio_on as IsVehicleSirenSoundOn;
pub use crate::natives::client::is_vehicle_slipstream_leader as IsVehicleSlipstreamLeader;
pub use crate::natives::client::is_vehicle_sprayable as IsVehicleSprayable;
pub use crate::natives::client::is_vehicle_stolen as IsVehicleStolen;
pub use crate::natives::client::is_vehicle_stopped as IsVehicleStopped;
pub use crate::natives::client::is_vehicle_stopped_at_traffic_lights as IsVehicleStoppedAtTrafficLights;
pub use crate::natives::client::is_vehicle_stuck_on_roof as IsVehicleStuckOnRoof;
pub use crate::natives::client::is_vehicle_stuck_timer_up as IsVehicleStuckTimerUp;
pub use crate::natives::client::is_vehicle_tyre_burst as IsVehicleTyreBurst;
pub use crate::natives::client::is_vehicle_visible as IsVehicleVisible;
pub use crate::natives::client::is_vehicle_wanted as IsVehicleWanted;
pub use crate::natives::client::is_vehicle_weapon_disabled as IsVehicleWeaponDisabled;
pub use crate::natives::client::is_vehicle_wheel_broken_off as IsVehicleWheelBrokenOff;
pub use crate::natives::client::is_vehicle_window_intact as IsVehicleWindowIntact;
pub use crate::natives::client::is_warning_message_active as IsWarningMessageActive;
#[doc(hidden)]
pub use crate::natives::client::is_warning_message_ready_for_control as IsWarningMessageActive_2;
pub use crate::natives::client::is_warning_message_ready_for_control as IsWarningMessageReadyForControl;
pub use crate::natives::client::is_waypoint_active as IsWaypointActive;
pub use crate::natives::client::is_waypoint_playback_going_on_for_ped as IsWaypointPlaybackGoingOnForPed;
pub use crate::natives::client::is_waypoint_playback_going_on_for_vehicle as IsWaypointPlaybackGoingOnForVehicle;
pub use crate::natives::client::is_weapon_valid as IsWeaponValid;
pub use crate::natives::client::is_world_point_within_brain_activation_range as IsWorldPointWithinBrainActivationRange;
pub use crate::natives::client::is_xbox360_version as IsXbox360Version;
#[doc(hidden)]
pub use crate::natives::client::set_submarine_crush_depths as JitterVehicle;
#[doc(hidden)]
pub use crate::natives::client::set_minimap_in_spectator_mode as KeyHudColour;
pub use crate::natives::client::knock_off_ped_prop as KnockOffPedProp;
pub use crate::natives::client::knock_ped_off_vehicle as KnockPedOffVehicle;
pub use crate::natives::client::landing_menu_is_active as LandingMenuIsActive;
pub use crate::natives::client::leaderboards2_read_by_handle as Leaderboards2ReadByHandle;
pub use crate::natives::client::leaderboards2_read_by_platform as Leaderboards2ReadByPlatform;
pub use crate::natives::client::leaderboards2_read_by_radius as Leaderboards2ReadByRadius;
pub use crate::natives::client::leaderboards2_read_by_rank as Leaderboards2ReadByRank;
pub use crate::natives::client::leaderboards2_read_by_row as Leaderboards2ReadByRow;
pub use crate::natives::client::leaderboards2_read_by_score_float as Leaderboards2ReadByScoreFloat;
pub use crate::natives::client::leaderboards2_read_by_score_int as Leaderboards2ReadByScoreInt;
pub use crate::natives::client::leaderboards2_read_friends_by_row as Leaderboards2ReadFriendsByRow;
pub use crate::natives::client::leaderboards2_read_rank_prediction as Leaderboards2ReadRankPrediction;
pub use crate::natives::client::leaderboards2_write_data as Leaderboards2WriteData;
pub use crate::natives::client::leaderboards2_write_data_for_event_type as Leaderboards2WriteDataForEventType;
pub use crate::natives::client::leaderboards_cache_data_row as LeaderboardsCacheDataRow;
pub use crate::natives::client::leaderboards_clear_cache_data as LeaderboardsClearCacheData;
pub use crate::natives::client::leaderboards_deaths as LeaderboardsDeaths;
pub use crate::natives::client::leaderboards_get_cache_data_row as LeaderboardsGetCacheDataRow;
pub use crate::natives::client::leaderboards_get_cache_exists as LeaderboardsGetCacheExists;
pub use crate::natives::client::leaderboards_get_cache_number_of_rows as LeaderboardsGetCacheNumberOfRows;
pub use crate::natives::client::leaderboards_get_cache_time as LeaderboardsGetCacheTime;
pub use crate::natives::client::leaderboards_get_column_id as LeaderboardsGetColumnId;
pub use crate::natives::client::leaderboards_get_column_type as LeaderboardsGetColumnType;
pub use crate::natives::client::leaderboards_get_number_of_columns as LeaderboardsGetNumberOfColumns;
pub use crate::natives::client::leaderboards_read_any_pending as LeaderboardsReadAnyPending;
pub use crate::natives::client::leaderboards_read_clear as LeaderboardsReadClear;
pub use crate::natives::client::leaderboards_read_clear_all as LeaderboardsReadClearAll;
pub use crate::natives::client::leaderboards_read_pending as LeaderboardsReadPending;
pub use crate::natives::client::leaderboards_read_successful as LeaderboardsReadSuccessful;
pub use crate::natives::client::leaderboards_write_add_column as LeaderboardsWriteAddColumn;
pub use crate::natives::client::leaderboards_write_add_column_long as LeaderboardsWriteAddColumnLong;
pub use crate::natives::client::leave_cursor_mode as LeaveCursorMode;
pub use crate::natives::client::link_named_rendertarget as LinkNamedRendertarget;
pub use crate::natives::client::link_static_emitter_to_entity as LinkStaticEmitterToEntity;
pub use crate::natives::client::load_all_objects_now as LoadAllObjectsNow;
pub use crate::natives::client::load_all_path_nodes as LoadAllPathNodes;
pub use crate::natives::client::load_cloud_hat as LoadCloudHat;
pub use crate::natives::client::load_content_change_set_group as LoadContentChangeSetGroup;
pub use crate::natives::client::load_global_water_type as LoadGlobalWaterType;
#[doc(hidden)]
pub use crate::natives::client::pin_interior_in_memory as LoadInterior;
#[doc(hidden)]
pub use crate::natives::client::init_creator_budget as LoadMissionCreatorData;
pub use crate::natives::client::load_mission_creator_photo as LoadMissionCreatorPhoto;
pub use crate::natives::client::load_movie_mesh_set as LoadMovieMeshSet;
#[doc(hidden)]
pub use crate::natives::client::on_enter_mp as LoadMpDlcMaps;
pub use crate::natives::client::load_resource_file as LoadResourceFile;
pub use crate::natives::client::load_rope_data as LoadRopeData;
pub use crate::natives::client::load_scene as LoadScene;
#[doc(hidden)]
pub use crate::natives::client::on_enter_sp as LoadSpDlcMaps;
pub use crate::natives::client::load_stream as LoadStream;
pub use crate::natives::client::load_stream_with_start_offset as LoadStreamWithStartOffset;
#[doc(hidden)]
pub use crate::natives::client::is_tv_playlist_item_playing as LoadTvChannel;
#[doc(hidden)]
pub use crate::natives::client::set_tv_channel_playlist as LoadTvChannelSequence;
#[doc(hidden)]
pub use crate::natives::client::datafile_load_offline_ugc as LoadUgcFile;
pub use crate::natives::client::load_water_from_path as LoadWaterFromPath;
pub use crate::natives::client::loadingscreen_get_load_freemode as LoadingscreenGetLoadFreemode;
pub use crate::natives::client::loadingscreen_get_load_freemode_with_event_name as LoadingscreenGetLoadFreemodeWithEventName;
pub use crate::natives::client::loadingscreen_is_loading_freemode as LoadingscreenIsLoadingFreemode;
pub use crate::natives::client::loadingscreen_set_is_loading_freemode as LoadingscreenSetIsLoadingFreemode;
pub use crate::natives::client::loadingscreen_set_load_freemode as LoadingscreenSetLoadFreemode;
pub use crate::natives::client::loadingscreen_set_load_freemode_with_event_name as LoadingscreenSetLoadFreemodeWithEventName;
pub use crate::natives::client::localization_get_system_date_format as LocalizationGetSystemDateFormat;
pub use crate::natives::client::localization_get_system_language as LocalizationGetSystemLanguage;
pub use crate::natives::client::lock_loading_screen_buttons as LockLoadingScreenButtons;
pub use crate::natives::client::lock_minimap_angle as LockMinimapAngle;
pub use crate::natives::client::lock_minimap_position as LockMinimapPosition;
pub use crate::natives::client::lock_radio_station as LockRadioStation;
pub use crate::natives::client::lock_radio_station_track_list as LockRadioStationTrackList;
pub use crate::natives::client::log10 as Log10;
pub use crate::natives::client::log_debug_info as LogDebugInfo;
pub use crate::natives::client::lower_convertible_roof as LowerConvertibleRoof;
#[doc(hidden)]
pub use crate::natives::client::set_instance_priority_mode as LowerMapPropDensity;
pub use crate::natives::client::lower_retractable_wheels as LowerRetractableWheels;
pub use crate::natives::client::make_ped_reload as MakePedReload;
pub use crate::natives::client::mark_object_for_deletion as MarkObjectForDeletion;
#[doc(hidden)]
pub use crate::natives::client::get_num_unlocked_radio_stations as MaxRadioStationIndex;
pub use crate::natives::client::modify_vehicle_top_speed as ModifyVehicleTopSpeed;
pub use crate::natives::client::modify_water as ModifyWater;
#[doc(hidden)]
pub use crate::natives::client::cell_cam_move_finger as MoveFinger;
pub use crate::natives::client::move_vehicle_decals as MoveVehicleDecals;
pub use crate::natives::client::mumble_add_voice_channel_listen as MumbleAddVoiceChannelListen;
pub use crate::natives::client::mumble_add_voice_target_channel as MumbleAddVoiceTargetChannel;
pub use crate::natives::client::mumble_add_voice_target_player as MumbleAddVoiceTargetPlayer;
pub use crate::natives::client::mumble_add_voice_target_player_by_server_id as MumbleAddVoiceTargetPlayerByServerId;
pub use crate::natives::client::mumble_clear_voice_channel as MumbleClearVoiceChannel;
pub use crate::natives::client::mumble_clear_voice_target as MumbleClearVoiceTarget;
pub use crate::natives::client::mumble_clear_voice_target_channels as MumbleClearVoiceTargetChannels;
pub use crate::natives::client::mumble_clear_voice_target_players as MumbleClearVoiceTargetPlayers;
pub use crate::natives::client::mumble_does_channel_exist as MumbleDoesChannelExist;
pub use crate::natives::client::mumble_get_talker_proximity as MumbleGetTalkerProximity;
pub use crate::natives::client::mumble_get_voice_channel_from_server_id as MumbleGetVoiceChannelFromServerId;
pub use crate::natives::client::mumble_is_active as MumbleIsActive;
pub use crate::natives::client::mumble_is_connected as MumbleIsConnected;
pub use crate::natives::client::mumble_is_player_talking as MumbleIsPlayerTalking;
pub use crate::natives::client::mumble_remove_voice_channel_listen as MumbleRemoveVoiceChannelListen;
pub use crate::natives::client::mumble_remove_voice_target_channel as MumbleRemoveVoiceTargetChannel;
pub use crate::natives::client::mumble_remove_voice_target_player as MumbleRemoveVoiceTargetPlayer;
pub use crate::natives::client::mumble_remove_voice_target_player_by_server_id as MumbleRemoveVoiceTargetPlayerByServerId;
pub use crate::natives::client::mumble_set_active as MumbleSetActive;
pub use crate::natives::client::mumble_set_audio_input_distance as MumbleSetAudioInputDistance;
pub use crate::natives::client::mumble_set_audio_input_intent as MumbleSetAudioInputIntent;
pub use crate::natives::client::mumble_set_audio_output_distance as MumbleSetAudioOutputDistance;
pub use crate::natives::client::mumble_set_server_address as MumbleSetServerAddress;
pub use crate::natives::client::mumble_set_submix_for_server_id as MumbleSetSubmixForServerId;
pub use crate::natives::client::mumble_set_talker_proximity as MumbleSetTalkerProximity;
pub use crate::natives::client::mumble_set_voice_channel as MumbleSetVoiceChannel;
pub use crate::natives::client::mumble_set_voice_target as MumbleSetVoiceTarget;
pub use crate::natives::client::mumble_set_volume_override as MumbleSetVolumeOverride;
pub use crate::natives::client::mumble_set_volume_override_by_server_id as MumbleSetVolumeOverrideByServerId;
pub use crate::natives::client::n_0x0032a6dba562c518 as N_0x0032a6dba562c518;
#[doc(hidden)]
pub use crate::natives::client::network_spent_business as N_0x0035bb914316f1e3;
#[doc(hidden)]
pub use crate::natives::client::get_blip_rotation as N_0x003e92ba477f9d7f;
pub use crate::natives::client::n_0x006e4b040ed37ec3 as N_0x006e4b040ed37ec3;
pub use crate::natives::client::n_0x0077f15613d36993 as N_0x0077f15613d36993;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_mod_gen9_exclusive as N_0x00834eac4a96e010;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_class_estimated_max_speed as N_0x00c09f246abedd82;
#[doc(hidden)]
pub use crate::natives::client::datafile_select_creator_stats as N_0x01095c95cd46b624;
#[doc(hidden)]
pub use crate::natives::client::set_cutscene_origin_and_orientation as N_0x011883f41211432a;
#[doc(hidden)]
pub use crate::natives::client::get_ped_makeup_rgb_color as N_0x013e5cfc38cd5387;
#[doc(hidden)]
pub use crate::natives::client::unrequest_tennis_banks as N_0x0150b6ff25a9e2e5;
pub use crate::natives::client::n_0x015b03ee1c43e6ec as N_0x015b03ee1c43e6ec;
#[doc(hidden)]
pub use crate::natives::client::cell_cam_activate_selfie_mode as N_0x015c49a93e3e086e;
#[doc(hidden)]
pub use crate::natives::client::get_num_navmeshes_existing_in_area as N_0x01708e8dd3ff8c65;
#[doc(hidden)]
pub use crate::natives::client::get_shop_ped_apparel_forced_prop_count as N_0x017568a8182d98a6;
#[doc(hidden)]
pub use crate::natives::client::get_current_webpage_id as N_0x01a358d9128b7a86;
#[doc(hidden)]
pub use crate::natives::client::network_get_platform_party_unk as N_0x01abce5e7cbda196;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_audio_body_damage_factor as N_0x01bb4d577d38bd9e;
pub use crate::natives::client::n_0x0205f5365292d2eb as N_0x0205f5365292d2eb;
pub use crate::natives::client::n_0x0218ba067d249dea as N_0x0218ba067d249dea;
pub use crate::natives::client::n_0x0225778816fdc28c as N_0x0225778816fdc28c;
pub use crate::natives::client::n_0x02369d5c8a51fdcf as N_0x02369d5c8a51fdcf;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_has_been_driven_flag as N_0x02398b627547189c;
pub use crate::natives::client::n_0x023acab2dc9dc4a4 as N_0x023acab2dc9dc4a4;
#[doc(hidden)]
pub use crate::natives::client::is_player_entirely_inside_garage as N_0x024a60deb0ea69f0;
#[doc(hidden)]
pub use crate::natives::client::network_get_gamer_status_result as N_0x02a8bec6fd9af660;
#[doc(hidden)]
pub use crate::natives::client::cascade_shadows_set_dynamic_depth_value as N_0x02ac28f3a01fa04a;
#[doc(hidden)]
pub use crate::natives::client::ugc_has_get_finished as N_0x02ada21ea2f6918f;
#[doc(hidden)]
pub use crate::natives::client::network_get_local_scene_from_network_id as N_0x02c40bf885c567b6;
#[doc(hidden)]
pub use crate::natives::client::set_cloud_settings_override as N_0x02deaac8f8ea7fe7;
pub use crate::natives::client::n_0x02e93c796abd3a97 as N_0x02e93c796abd3a97;
#[doc(hidden)]
pub use crate::natives::client::unlock_radio_station_track_list as N_0x031acb6aba18c729;
pub use crate::natives::client::n_0x03300b57fcac6ddb as N_0x03300b57fcac6ddb;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_horn_variation as N_0x0350e7e17ba767d0;
#[doc(hidden)]
pub use crate::natives::client::is_object_a_portable_pickup as N_0x0378c08504160d0d;
#[doc(hidden)]
pub use crate::natives::client::network_set_object_force_static_blend as N_0x0379daf89ba09aa5;
pub use crate::natives::client::n_0x0395cb47b022e62c as N_0x0395cb47b022e62c;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_get_total_num_messages as N_0x03a93ff1a2ca0864;
#[doc(hidden)]
pub use crate::natives::client::door_system_set_automatic_rate as N_0x03c27e13b42a0e82;
pub use crate::natives::client::n_0x03c2eebb04b3fb72 as N_0x03c2eebb04b3fb72;
pub use crate::natives::client::n_0x03ea03af85a85cb7 as N_0x03ea03af85a85cb7;
pub use crate::natives::client::n_0x03f1a106bda7dd3e as N_0x03f1a106bda7dd3e;
#[doc(hidden)]
pub use crate::natives::client::cascade_shadows_init_session as N_0x03fc694ae06c5a20;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_get_emails as N_0x040addcbafa1018a;
pub use crate::natives::client::n_0x0419b167ee128f33 as N_0x0419b167ee128f33;
pub use crate::natives::client::n_0x041c7f2a6c9894e6 as N_0x041c7f2a6c9894e6;
#[doc(hidden)]
pub use crate::natives::client::network_get_primary_clan_data_cancel as N_0x042e4b70b93e6054;
#[doc(hidden)]
pub use crate::natives::client::set_portal_settings_override as N_0x044dbad7a7fa2be5;
pub use crate::natives::client::n_0x04655f9d075d0ae5 as N_0x04655f9d075d0ae5;
#[doc(hidden)]
pub use crate::natives::client::network_is_tunable_cloud_request_pending as N_0x0467c11ed88b7d28;
#[doc(hidden)]
pub use crate::natives::client::stat_set_cheat_is_active as N_0x047cbed6f6f8b63c;
pub use crate::natives::client::n_0x04918a41bc9b8157 as N_0x04918a41bc9b8157;
#[doc(hidden)]
pub use crate::natives::client::get_control_instructional_button as N_0x0499d7b09fc9b407;
#[doc(hidden)]
pub use crate::natives::client::playstats_recover_contraband as N_0x04d90ba8207ada2d;
#[doc(hidden)]
pub use crate::natives::client::is_ped_lipstick_color_valid as N_0x0525a2c2562f3cd4;
#[doc(hidden)]
pub use crate::natives::client::start_shape_test_bounding_box as N_0x052837721a854ec7;
#[doc(hidden)]
pub use crate::natives::client::get_menu_ped_bool_stat as N_0x052991e59076e4e4;
#[doc(hidden)]
pub use crate::natives::client::set_cutscene_ped_prop_variation as N_0x0546524ade2e9723;
#[doc(hidden)]
pub use crate::natives::client::is_dlc_vehicle_mod as N_0x0564b9ff9631b82c;
pub use crate::natives::client::n_0x0581730ab9380412 as N_0x0581730ab9380412;
#[doc(hidden)]
pub use crate::natives::client::network_clear_followers as N_0x058f43ec59a8631a;
pub use crate::natives::client::n_0x0596843b34b95ce5 as N_0x0596843b34b95ce5;
#[doc(hidden)]
pub use crate::natives::client::get_interior_at_coords_with_type as N_0x05b7a89bd78797fc;
#[doc(hidden)]
pub use crate::natives::client::network_spent_order_warehouse_vehicle as N_0x05f04155a226fbbf;
pub use crate::natives::client::n_0x06087579e7aa85a9 as N_0x06087579e7aa85a9;
pub use crate::natives::client::n_0x061cb768363d6424 as N_0x061cb768363d6424;
#[doc(hidden)]
pub use crate::natives::client::is_radio_faded_out as N_0x0626a247d2405330;
#[doc(hidden)]
pub use crate::natives::client::force_ped_panic_walla as N_0x062d5ead4da2fa6a;
pub use crate::natives::client::n_0x063ae2b2cc273588 as N_0x063ae2b2cc273588;
pub use crate::natives::client::n_0x06462a961e94b67c as N_0x06462a961e94b67c;
#[doc(hidden)]
pub use crate::natives::client::set_ped_audio_footstep_loud as N_0x0653b735bfbdfe87;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_inactive_during_playback as N_0x06582aff74894c75;
pub use crate::natives::client::n_0x065d03a9d6b2c6b5 as N_0x065d03a9d6b2c6b5;
#[doc(hidden)]
pub use crate::natives::client::get_weapon_time_between_shots as N_0x065d2aacad8cf7a4;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_drops_money_when_blown_up as N_0x068f64f2470f9656;
#[doc(hidden)]
pub use crate::natives::client::set_max_armour_hud_display as N_0x06a320535f5f0248;
#[doc(hidden)]
pub use crate::natives::client::request_cut_file as N_0x06a3524161c502ba;
#[doc(hidden)]
pub use crate::natives::client::set_script_update_door_audio as N_0x06c0023bed16dd6b;
pub use crate::natives::client::n_0x06eaf70ae066441e as N_0x06eaf70ae066441e;
pub use crate::natives::client::n_0x06ee9048fd080382 as N_0x06ee9048fd080382;
#[doc(hidden)]
pub use crate::natives::client::golf_trail_set_facing as N_0x06f761ea47c1d3ed;
#[doc(hidden)]
pub use crate::natives::client::network_register_entity_as_networked as N_0x06faacd625d80caa;
#[doc(hidden)]
pub use crate::natives::client::has_button_combination_just_been_entered as N_0x071e2a839de82d90;
#[doc(hidden)]
pub use crate::natives::client::get_shop_ped_outfit_locate as N_0x073ca26b079f956e;
#[doc(hidden)]
pub use crate::natives::client::have_credits_reached_end as N_0x075f1d57402c93ba;
#[doc(hidden)]
pub use crate::natives::client::streamvol_is_valid as N_0x07c313f94746702c;
#[doc(hidden)]
pub use crate::natives::client::sc_licenseplate_get_add_is_pending as N_0x07c61676e5bb52cd;
pub use crate::natives::client::n_0x07dbd622d9533857 as N_0x07dbd622d9533857;
#[doc(hidden)]
pub use crate::natives::client::network_can_play_multiplayer_with_gamer as N_0x07dd29d5e22763f1;
pub use crate::natives::client::n_0x07eab372c8841d99 as N_0x07eab372c8841d99;
#[doc(hidden)]
pub use crate::natives::client::request_paths_prefer_accurate_boundingstruct as N_0x07fb139b592fa687;
pub use crate::natives::client::n_0x0811381ef5062fec as N_0x0811381ef5062fec;
#[doc(hidden)]
pub use crate::natives::client::network_spent_pay_goon as N_0x08a1b82b91900682;
#[doc(hidden)]
pub use crate::natives::client::network_earn_boss as N_0x08b0ca7a6ab3ac32;
#[doc(hidden)]
pub use crate::natives::client::get_player_switch_interp_out_duration as N_0x08c2d6c52a3104bb;
pub use crate::natives::client::n_0x08e8eeadfd0dc4a0 as N_0x08e8eeadfd0dc4a0;
#[doc(hidden)]
pub use crate::natives::client::get_weapon_type_from_pickup_type as N_0x08f96ca6c551ad51;
#[doc(hidden)]
pub use crate::natives::client::set_minimap_fow_reveal_coordinate as N_0x0923dbf87dff735e;
#[doc(hidden)]
pub use crate::natives::client::playstats_start_offline_mode as N_0x098760c7461724cd;
#[doc(hidden)]
pub use crate::natives::client::facebook_set_heist_complete as N_0x098ab65b9ed9a9ec;
#[doc(hidden)]
pub use crate::natives::client::is_scripted_hud_component_hidden_this_frame as N_0x09c0403ed9a751c2;
#[doc(hidden)]
pub use crate::natives::client::is_ped_body_blemish_valid as N_0x09e7eca981d9b210;
#[doc(hidden)]
pub use crate::natives::client::end_petrol_trail_decals as N_0x0a123435a26c36cd;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_is_this_help_message_being_displayed as N_0x0a24da3a41b718f5;
#[doc(hidden)]
pub use crate::natives::client::set_heli_combat_offset as N_0x0a3f820a9a9a9ac5;
#[doc(hidden)]
pub use crate::natives::client::clear_vehicle_generator_area_of_interest as N_0x0a436b8643716d14;
#[doc(hidden)]
pub use crate::natives::client::free_memory_for_mission_creator_photo as N_0x0a46af8a78dc5e0a;
#[doc(hidden)]
pub use crate::natives::client::playstats_change_mc_emblem as N_0x0a50d2604e05cb94;
#[doc(hidden)]
pub use crate::natives::client::script_race_init as N_0x0a60017f841a54f2;
#[doc(hidden)]
pub use crate::natives::client::set_boat_disable_avoidance as N_0x0a6a279f3aa4fd70;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_delete_character_slot_get_status as N_0x0a6d923dffc9bd89;
pub use crate::natives::client::n_0x0a9c7f36e5d7b683 as N_0x0a9c7f36e5d7b683;
#[doc(hidden)]
pub use crate::natives::client::add_cam_spline_node_using_camera_frame as N_0x0a9f2a468b328e74;
pub use crate::natives::client::n_0x0aa27680a0bd43fa as N_0x0aa27680a0bd43fa;
#[doc(hidden)]
pub use crate::natives::client::get_cut_file_num_sections as N_0x0abc54de641dc0fc;
#[doc(hidden)]
pub use crate::natives::client::remove_air_defense_zone as N_0x0abf535877897560;
#[doc(hidden)]
pub use crate::natives::client::streamvol_create_line as N_0x0ad9710cee2f590f;
#[doc(hidden)]
pub use crate::natives::client::is_tv_playlist_item_playing as N_0x0ad973ca1e077b60;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_influences_wanted_level as N_0x0ad9e8f87ff7c16f;
#[doc(hidden)]
pub use crate::natives::client::facebook_set_milestone_complete as N_0x0ae1f1653b554ab9;
pub use crate::natives::client::n_0x0ae73d8df3a762b2 as N_0x0ae73d8df3a762b2;
#[doc(hidden)]
pub use crate::natives::client::set_first_person_aim_cam_near_clip_this_update as N_0x0af7b437918103b3;
#[doc(hidden)]
pub use crate::natives::client::hud_weapon_wheel_ignore_selection as N_0x0afc4af510774b47;
#[doc(hidden)]
pub use crate::natives::client::get_max_num_network_vehicles as N_0x0afce529f69b21ff;
#[doc(hidden)]
pub use crate::natives::client::cloud_get_availability_check_result as N_0x0b0cc10720653f3b;
#[doc(hidden)]
pub use crate::natives::client::title_texture_download_request as N_0x0b203b4afde53a4f;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_business_hub_sell as N_0x0b39cf0d53f1c883;
pub use crate::natives::client::n_0x0b3e35ac043707d9 as N_0x0b3e35ac043707d9;
pub use crate::natives::client::n_0x0b40ed49d7d6ff84 as N_0x0b40ed49d7d6ff84;
pub use crate::natives::client::n_0x0b565b0aae56a0e8 as N_0x0b565b0aae56a0e8;
#[doc(hidden)]
pub use crate::natives::client::set_conversation_audio_controlled_by_anim as N_0x0b568201dd99f0eb;
pub use crate::natives::client::n_0x0b8b7f74bf061c6d as N_0x0b8b7f74bf061c6d;
#[doc(hidden)]
pub use crate::natives::client::set_ambient_ped_range_multiplier_this_frame as N_0x0b919e1fb47cc4e0;
#[doc(hidden)]
pub use crate::natives::client::set_plane_section_damage_scale as N_0x0bbb9a7a8ffe931b;
#[doc(hidden)]
pub use crate::natives::client::add_model_to_creator_budget as N_0x0bc3144deb678666;
#[doc(hidden)]
pub use crate::natives::client::leaderboards_write_add_column as N_0x0bca1d2c47b0d269;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_radio_on as N_0x0be4be946463f917;
#[doc(hidden)]
pub use crate::natives::client::set_max_num_portable_pickups_carried_by_player as N_0x0bf3b3bd47d79c08;
#[doc(hidden)]
pub use crate::natives::client::get_status_of_save_high_quality_photo as N_0x0c0c4e81e1ac60a0;
#[doc(hidden)]
pub use crate::natives::client::get_has_object_frag_inst as N_0x0c112765300c7e1e;
#[doc(hidden)]
pub use crate::natives::client::get_lodscale as N_0x0c15b0e443b2349d;
#[doc(hidden)]
pub use crate::natives::client::has_scaleform_movie_filename_loaded as N_0x0c1c5d756fb5f337;
#[doc(hidden)]
pub use crate::natives::client::get_max_num_network_peds as N_0x0c1f7d49c39d2289;
#[doc(hidden)]
pub use crate::natives::client::set_ped_ai_blip_forced_on as N_0x0c4bbf625ca98c4e;
#[doc(hidden)]
pub use crate::natives::client::set_warning_message_option_items as N_0x0c5a80a9e096d529;
pub use crate::natives::client::n_0x0c698d8f099174c7 as N_0x0c698d8f099174c7;
#[doc(hidden)]
pub use crate::natives::client::network_spent_upgrade_bunker as N_0x0c82d21a77c22d49;
#[doc(hidden)]
pub use crate::natives::client::seethrough_set_max_thickness as N_0x0c8fac83902a62df;
#[doc(hidden)]
pub use crate::natives::client::network_set_transition_visibility_lock as N_0x0c978fda19692c2c;
#[doc(hidden)]
pub use crate::natives::client::network_earn_boss_agency as N_0x0cb1be0633c024a8;
#[doc(hidden)]
pub use crate::natives::client::get_num_created_mission_vehicles as N_0x0cd9ab83489430ea;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_can_deform_wheels as N_0x0cdda42f9e360ca6;
pub use crate::natives::client::n_0x0cf54f20de43879c as N_0x0cf54f20de43879c;
pub use crate::natives::client::n_0x0cf6cc51aa18f0f8 as N_0x0cf6cc51aa18f0f8;
#[doc(hidden)]
pub use crate::natives::client::clear_weather_type_now_persist_network as N_0x0cf97f497fe7d048;
pub use crate::natives::client::n_0x0d01d20616fc73fb as N_0x0d01d20616fc73fb;
pub use crate::natives::client::n_0x0d30eb83668e63c5 as N_0x0d30eb83668e63c5;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_pickup_rope_type as N_0x0d5f65a8f4ebdab5;
#[doc(hidden)]
pub use crate::natives::client::get_status_of_take_high_quality_photo as N_0x0d6ca79eeebd8ca3;
pub use crate::natives::client::n_0x0d77a82dc2d0da59 as N_0x0d77a82dc2d0da59;
#[doc(hidden)]
pub use crate::natives::client::network_is_transition_closed_crew as N_0x0dbd5d7e3c5bec3b;
pub use crate::natives::client::n_0x0dd362f14f18942a as N_0x0dd362f14f18942a;
#[doc(hidden)]
pub use crate::natives::client::network_get_average_latency_for_player_2 as N_0x0e3a041ed6ac2b45;
pub use crate::natives::client::n_0x0e4299c549f0d1f1 as N_0x0e4299c549f0d1f1;
#[doc(hidden)]
pub use crate::natives::client::add_text_component_formatted_integer as N_0x0e4c749ff9de9cc4;
#[doc(hidden)]
pub use crate::natives::client::network_set_activity_player_max as N_0x0e4f77f7b9d74d84;
#[doc(hidden)]
pub use crate::natives::client::playstats_gunrun_mission_ended as N_0x0eacdf8487d5155a;
#[doc(hidden)]
pub use crate::natives::client::does_navmesh_blocking_object_exist as N_0x0eaeb0db4b132399;
pub use crate::natives::client::n_0x0ede326d47cd0f3e as N_0x0ede326d47cd0f3e;
pub use crate::natives::client::n_0x0f1a4b45b7693b95 as N_0x0f1a4b45b7693b95;
#[doc(hidden)]
pub use crate::natives::client::get_boat_boom_position_ratio_3 as N_0x0f3b4d4e43177236;
pub use crate::natives::client::n_0x0f62619393661d6e as N_0x0f62619393661d6e;
pub use crate::natives::client::n_0x0f6f1ebbc4e1d5e6 as N_0x0f6f1ebbc4e1d5e6;
#[doc(hidden)]
pub use crate::natives::client::get_is_using_alternate_driveby as N_0x0f70731baccfbb96;
#[doc(hidden)]
pub use crate::natives::client::sc_licenseplate_isvalid as N_0x0f73393bac7e6730;
#[doc(hidden)]
pub use crate::natives::client::add_cam_spline_node_using_camera as N_0x0fb82563989cf4fb;
#[doc(hidden)]
pub use crate::natives::client::set_player_switch_establishing_shot as N_0x0fde9dbfc0a6bc65;
#[doc(hidden)]
pub use crate::natives::client::network_spent_pa_service_heli_pickup as N_0x0fe8e1fcd2b86b33;
#[doc(hidden)]
pub use crate::natives::client::network_override_receive_restrictions_all as N_0x0ff2862b61a58af9;
pub use crate::natives::client::n_0x0ffb3c758e8c07b9 as N_0x0ffb3c758e8c07b9;
#[doc(hidden)]
pub use crate::natives::client::get_tattoo_shop_dlc_item_index as N_0x10144267dd22866c;
#[doc(hidden)]
pub use crate::natives::client::remove_road_node_speed_zone as N_0x1033371fc8e842a7;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_handling_hash_for_ai as N_0x10655fab9915623d;
#[doc(hidden)]
pub use crate::natives::client::draw_low_quality_photo_to_phone as N_0x1072f115dab0717e;
pub use crate::natives::client::n_0x107a473d7a6647a9 as N_0x107a473d7a6647a9;
#[doc(hidden)]
pub use crate::natives::client::seethrough_set_color_near as N_0x1086127b3a63505e;
#[doc(hidden)]
pub use crate::natives::client::set_disable_vehicle_window_collisions as N_0x1087bc8ec540daeb;
pub use crate::natives::client::n_0x108be26959a9d9bb as N_0x108be26959a9d9bb;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_turret_speed_this_frame as N_0x1093408b4b9d1146;
#[doc(hidden)]
pub use crate::natives::client::does_player_veh_have_radio as N_0x109697e2ffbac8a1;
#[doc(hidden)]
pub use crate::natives::client::network_get_tunable_cloud_crc as N_0x10bd227a753b0d84;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_is_this_help_message_being_displayed as N_0x10bddbfc529428dd;
#[doc(hidden)]
pub use crate::natives::client::busyspinner_off as N_0x10d373323e5b9c0d;
pub use crate::natives::client::n_0x110f526ab784111f as N_0x110f526ab784111f;
#[doc(hidden)]
pub use crate::natives::client::force_sonar_blips_this_frame as N_0x1121bfa1a1a522a8;
pub use crate::natives::client::n_0x112209ce0290c03a as N_0x112209ce0290c03a;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_delete_set_telemetry_nonce_seed as N_0x112cef1615a1139f;
#[doc(hidden)]
pub use crate::natives::client::network_clan_release_emblem as N_0x113e6e3e50e286b0;
pub use crate::natives::client::n_0x1153fa02a659051c as N_0x1153fa02a659051c;
pub use crate::natives::client::n_0x11579d940949c49e as N_0x11579d940949c49e;
pub use crate::natives::client::n_0x116fb94dc4b79f17 as N_0x116fb94dc4b79f17;
pub use crate::natives::client::n_0x1171a97a3d3981b6 as N_0x1171a97a3d3981b6;
pub use crate::natives::client::n_0x1178e104409fe58c as N_0x1178e104409fe58c;
#[doc(hidden)]
pub use crate::natives::client::set_text_input_box_enabled as N_0x1185a8087587322c;
#[doc(hidden)]
pub use crate::natives::client::playstats_carclub_challenge as N_0x1187cb58d7f3bed7;
#[doc(hidden)]
pub use crate::natives::client::network_earn_job_bonus_first_time_bonus as N_0x11b0a20c493f7e36;
#[doc(hidden)]
pub use crate::natives::client::preload_cloud_hat as N_0x11b56fbbf7224868;
#[doc(hidden)]
pub use crate::natives::client::is_pickup_weapon_object_valid as N_0x11d1e53a726891fe;
#[doc(hidden)]
pub use crate::natives::client::set_gameplay_cam_vehicle_camera_name as N_0x11fa5d3479c7dd47;
#[doc(hidden)]
pub use crate::natives::client::presence_event_updatestat_int as N_0x11ff1c80276097ed;
#[doc(hidden)]
pub use crate::natives::client::set_cambered_wheels_disabled as N_0x1201e8a3290a3b98;
#[doc(hidden)]
pub use crate::natives::client::network_get_platform_party_members as N_0x120364de2845daf8;
pub use crate::natives::client::n_0x1216e0bfa72cc703 as N_0x1216e0bfa72cc703;
#[doc(hidden)]
pub use crate::natives::client::playstats_ros_bet as N_0x121fb4dddc2d5291;
#[doc(hidden)]
pub use crate::natives::client::create_non_networked_portable_pickup as N_0x125494b98a21aaf7;
#[doc(hidden)]
pub use crate::natives::client::set_audio_special_effect_mode as N_0x12561fcbb62d5b9c;
#[doc(hidden)]
pub use crate::natives::client::network_get_player_coords as N_0x125e6d638b8605d4;
#[doc(hidden)]
pub use crate::natives::client::clear_ped_parachute_pack_variation as N_0x1280804f7cfd2d6c;
#[doc(hidden)]
pub use crate::natives::client::set_force_footstep_update as N_0x129466ed55140f8d;
#[doc(hidden)]
pub use crate::natives::client::golf_trail_set_colour as N_0x12995f2e53ffa601;
#[doc(hidden)]
pub use crate::natives::client::get_num_created_mission_objects as N_0x12b6281b6c6706c0;
#[doc(hidden)]
pub use crate::natives::client::network_spent_buy_bunker as N_0x12d148d26538d0f9;
pub use crate::natives::client::n_0x12ded8ca53d47ea5 as N_0x12ded8ca53d47ea5;
pub use crate::natives::client::n_0x1312ddd8385aee4e as N_0x1312ddd8385aee4e;
#[doc(hidden)]
pub use crate::natives::client::does_pop_multiplier_area_exist as N_0x1327e2fe9746baee;
#[doc(hidden)]
pub use crate::natives::client::is_using_keyboard_2 as N_0x13337b38db572509;
#[doc(hidden)]
pub use crate::natives::client::network_clan_request_emblem as N_0x13518ff1c6b28938;
#[doc(hidden)]
pub use crate::natives::client::network_has_age_restricted_profile as N_0x1353f87e89946207;
#[doc(hidden)]
pub use crate::natives::client::network_can_gamer_play_multiplayer_with_me as N_0x135f9b7b7add2185;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_crewtag_with_game_name as N_0x137bc35589e34e1e;
pub use crate::natives::client::n_0x1398582b7f72b3ed as N_0x1398582b7f72b3ed;
pub use crate::natives::client::n_0x13b350b8ad0eee10 as N_0x13b350b8ad0eee10;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_get_mouse_hover_unique_id as N_0x13c4b962653a5280;
pub use crate::natives::client::n_0x13f1fcb111b820b0 as N_0x13f1fcb111b820b0;
pub use crate::natives::client::n_0x140e6a44870a11ce as N_0x140e6a44870a11ce;
pub use crate::natives::client::n_0x144da052257ae7d8 as N_0x144da052257ae7d8;
#[doc(hidden)]
pub use crate::natives::client::is_ped_taking_off_helmet as N_0x14590ddbedb1ec85;
#[doc(hidden)]
pub use crate::natives::client::get_ped_emissive_intensity as N_0x1461b28a06717d68;
#[doc(hidden)]
pub use crate::natives::client::release_control_of_frontend as N_0x14621bb1df14e2b2;
#[doc(hidden)]
pub use crate::natives::client::network_spent_carclub_membership as N_0x1464e17207cd36e2;
#[doc(hidden)]
pub use crate::natives::client::has_async_install_finished as N_0x14832bf2aba53fc5;
#[doc(hidden)]
pub use crate::natives::client::clone_ped_to_target_ex as N_0x148b08c2d2acb884;
pub use crate::natives::client::n_0x14922ed3e38761f0 as N_0x14922ed3e38761f0;
#[doc(hidden)]
pub use crate::natives::client::hard_attach_cam_to_ped_bone as N_0x149916f50c34a40d;
#[doc(hidden)]
pub use crate::natives::client::set_ped_walla_density as N_0x149aee66f0cb3a99;
#[doc(hidden)]
pub use crate::natives::client::hud_weapon_wheel_ignore_control_input as N_0x14c9fdcc41f81f63;
pub use crate::natives::client::n_0x14d29bb12d47f68c as N_0x14d29bb12d47f68c;
pub use crate::natives::client::n_0x14e0b2d1ad1044e0 as N_0x14e0b2d1ad1044e0;
pub use crate::natives::client::n_0x14eda9ee27bd1626 as N_0x14eda9ee27bd1626;
pub use crate::natives::client::n_0x14fc5833464340a8 as N_0x14fc5833464340a8;
#[doc(hidden)]
pub use crate::natives::client::ugc_copy_content as N_0x152d90e4c1b4738a;
#[doc(hidden)]
pub use crate::natives::client::add_entity_to_audio_mix_group as N_0x153973ab99fe8980;
pub use crate::natives::client::n_0x155467aca0f55705 as N_0x155467aca0f55705;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_override_player_health as N_0x1563fe35e9928e67;
#[doc(hidden)]
pub use crate::natives::client::set_warning_message_with_alert as N_0x15803fec3b9a872b;
#[doc(hidden)]
pub use crate::natives::client::ugc_query_by_content_id as N_0x158ec424f35ec469;
#[doc(hidden)]
pub use crate::natives::client::set_global_radio_signal_level as N_0x159b7318403a1cd8;
#[doc(hidden)]
pub use crate::natives::client::thefeed_display_loading_screen_tips as N_0x15cfa549788d35ef;
#[doc(hidden)]
pub use crate::natives::client::remove_tcmodifier_override as N_0x15e33297c3e8dc60;
#[doc(hidden)]
pub use crate::natives::client::cell_cam_set_roll as N_0x15e69e2802c24b8d;
#[doc(hidden)]
pub use crate::natives::client::set_entity_proof_unk as N_0x15f944730c832252;
#[doc(hidden)]
pub use crate::natives::client::datafile_has_loaded_file_data as N_0x15ff52b809db2353;
#[doc(hidden)]
pub use crate::natives::client::override_interior_smoke_level as N_0x1600fd8cf72ebc12;
#[doc(hidden)]
pub use crate::natives::client::door_system_get_door_state as N_0x160aa1b32f6139b8;
pub use crate::natives::client::n_0x1612c45f9e3e0d44 as N_0x1612c45f9e3e0d44;
pub use crate::natives::client::n_0x162c23ca83ed0a62 as N_0x162c23ca83ed0a62;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_cam_motion_blur_strength as N_0x162f9d995753dc19;
#[doc(hidden)]
pub use crate::natives::client::seethrough_set_hi_light_noise as N_0x1636d7fc127b10d2;
#[doc(hidden)]
pub use crate::natives::client::get_offset_from_coord_and_heading_in_world_coords as N_0x163e252de035a133;
#[doc(hidden)]
pub use crate::natives::client::get_coords_and_rotation_of_closest_object_of_type as N_0x163f8b586bc95f2a;
pub use crate::natives::client::n_0x164c5ff663790845 as N_0x164c5ff663790845;
#[doc(hidden)]
pub use crate::natives::client::clear_custom_radio_track_list as N_0x1654f24a88a8e3fe;
#[doc(hidden)]
pub use crate::natives::client::get_status_of_load_mission_creator_photo as N_0x1670f8d05056f257;
#[doc(hidden)]
pub use crate::natives::client::set_script_variable_2_hud_colour as N_0x16a304e6cb2bfab9;
#[doc(hidden)]
pub use crate::natives::client::attach_vehicle_on_to_trailer as N_0x16b5e274bde402f8;
#[doc(hidden)]
pub use crate::natives::client::network_is_connection_endpoint_relay_server as N_0x16d3d49902f697bb;
pub use crate::natives::client::n_0x16da8172459434aa as N_0x16da8172459434aa;
#[doc(hidden)]
pub use crate::natives::client::get_point_on_road_side as N_0x16f46fb18c8009e4;
pub use crate::natives::client::n_0x170910093218c8b9 as N_0x170910093218c8b9;
#[doc(hidden)]
pub use crate::natives::client::use_fake_mp_cash as N_0x170f541e1cadd1de;
#[doc(hidden)]
pub use crate::natives::client::does_pop_multiplier_sphere_exist as N_0x171bafb3c60389f4;
#[doc(hidden)]
pub use crate::natives::client::ugc_request_content_data_from_index as N_0x171df6a0c07fb3dc;
#[doc(hidden)]
pub use crate::natives::client::add_text_component_substring_text_label_hash_key as N_0x17299b63c7683a2b;
#[doc(hidden)]
pub use crate::natives::client::network_player_get_cheater_reason as N_0x172f75b6ee2233ba;
#[doc(hidden)]
pub use crate::natives::client::reset_ghosted_entity_alpha as N_0x17330ebf2f2124a8;
#[doc(hidden)]
pub use crate::natives::client::thefeed_set_animpostfx_color as N_0x17430b918701c342;
#[doc(hidden)]
pub use crate::natives::client::ugc_clear_create_result as N_0x17440aa15d1d3739;
#[doc(hidden)]
pub use crate::natives::client::sc_profanity_get_check_is_valid as N_0x1753344c770358ae;
#[doc(hidden)]
pub use crate::natives::client::is_player_partially_inside_garage as N_0x1761dc5d8471cbaa;
#[doc(hidden)]
pub use crate::natives::client::thefeed_set_animpostfx_count as N_0x17ad8c9706bdd88a;
pub use crate::natives::client::n_0x17c9e241111a674d as N_0x17c9e241111a674d;
#[doc(hidden)]
pub use crate::natives::client::get_tennis_swing_anim_complete as N_0x17df68d720aa77f8;
#[doc(hidden)]
pub use crate::natives::client::network_start_solo_tutorial_session as N_0x17e0198b3882c2cb;
#[doc(hidden)]
pub use crate::natives::client::special_ability_deplete as N_0x17f7471eaca78290;
pub use crate::natives::client::n_0x17fca7199a530203 as N_0x17fca7199a530203;
pub use crate::natives::client::n_0x182f266c2d9e2beb as N_0x182f266c2d9e2beb;
#[doc(hidden)]
pub use crate::natives::client::network_get_content_modifier_list_id as N_0x187382f8a3e0a6c3;
#[doc(hidden)]
pub use crate::natives::client::network_clear_group_activity as N_0x1888694923ef4591;
#[doc(hidden)]
pub use crate::natives::client::remove_entity_from_audio_mix_group as N_0x18eb48cfc41f2ea0;
#[doc(hidden)]
pub use crate::natives::client::clear_objects_inside_garage as N_0x190428512b240692;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_can_leak_petrol as N_0x192547247864dfdd;
#[doc(hidden)]
pub use crate::natives::client::network_register_tunable_float_hash as N_0x1950dae9848a4739;
pub use crate::natives::client::n_0x19853b5b17d77bca as N_0x19853b5b17d77bca;
#[doc(hidden)]
pub use crate::natives::client::sc_licenseplate_add as N_0x1989c6e6f67e76a8;
pub use crate::natives::client::n_0x19af7ed9b9d23058 as N_0x19af7ed9b9d23058;
pub use crate::natives::client::n_0x19bfed045c647c49 as N_0x19bfed045c647c49;
#[doc(hidden)]
pub use crate::natives::client::get_cam_active_view_mode_context as N_0x19cafa3c87f7c2ff;
#[doc(hidden)]
pub use crate::natives::client::task_agitated_action as N_0x19d1b791cb3670fe;
#[doc(hidden)]
pub use crate::natives::client::seethrough_set_hi_light_intensity as N_0x19e50eb6e33e1d28;
pub use crate::natives::client::n_0x1a092bb0c3808b96 as N_0x1a092bb0c3808b96;
#[doc(hidden)]
pub use crate::natives::client::disable_aim_cam_this_update as N_0x1a31fe0049e542f6;
pub use crate::natives::client::n_0x1a330d297aac6bc1 as N_0x1a330d297aac6bc1;
#[doc(hidden)]
pub use crate::natives::client::playstats_robbery_prep as N_0x1a67dfbf1f5c3835;
pub use crate::natives::client::n_0x1a6cbb06e2d0d79d as N_0x1a6cbb06e2d0d79d;
#[doc(hidden)]
pub use crate::natives::client::set_convertible_roof_latch_state as N_0x1a78ad3d8240536f;
pub use crate::natives::client::n_0x1a7ce7cd3e653485 as N_0x1a7ce7cd3e653485;
#[doc(hidden)]
pub use crate::natives::client::add_tcmodifier_override as N_0x1a8e2c8b9cf4549c;
pub use crate::natives::client::n_0x1a8ea222f9c67dbb as N_0x1a8ea222f9c67dbb;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_has_unbreakable_lights as N_0x1aa8a837d2169d94;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_rating as N_0x1accfba3d8dab2ee;
#[doc(hidden)]
pub use crate::natives::client::network_is_player_a_participant_on_script as N_0x1ad5b71586b94820;
#[doc(hidden)]
pub use crate::natives::client::cell_cam_set_horizontal_offset as N_0x1b0b4aeed5b9b41c;
#[doc(hidden)]
pub use crate::natives::client::set_open_rear_doors_on_explosion as N_0x1b212b26dd3c04df;
#[doc(hidden)]
pub use crate::natives::client::get_benchmark_pass_from_command_line as N_0x1b2366c3f2a5c8df;
#[doc(hidden)]
pub use crate::natives::client::set_ped_race_and_voice_group as N_0x1b7abe26cbcbf8c7;
#[doc(hidden)]
pub use crate::natives::client::network_set_player_is_passive as N_0x1b857666604b1a74;
#[doc(hidden)]
pub use crate::natives::client::script_race_player_hit_checkpoint as N_0x1bb299305c3e8c13;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_ramp_sideways_launch_motion as N_0x1bbac99c0bc53656;
pub use crate::natives::client::n_0x1bbc135a4d25edde as N_0x1bbc135a4d25edde;
#[doc(hidden)]
pub use crate::natives::client::enable_vehicle_fanbelt_damage as N_0x1c073274e065c6d2;
#[doc(hidden)]
pub use crate::natives::client::get_achievement_progress as N_0x1c186837d0619335;
#[doc(hidden)]
pub use crate::natives::client::set_pickup_uncollectable as N_0x1c1b69fae509ba97;
#[doc(hidden)]
pub use crate::natives::client::network_can_share_job_cash as N_0x1c2473301b1c66ba;
#[doc(hidden)]
pub use crate::natives::client::terraingrid_set_params as N_0x1c4fc5752bcd8e48;
pub use crate::natives::client::n_0x1c57c94a6446492a as N_0x1c57c94a6446492a;
#[doc(hidden)]
pub use crate::natives::client::stop_script_global_shaking as N_0x1c9d7949fa533490;
#[doc(hidden)]
pub use crate::natives::client::playstats_crate_drop_mission_done as N_0x1cae5d2e3f9a07f0;
#[doc(hidden)]
pub use crate::natives::client::set_transition_out_of_timecycle_modifier as N_0x1cba05ae7bd7ee05;
#[doc(hidden)]
pub use crate::natives::client::replace_hud_colour as N_0x1ccc708f0f850613;
#[doc(hidden)]
pub use crate::natives::client::draw_scaleform_movie_3d_solid as N_0x1ce592fdc749d6f5;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_st as N_0x1cf38d529d7441d9;
pub use crate::natives::client::n_0x1d12a56fc95be92e as N_0x1d12a56fc95be92e;
pub use crate::natives::client::n_0x1d4dc17c38feaff0 as N_0x1d4dc17c38feaff0;
pub use crate::natives::client::n_0x1d610eb0fea716d9 as N_0x1d610eb0fea716d9;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_use_alternate_handling as N_0x1d97d1e3a70a649f;
#[doc(hidden)]
pub use crate::natives::client::get_is_wheels_lowered_state_active as N_0x1da0da9cb3f0c8bf;
pub use crate::natives::client::n_0x1dc9b749e7ae282b as N_0x1dc9b749e7ae282b;
#[doc(hidden)]
pub use crate::natives::client::begin_take_mission_creator_photo as N_0x1dd2139a9a20dce8;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_can_be_locked_on as N_0x1dda078d12879eee;
#[doc(hidden)]
pub use crate::natives::client::ugc_publish as N_0x1de0f5f50d723caa;
pub use crate::natives::client::n_0x1e3f1b1b891a2aaa as N_0x1e3f1b1b891a2aaa;
#[doc(hidden)]
pub use crate::natives::client::remove_all_air_defense_zones as N_0x1e45b34adebee48e;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_messagetext_tu as N_0x1e6611149db3db6b;
pub use crate::natives::client::n_0x1e77fa7a62ee6c4c as N_0x1e77fa7a62ee6c4c;
pub use crate::natives::client::n_0x1e9057a74fd73e23 as N_0x1e9057a74fd73e23;
#[doc(hidden)]
pub use crate::natives::client::get_ped_time_of_death as N_0x1e98817b311ae98a;
#[doc(hidden)]
pub use crate::natives::client::set_race_track_render as N_0x1eac5f91bcbc5073;
#[doc(hidden)]
pub use crate::natives::client::supress_random_event_this_frame as N_0x1eae0a6e978894a2;
#[doc(hidden)]
pub use crate::natives::client::race_gallery_next_blip_sprite as N_0x1eae6dd17b7a5efa;
#[doc(hidden)]
pub use crate::natives::client::streamvol_delete as N_0x1ee7d8df4425f053;
#[doc(hidden)]
pub use crate::natives::client::sc_presence_attr_set_int as N_0x1f1e9682483697c7;
pub use crate::natives::client::n_0x1f2300cb7fa7b7f6 as N_0x1f2300cb7fa7b7f6;
#[doc(hidden)]
pub use crate::natives::client::force_playback_recorded_vehicle_update as N_0x1f2e4e06dea8992b;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_exclude_from_pickup_entity as N_0x1f34b0626c594380;
pub use crate::natives::client::n_0x1f351cf1c6475734 as N_0x1f351cf1c6475734;
#[doc(hidden)]
pub use crate::natives::client::streamvol_create_frustum as N_0x1f3f018bc3afa77c;
#[doc(hidden)]
pub use crate::natives::client::network_clan_get_local_memberships_count as N_0x1f471b79acc90bef;
pub use crate::natives::client::n_0x1f7bc3539f9e0224 as N_0x1f7bc3539f9e0224;
pub use crate::natives::client::n_0x1f8e00fb18239600 as N_0x1f8e00fb18239600;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_act_as_if_high_speed_for_frag_smashing as N_0x1f9fb66f3a3842d2;
#[doc(hidden)]
pub use crate::natives::client::set_ignore_secondary_route_nodes as N_0x1fc289a0c3ff470f;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_headlight_shadows as N_0x1fd09e7390a74d54;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_fmbb_boss_work as N_0x1fda0aa679c9919b;
#[doc(hidden)]
pub use crate::natives::client::script_race_shutdown as N_0x1ff6bf9a63e5757f;
pub use crate::natives::client::n_0x2016c603d6b8987c as N_0x2016c603d6b8987c;
#[doc(hidden)]
pub use crate::natives::client::process_cash_gift as N_0x20194d48eaec9a41;
#[doc(hidden)]
pub use crate::natives::client::hard_attach_cam_to_entity as N_0x202a5ed9ce01d6e7;
#[doc(hidden)]
pub use crate::natives::client::playstats_pi_menu_hide_settings as N_0x203b381133817079;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_can_engine_operate_on_fire as N_0x206bc5dc9d1ac70a;
pub use crate::natives::client::n_0x20746f7b1032a3c7 as N_0x20746f7b1032a3c7;
pub use crate::natives::client::n_0x208784099002bc30 as N_0x208784099002bc30;
#[doc(hidden)]
pub use crate::natives::client::get_cloud_hat_opacity as N_0x20ac25e781ae4a84;
pub use crate::natives::client::n_0x20c6c7e4eb082a7f as N_0x20c6c7e4eb082a7f;
#[doc(hidden)]
pub use crate::natives::client::hide_minimap_interior_map_this_frame as N_0x20fe7fdfeead38c0;
pub use crate::natives::client::n_0x2107a3773771186d as N_0x2107a3773771186d;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_active_for_ped_navigation as N_0x21115bcd6e44656a;
pub use crate::natives::client::n_0x211c4ef450086857 as N_0x211c4ef450086857;
#[doc(hidden)]
pub use crate::natives::client::copy_memory as N_0x213aeb2b90cba7ac;
pub use crate::natives::client::n_0x214cd562a939246a as N_0x214cd562a939246a;
#[doc(hidden)]
pub use crate::natives::client::log_debug_info as N_0x2162c446dfdf38fd;
#[doc(hidden)]
pub use crate::natives::client::get_ped_using_vehicle_door as N_0x218297bf0cfd853b;
#[doc(hidden)]
pub use crate::natives::client::set_train_track_spawn_frequency as N_0x21973bbf8d17edfa;
#[doc(hidden)]
pub use crate::natives::client::streamvol_create_sphere as N_0x219c7b8d53e429fd;
pub use crate::natives::client::n_0x21c235bc64831e5a as N_0x21c235bc64831e5a;
#[doc(hidden)]
pub use crate::natives::client::is_entity_ghosted_to_local_player as N_0x21d04d7bc538c146;
#[doc(hidden)]
pub use crate::natives::client::set_gameplay_cam_vehicle_camera as N_0x21e253a7f8da5dfb;
#[doc(hidden)]
pub use crate::natives::client::set_tv_channel_playlist_at_hour as N_0x2201c576facaebe8;
#[doc(hidden)]
pub use crate::natives::client::force_ped_ai_and_animation_update as N_0x2208438012482a1a;
pub use crate::natives::client::n_0x225798743970412b as N_0x225798743970412b;
pub use crate::natives::client::n_0x226c284c830d0ca8 as N_0x226c284c830d0ca8;
#[doc(hidden)]
pub use crate::natives::client::is_stunt_jump_message_showing as N_0x2272b0a1343129f4;
#[doc(hidden)]
pub use crate::natives::client::set_all_paths_cache_boundingstruct as N_0x228e5c6ad4d74bfd;
#[doc(hidden)]
pub use crate::natives::client::dont_render_in_game_ui as N_0x22a249a53034450a;
#[doc(hidden)]
pub use crate::natives::client::datafile_select_active_file as N_0x22da66936e0fff37;
pub use crate::natives::client::n_0x22e21fbcfc88c149 as N_0x22e21fbcfc88c149;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_horn_sound_index as N_0x22fecb546c276a30;
pub use crate::natives::client::n_0x2302c0264ea58d31 as N_0x2302c0264ea58d31;
#[doc(hidden)]
pub use crate::natives::client::get_current_frontend_menu_version as N_0x2309595ad6145265;
pub use crate::natives::client::n_0x2310a8f9421ebf43 as N_0x2310a8f9421ebf43;
pub use crate::natives::client::n_0x2311dd7159f00582 as N_0x2311dd7159f00582;
pub use crate::natives::client::n_0x23227df0b2115469 as N_0x23227df0b2115469;
#[doc(hidden)]
pub use crate::natives::client::network_add_followers as N_0x236406f60cf216d6;
pub use crate::natives::client::n_0x237440e46d918649 as N_0x237440e46d918649;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_transfer_cash_get_status as N_0x23789e777d14ce44;
#[doc(hidden)]
pub use crate::natives::client::network_has_cached_player_head_blend_data as N_0x237d5336a9a54108;
pub use crate::natives::client::n_0x2382ab11450ae7ba as N_0x2382ab11450ae7ba;
#[doc(hidden)]
pub use crate::natives::client::clear_room_for_game_viewport as N_0x23b59d8912f94246;
#[doc(hidden)]
pub use crate::natives::client::set_backfaceculling as N_0x23ba6b0c2ad7b0d3;
#[doc(hidden)]
pub use crate::natives::client::show_friend_indicator_on_blip as N_0x23c3eb807312f01a;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_objective as N_0x23d69e0465570028;
#[doc(hidden)]
pub use crate::natives::client::network_session_was_invited as N_0x23dfb504655d0ce4;
pub use crate::natives::client::n_0x23f09eadc01449d6 as N_0x23f09eadc01449d6;
pub use crate::natives::client::n_0x241fca5b1aa14f75 as N_0x241fca5b1aa14f75;
#[doc(hidden)]
pub use crate::natives::client::is_floating_help_text_on_screen as N_0x2432784aca090da4;
pub use crate::natives::client::n_0x243296a510b562b6 as N_0x243296a510b562b6;
#[doc(hidden)]
pub use crate::natives::client::network_get_presence_invite_content_id as N_0x24409fc4c55cb22d;
#[doc(hidden)]
pub use crate::natives::client::can_anchor_boat_here as N_0x2467a2d807d37ca3;
#[doc(hidden)]
pub use crate::natives::client::add_ammo_to_ped_by_type as N_0x2472622ce1f2d45f;
pub use crate::natives::client::n_0x247acbc4abbc9d1c as N_0x247acbc4abbc9d1c;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_catalog_item_exists_hash as N_0x247f0f73a182ea0b;
#[doc(hidden)]
pub use crate::natives::client::golf_trail_set_radius as N_0x2485d34e50a22e84;
pub use crate::natives::client::n_0x24a49beaf468dc90 as N_0x24a49beaf468dc90;
pub use crate::natives::client::n_0x24c024ba8379a70a as N_0x24c024ba8379a70a;
#[doc(hidden)]
pub use crate::natives::client::get_global_char_buffer as N_0x24da7d7667fd7b09;
pub use crate::natives::client::n_0x24e4e51fc16305f9 as N_0x24e4e51fc16305f9;
#[doc(hidden)]
pub use crate::natives::client::get_interior_location_and_namehash as N_0x252bdc06b73fa6ea;
pub use crate::natives::client::n_0x25361a96e0f7e419 as N_0x25361a96e0f7e419;
#[doc(hidden)]
pub use crate::natives::client::set_disable_pretend_occupants as N_0x25367de49d64cf16;
pub use crate::natives::client::n_0x2542269291c6ac84 as N_0x2542269291c6ac84;
pub use crate::natives::client::n_0x2555cf7da5473794 as N_0x2555cf7da5473794;
#[doc(hidden)]
pub use crate::natives::client::set_radius_blip_edge as N_0x25615540d894b814;
pub use crate::natives::client::n_0x2570e26be63964e3 as N_0x2570e26be63964e3;
#[doc(hidden)]
pub use crate::natives::client::network_get_position_hash_of_this_script as N_0x257ed0fadf750bcf;
#[doc(hidden)]
pub use crate::natives::client::set_riot_mode_enabled as N_0x2587a48bc88dfadf;
pub use crate::natives::client::n_0x259ba6d4e6f808f1 as N_0x259ba6d4e6f808f1;
pub use crate::natives::client::n_0x25aaa32bdc98f2a3 as N_0x25aaa32bdc98f2a3;
#[doc(hidden)]
pub use crate::natives::client::network_add_entity_displayed_boundaries as N_0x25b99872d588a101;
pub use crate::natives::client::n_0x25d990f8e0e3f13c as N_0x25d990f8e0e3f13c;
#[doc(hidden)]
pub use crate::natives::client::thefeed_hide_this_frame as N_0x25f87b30c382fca7;
pub use crate::natives::client::n_0x25fc3e33a31ad0c9 as N_0x25fc3e33a31ad0c9;
#[doc(hidden)]
pub use crate::natives::client::playstats_defend_contraband as N_0x2605663bd4f23b5d;
#[doc(hidden)]
pub use crate::natives::client::bring_vehicle_to_halt as N_0x260be8f09e326a20;
#[doc(hidden)]
pub use crate::natives::client::get_rayfire_map_object_anim_phase as N_0x260ee4fdbdf4db01;
#[doc(hidden)]
pub use crate::natives::client::network_are_transition_details_valid as N_0x2615aa2a695930c1;
pub use crate::natives::client::n_0x261e97ad7bcf3d40 as N_0x261e97ad7bcf3d40;
#[doc(hidden)]
pub use crate::natives::client::set_director_mode_clear_triggered_flag as N_0x2632482fd6b9ab87;
pub use crate::natives::client::n_0x265559da40b3f327 as N_0x265559da40b3f327;
pub use crate::natives::client::n_0x265635150fb0d82e as N_0x265635150fb0d82e;
#[doc(hidden)]
pub use crate::natives::client::set_ragdoll_blocking_flags as N_0x26695ec767728d84;
#[doc(hidden)]
pub use crate::natives::client::network_allow_remote_attachment_modification as N_0x267c78c60e806b9a;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_in_when_friendly_rot as N_0x26903d9cd1175f2c;
#[doc(hidden)]
pub use crate::natives::client::is_ped_opening_a_door as N_0x26af0e8e30bd2a2c;
pub use crate::natives::client::n_0x26d7399b9587fe89 as N_0x26d7399b9587fe89;
#[doc(hidden)]
pub use crate::natives::client::set_disable_bmx_extra_trick_forces as N_0x26d99d5a82fd18e8;
#[doc(hidden)]
pub use crate::natives::client::set_disable_explode_from_body_damage_on_collision as N_0x26e13d440e7f6064;
#[doc(hidden)]
pub use crate::natives::client::network_get_presence_invite_session_id as N_0x26e1cd96b0903d60;
pub use crate::natives::client::n_0x26f07dd83a5f7f98 as N_0x26f07dd83a5f7f98;
#[doc(hidden)]
pub use crate::natives::client::clear_race_gallery_blips as N_0x2708fc083123f9ff;
pub use crate::natives::client::n_0x271017b9ba825366 as N_0x271017b9ba825366;
#[doc(hidden)]
pub use crate::natives::client::use_script_cam_for_ambient_population_origin_this_frame as N_0x271401846bd26e92;
#[doc(hidden)]
pub use crate::natives::client::does_rope_belong_to_this_script as N_0x271c9d3aca5d6409;
#[doc(hidden)]
pub use crate::natives::client::network_session_mark_visible as N_0x271cc6ab59ebf9a5;
pub use crate::natives::client::n_0x2735233a786b1bef as N_0x2735233a786b1bef;
#[doc(hidden)]
pub use crate::natives::client::ugc_set_bookmarked as N_0x274a1519dfc1094f;
#[doc(hidden)]
pub use crate::natives::client::get_num_tattoo_shop_dlc_items as N_0x278f76c3b0a8f109;
pub use crate::natives::client::n_0x2790f4b17d098e26 as N_0x2790f4b17d098e26;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_generates_engine_shocking_events as N_0x279d50de5652d935;
pub use crate::natives::client::n_0x27aa1c973cacfe63 as N_0x27aa1c973cacfe63;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_bumper_bouncing as N_0x27b926779deb502d;
#[doc(hidden)]
pub use crate::natives::client::cascade_shadows_clear_shadow_sample_type as N_0x27cb772218215325;
pub use crate::natives::client::n_0x27cfb1b1e078cb2d as N_0x27cfb1b1e078cb2d;
#[doc(hidden)]
pub use crate::natives::client::set_particle_fx_bullet_impact_scale as N_0x27e32866e9a5c416;
pub use crate::natives::client::n_0x27f248c3febfaad3 as N_0x27f248c3febfaad3;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_basket_is_full as N_0x27f76cc6c55ad30e;
pub use crate::natives::client::n_0x27feb5254759cde3 as N_0x27feb5254759cde3;
#[doc(hidden)]
pub use crate::natives::client::clear_gps_disabled_zone_at_index as N_0x2801d0012266df07;
#[doc(hidden)]
pub use crate::natives::client::spawnpoints_get_search_result as N_0x280c7e3ac7f56e90;
pub use crate::natives::client::n_0x2818ff6638cb09de as N_0x2818ff6638cb09de;
pub use crate::natives::client::n_0x282b6739644f4347 as N_0x282b6739644f4347;
pub use crate::natives::client::n_0x283b6062a2c01e9b as N_0x283b6062a2c01e9b;
#[doc(hidden)]
pub use crate::natives::client::sc_presence_attr_set_string as N_0x287f1f75d2803595;
pub use crate::natives::client::n_0x288df530c92dad6f as N_0x288df530c92dad6f;
pub use crate::natives::client::n_0x28b022a17b068a3a as N_0x28b022a17b068a3a;
#[doc(hidden)]
pub use crate::natives::client::set_hydraulic_raised as N_0x28b18377eb6e25f6;
pub use crate::natives::client::n_0x28ecb8ac2f607db2 as N_0x28ecb8ac2f607db2;
#[doc(hidden)]
pub use crate::natives::client::reload_map_menu as N_0x2916a928514c9827;
#[doc(hidden)]
pub use crate::natives::client::is_any_ped_rappelling_from_heli as N_0x291e373d483e7ee7;
#[doc(hidden)]
pub use crate::natives::client::network_is_transition_matchmaking as N_0x292564c735375edf;
#[doc(hidden)]
pub use crate::natives::client::draw_textured_poly as N_0x29280002282f1928;
pub use crate::natives::client::n_0x293220da1b46cebc as N_0x293220da1b46cebc;
pub use crate::natives::client::n_0x29682e2ccf21e9b5 as N_0x29682e2ccf21e9b5;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_wheels_deal_damage as N_0x2970eaa18fd5e42f;
#[doc(hidden)]
pub use crate::natives::client::ugc_has_modify_finished as N_0x299ef3c576773506;
#[doc(hidden)]
pub use crate::natives::client::get_heightmap_top_z_for_position as N_0x29c24bfbed8ab8fb;
#[doc(hidden)]
pub use crate::natives::client::set_ped_cloth_events_enabled as N_0x29da3ca8d8b2692d;
#[doc(hidden)]
pub use crate::natives::client::set_cam_view_mode_for_context as N_0x2a2173e46daecd12;
pub use crate::natives::client::n_0x2a251aa48b2b46db as N_0x2a251aa48b2b46db;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_is_context_menu_active as N_0x2a25adc48f87841f;
#[doc(hidden)]
pub use crate::natives::client::override_interior_smoke_name as N_0x2a2a52824db96700;
#[doc(hidden)]
pub use crate::natives::client::set_cutscene_ped_component_variation_from_ped as N_0x2a56c06ebef2b0d9;
#[doc(hidden)]
pub use crate::natives::client::network_explode_heli as N_0x2a5e0621dd815a9a;
#[doc(hidden)]
pub use crate::natives::client::transform_to_car as N_0x2a69ffd1b42bff9e;
#[doc(hidden)]
pub use crate::natives::client::get_commerce_item_num_cats as N_0x2a7776c709904ab0;
pub use crate::natives::client::n_0x2a7cec72c3443bcc as N_0x2a7cec72c3443bcc;
#[doc(hidden)]
pub use crate::natives::client::set_plane_engine_health as N_0x2a86a0475b6a1434;
#[doc(hidden)]
pub use crate::natives::client::queue_operation_to_create_sorted_list_of_photos as N_0x2a893980e96b659a;
#[doc(hidden)]
pub use crate::natives::client::set_trailer_inverse_mass_scale as N_0x2a8f319b392e7b3f;
pub use crate::natives::client::n_0x2a93c46aab1eacc9 as N_0x2a93c46aab1eacc9;
#[doc(hidden)]
pub use crate::natives::client::unblock_speech_context_group as N_0x2acabed337622df2;
#[doc(hidden)]
pub use crate::natives::client::disable_cam_collision_for_entity as N_0x2aed6301f67007d5;
pub use crate::natives::client::n_0x2afc2d19b50797f2 as N_0x2afc2d19b50797f2;
#[doc(hidden)]
pub use crate::natives::client::set_ped_preload_prop_data as N_0x2b16a3bff1fbce49;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_challenge_win as N_0x2b171e6b2f64d8df;
#[doc(hidden)]
pub use crate::natives::client::network_use_high_precision_blending as N_0x2b1813aba29016c5;
pub use crate::natives::client::n_0x2b1c623823db0d9d as N_0x2b1c623823db0d9d;
#[doc(hidden)]
pub use crate::natives::client::get_deep_ocean_scaler as N_0x2b2a2cc86778b619;
#[doc(hidden)]
pub use crate::natives::client::release_script_guid_from_entity as N_0x2b3334bca57cd799;
#[doc(hidden)]
pub use crate::natives::client::network_open_transition_matchmaking as N_0x2b3a8f7ca3a38fde;
pub use crate::natives::client::n_0x2b40a97646381508 as N_0x2b40a97646381508;
#[doc(hidden)]
pub use crate::natives::client::get_ngstat_int_hash as N_0x2b4cdca6f07ff3da;
pub use crate::natives::client::n_0x2b51edbefc301339 as N_0x2b51edbefc301339;
#[doc(hidden)]
pub use crate::natives::client::set_ped_ao_blob_rendering as N_0x2b5aa717a181fb4c;
#[doc(hidden)]
pub use crate::natives::client::get_status_of_mission_repeat_save as N_0x2b5e102e4a42f2bf;
#[doc(hidden)]
pub use crate::natives::client::get_replay_stat_mission_type as N_0x2b626a0150e4d449;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_disable_towing as N_0x2b6747faa9db9d6b;
pub use crate::natives::client::n_0x2b694afcf64e6994 as N_0x2b694afcf64e6994;
#[doc(hidden)]
pub use crate::natives::client::playstats_import_export_mission_done as N_0x2b69f5074c894811;
#[doc(hidden)]
pub use crate::natives::client::set_blip_shrink as N_0x2b6d467dab714e8d;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_stats as N_0x2b7e9a4eaaa93c89;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_is_catalog_valid as N_0x2b949a1e6aec8f6a;
#[doc(hidden)]
pub use crate::natives::client::draw_interactive_sprite as N_0x2bc54a8188768488;
#[doc(hidden)]
pub use crate::natives::client::enable_vehicle_exhaust_pops as N_0x2be4bc731d039d5a;
pub use crate::natives::client::n_0x2bf66d2e7414f686 as N_0x2bf66d2e7414f686;
#[doc(hidden)]
pub use crate::natives::client::disable_moon_cycle_override as N_0x2bf72ad5b41aa739;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_message_pop as N_0x2c015348cf19ca1d;
pub use crate::natives::client::n_0x2c173ae2bdb9385e as N_0x2c173ae2bdb9385e;
#[doc(hidden)]
pub use crate::natives::client::can_cargobob_pick_up_entity as N_0x2c1d8b3b19e517cc;
#[doc(hidden)]
pub use crate::natives::client::set_entity_decals_disabled as N_0x2c2e3dc128f44309;
#[doc(hidden)]
pub use crate::natives::client::enable_moon_cycle_override as N_0x2c328af17210f009;
pub use crate::natives::client::n_0x2c42340f916c5930 as N_0x2c42340f916c5930;
pub use crate::natives::client::n_0x2c4a1590abf43e8b as N_0x2c4a1590abf43e8b;
#[doc(hidden)]
pub use crate::natives::client::set_cam_dof_max_near_in_focus_distance_blend_level as N_0x2c654b4943bddf7c;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_number_of_broken_bones as N_0x2c8cbfe1ea5fc631;
#[doc(hidden)]
pub use crate::natives::client::reserve_network_local_peds as N_0x2c8df5d129595281;
#[doc(hidden)]
pub use crate::natives::client::set_radio_frontend_fade_time as N_0x2c96cdb04fca358e;
pub use crate::natives::client::n_0x2c9f302398e13141 as N_0x2c9f302398e13141;
#[doc(hidden)]
pub use crate::natives::client::pin_interior_in_memory as N_0x2ca429c029ccf247;
#[doc(hidden)]
pub use crate::natives::client::network_get_gamer_status_from_queue as N_0x2cc848a861d01493;
pub use crate::natives::client::n_0x2cd90358f67d0aa8 as N_0x2cd90358f67d0aa8;
#[doc(hidden)]
pub use crate::natives::client::stat_get_number_of_seconds as N_0x2ce056ff3723f00b;
#[doc(hidden)]
pub use crate::natives::client::add_road_node_speed_zone as N_0x2ce544c68fb812a0;
pub use crate::natives::client::n_0x2ce9d95e4051aecd as N_0x2ce9d95e4051aecd;
#[doc(hidden)]
pub use crate::natives::client::network_session_friend_matchmaking as N_0x2cfc76e0d087c994;
pub use crate::natives::client::n_0x2d3b147afad49de0 as N_0x2d3b147afad49de0;
#[doc(hidden)]
pub use crate::natives::client::add_dispatch_spawn_blocking_area as N_0x2d4259f1feb81da9;
#[doc(hidden)]
pub use crate::natives::client::task_move_network_by_name as N_0x2d537ba194896636;
pub use crate::natives::client::n_0x2d5dc831176d0114 as N_0x2d5dc831176d0114;
pub use crate::natives::client::n_0x2d7a9b577e72385e as N_0x2d7a9b577e72385e;
pub use crate::natives::client::n_0x2d874d4ae612a65f as N_0x2d874d4ae612a65f;
pub use crate::natives::client::n_0x2da41ed6e1fcd7a5 as N_0x2da41ed6e1fcd7a5;
pub use crate::natives::client::n_0x2dd39bf3e2f9c47f as N_0x2dd39bf3e2f9c47f;
#[doc(hidden)]
pub use crate::natives::client::pause_toggle_fullscreen_map as N_0x2de6c5e2e996f178;
#[doc(hidden)]
pub use crate::natives::client::get_scaleform_movie_method_return_value_int as N_0x2de7efa66b906036;
#[doc(hidden)]
pub use crate::natives::client::spawnpoints_start_search as N_0x2df9038c90ad5264;
pub use crate::natives::client::n_0x2dfc81c9b9608549 as N_0x2dfc81c9b9608549;
pub use crate::natives::client::n_0x2e0259babc27a327 as N_0x2e0259babc27a327;
pub use crate::natives::client::n_0x2e0bf682cc778d49 as N_0x2e0bf682cc778d49;
#[doc(hidden)]
pub use crate::natives::client::has_menu_layout_changed_event_occurred as N_0x2e22fefa0100275e;
pub use crate::natives::client::n_0x2e4c123d1c8a710e as N_0x2e4c123d1c8a710e;
#[doc(hidden)]
pub use crate::natives::client::leaderboards_write_add_column_long as N_0x2e65248609523599;
#[doc(hidden)]
pub use crate::natives::client::sc_licenseplate_get_plate_data as N_0x2e89990ddff670c3;
#[doc(hidden)]
pub use crate::natives::client::is_commerce_store_open as N_0x2eac52b4019e2782;
#[doc(hidden)]
pub use crate::natives::client::datafile_store_mission_header as N_0x2ed61456317b8178;
pub use crate::natives::client::n_0x2f057596f2bd0061 as N_0x2f057596f2bd0061;
pub use crate::natives::client::n_0x2f074c904d85129e as N_0x2f074c904d85129e;
#[doc(hidden)]
pub use crate::natives::client::get_is_petrol_decal_in_range as N_0x2f09f7976c512404;
pub use crate::natives::client::n_0x2f137b508de238f2 as N_0x2f137b508de238f2;
pub use crate::natives::client::n_0x2f3c3d9f50681de4 as N_0x2f3c3d9f50681de4;
pub use crate::natives::client::n_0x2f41a3bae005e5fa as N_0x2f41a3bae005e5fa;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_session_apply_received_data as N_0x2f41d51ba3bcd1f1;
pub use crate::natives::client::n_0x2f7ceb6520288061 as N_0x2f7ceb6520288061;
pub use crate::natives::client::n_0x2f7f2b26dd3f18ee as N_0x2f7f2b26dd3f18ee;
#[doc(hidden)]
pub use crate::natives::client::set_trailer_attachment_enabled as N_0x2fa2494b47fdd009;
pub use crate::natives::client::n_0x2fa3173480008493 as N_0x2fa3173480008493;
pub use crate::natives::client::n_0x2fab6614ce22e196 as N_0x2fab6614ce22e196;
#[doc(hidden)]
pub use crate::natives::client::network_is_in_platform_party as N_0x2fc5650b0271cb57;
pub use crate::natives::client::n_0x2fcb133ca50a49eb as N_0x2fcb133ca50a49eb;
pub use crate::natives::client::n_0x3001bef2feca3680 as N_0x3001bef2feca3680;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_can_be_used_by_fleeing_peds as N_0x300504b23bd3b711;
#[doc(hidden)]
pub use crate::natives::client::grass_lod_reset_script_areas as N_0x302c91ab2d477f7e;
#[doc(hidden)]
pub use crate::natives::client::network_override_chat_restrictions as N_0x3039ae5ad2c9c0c4;
pub use crate::natives::client::n_0x30432a0118736e00 as N_0x30432a0118736e00;
pub use crate::natives::client::n_0x3044240d2e0fa842 as N_0x3044240d2e0fa842;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_is_published as N_0x3054f114121c21ea;
#[doc(hidden)]
pub use crate::natives::client::ugc_texture_download_request as N_0x308f96458b7087cc;
#[doc(hidden)]
pub use crate::natives::client::presence_event_updatestat_float as N_0x30a6614c1f7799b8;
#[doc(hidden)]
pub use crate::natives::client::script_thread_iterator_get_next_thread_id as N_0x30b4fa1c82dd4b9f;
#[doc(hidden)]
pub use crate::natives::client::is_any_positional_speech_playing as N_0x30ca2ef91d15adf8;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_flight_nozzle_position as N_0x30d779de7c4f6dd3;
#[doc(hidden)]
pub use crate::natives::client::network_set_transition_activity_id as N_0x30de938b516f0ad2;
#[doc(hidden)]
pub use crate::natives::client::is_task_move_network_ready_for_transition as N_0x30ed88d5e0c56a37;
#[doc(hidden)]
pub use crate::natives::client::network_buy_contraband as N_0x30fd873ece50e9f6;
pub use crate::natives::client::n_0x31125fd509d9043f as N_0x31125fd509d9043f;
#[doc(hidden)]
pub use crate::natives::client::add_point_to_gps_custom_route as N_0x311438a071dd9b1a;
#[doc(hidden)]
pub use crate::natives::client::cell_cam_set_vertical_offset as N_0x3117d84efa60f77b;
#[doc(hidden)]
pub use crate::natives::client::golf_trail_set_path as N_0x312342e1a4874f3f;
#[doc(hidden)]
pub use crate::natives::client::get_weapon_damage as N_0x3133b907d8b32053;
pub use crate::natives::client::n_0x31574b1b41268673 as N_0x31574b1b41268673;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_health_bar_colour as N_0x3158c77a7e888ab4;
#[doc(hidden)]
pub use crate::natives::client::remove_mp_gamer_tag as N_0x31698aa80e0223f8;
pub use crate::natives::client::n_0x316db59cd14c1774 as N_0x316db59cd14c1774;
#[doc(hidden)]
pub use crate::natives::client::water_override_set_oceannoiseminamplitude as N_0x31727907b2c43c55;
#[doc(hidden)]
pub use crate::natives::client::thefeed_update_item_texture as N_0x317eba71d7543f52;
#[doc(hidden)]
pub use crate::natives::client::set_pickup_generation_range_multiplier as N_0x318516e02de3ece2;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_my_content as N_0x3195f8dd0d531052;
pub use crate::natives::client::n_0x31ba138f6304fb9f as N_0x31ba138f6304fb9f;
pub use crate::natives::client::n_0x31e90b8873a4cd3b as N_0x31e90b8873a4cd3b;
pub use crate::natives::client::n_0x31f924b53eaddf65 as N_0x31f924b53eaddf65;
pub use crate::natives::client::n_0x324c5aa411da7737 as N_0x324c5aa411da7737;
#[doc(hidden)]
pub use crate::natives::client::stat_save_migration_consume_content_unlock as N_0x3270f67eed31fbc1;
#[doc(hidden)]
pub use crate::natives::client::thefeed_disable_loading_screen_tips as N_0x32888337579a5970;
#[doc(hidden)]
pub use crate::natives::client::get_ped_task_combat_target as N_0x32c27a11307b01cc;
#[doc(hidden)]
pub use crate::natives::client::add_pop_multiplier_sphere as N_0x32c7a7e8c43a1f80;
pub use crate::natives::client::n_0x32cac93c9de73d32 as N_0x32cac93c9de73d32;
#[doc(hidden)]
pub use crate::natives::client::disable_vehicle_turret_movement_this_frame as N_0x32caedf24a583345;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_language as N_0x32dd916f3f7c9672;
pub use crate::natives::client::n_0x32ebd154cb6b8b99 as N_0x32ebd154cb6b8b99;
#[doc(hidden)]
pub use crate::natives::client::set_scaleform_movie_to_use_large_rt as N_0x32f34ff7f617643b;
#[doc(hidden)]
pub use crate::natives::client::apply_ped_blood_by_zone as N_0x3311e47b91edcbbc;
#[doc(hidden)]
pub use crate::natives::client::force_submarine_surface_mode as N_0x33506883545ac0df;
#[doc(hidden)]
pub use crate::natives::client::reset_editor_values as N_0x3353d13f09307691;
#[doc(hidden)]
pub use crate::natives::client::get_heightmap_bottom_z_for_position as N_0x336511a34f2e5185;
pub use crate::natives::client::n_0x336b3d200ab007cb as N_0x336b3d200ab007cb;
#[doc(hidden)]
pub use crate::natives::client::network_spent_purchase_warehouse as N_0x33981d6804e62f49;
#[doc(hidden)]
pub use crate::natives::client::set_ped_can_play_injured_anims as N_0x33a60d8bdd6e508c;
pub use crate::natives::client::n_0x33d47e85b476abcd as N_0x33d47e85b476abcd;
pub use crate::natives::client::n_0x33d72899e24c3365 as N_0x33d72899e24c3365;
#[doc(hidden)]
pub use crate::natives::client::network_get_last_velocity_received as N_0x33de49edf4dde77a;
pub use crate::natives::client::n_0x33df47cc0642061b as N_0x33df47cc0642061b;
#[doc(hidden)]
pub use crate::natives::client::set_position_for_null_conv_ped as N_0x33e3c6c6f2f0b506;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_unlock as N_0x33ee12743ccd6343;
#[doc(hidden)]
pub use crate::natives::client::does_shop_ped_apparel_have_restriction_tag as N_0x341de7ed1d2a1bfd;
#[doc(hidden)]
pub use crate::natives::client::render_fake_pickup_glow as N_0x3430676b11cdf21d;
#[doc(hidden)]
pub use crate::natives::client::is_projectile_type_within_distance as N_0x34318593248c8fb2;
pub use crate::natives::client::n_0x3441cad2f2231923 as N_0x3441cad2f2231923;
pub use crate::natives::client::n_0x346ef3ecaaab149e as N_0x346ef3ecaaab149e;
pub use crate::natives::client::n_0x34770b9ce0e03b91 as N_0x34770b9ce0e03b91;
#[doc(hidden)]
pub use crate::natives::client::get_current_track_sound_name as N_0x34d66bc058019ce0;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_transfer_cash_get_status_2 as N_0x350aa5ebc03d3bd2;
#[doc(hidden)]
pub use crate::natives::client::network_get_average_packet_loss_for_player as N_0x350c23949e43686c;
pub use crate::natives::client::n_0x352e2b5cf420bf3b as N_0x352e2b5cf420bf3b;
#[doc(hidden)]
pub use crate::natives::client::close_bomb_bay_doors as N_0x3556041742a0dc74;
pub use crate::natives::client::n_0x357b152ef96c30b6 as N_0x357b152ef96c30b6;
#[doc(hidden)]
pub use crate::natives::client::get_heightmap_bottom_z_for_area as N_0x3599d741c9ac6310;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_get_mouse_hover_index as N_0x359af31a4b52f5ed;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_get_balance as N_0x35a1b3e1d1315cfa;
pub use crate::natives::client::n_0x35a3cd97b2c0a6d2 as N_0x35a3cd97b2c0a6d2;
pub use crate::natives::client::n_0x35bb21de06784373 as N_0x35bb21de06784373;
pub use crate::natives::client::n_0x35e0654f4bad7971 as N_0x35e0654f4bad7971;
#[doc(hidden)]
pub use crate::natives::client::set_minimap_golf_course_off as N_0x35edd5b2e3ff01c0;
#[doc(hidden)]
pub use crate::natives::client::network_is_tutorial_session_change_pending as N_0x35f0b98a8387274d;
#[doc(hidden)]
pub use crate::natives::client::is_interior_entity_set_active as N_0x35f7dd45e8c0a16d;
#[doc(hidden)]
pub use crate::natives::client::get_requestingnightvision as N_0x35fb78dc42b7bd21;
pub use crate::natives::client::n_0x36391f397731595d as N_0x36391f397731595d;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_current_slipstream_draft as N_0x36492c2f0d134c56;
#[doc(hidden)]
pub use crate::natives::client::network_get_num_script_participants as N_0x3658e8cd94fc121a;
#[doc(hidden)]
pub use crate::natives::client::network_spent_upgrade_truck as N_0x365e877c61d6988b;
#[doc(hidden)]
pub use crate::natives::client::disable_occlusion_this_frame as N_0x3669f1b198dcaa4f;
pub use crate::natives::client::n_0x367ef5e2f439b4c6 as N_0x367ef5e2f439b4c6;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_autoshop_business as N_0x36a7fd5a7194b03e;
#[doc(hidden)]
pub use crate::natives::client::get_time_of_last_ped_weapon_damage as N_0x36b77bb84687c318;
#[doc(hidden)]
pub use crate::natives::client::get_pause_menu_selection as N_0x36c1451a88a09630;
#[doc(hidden)]
pub use crate::natives::client::set_ped_scuba_gear_variation as N_0x36c6984c3ed0c911;
pub use crate::natives::client::n_0x36ccb9be67b970fd as N_0x36ccb9be67b970fd;
pub use crate::natives::client::n_0x36de109527a2c0c4 as N_0x36de109527a2c0c4;
pub use crate::natives::client::n_0x36f1b38855f2a8df as N_0x36f1b38855f2a8df;
pub use crate::natives::client::n_0x36f32de87082343e as N_0x36f32de87082343e;
pub use crate::natives::client::n_0x36f6626459d91457 as N_0x36f6626459d91457;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_file_version as N_0x37025b27d9b658b1;
#[doc(hidden)]
pub use crate::natives::client::start_shape_test_bound as N_0x37181417ce7c8900;
#[doc(hidden)]
pub use crate::natives::client::is_object_entirely_inside_garage as N_0x372ef6699146a1e4;
#[doc(hidden)]
pub use crate::natives::client::stabilise_entity_attached_to_heli as N_0x374706271354cb18;
#[doc(hidden)]
pub use crate::natives::client::set_mobile_phone_dof_state as N_0x375a706a5c2fd084;
#[doc(hidden)]
pub use crate::natives::client::find_vehicle_carrying_this_entity as N_0x375e7fc44f21c8ab;
#[doc(hidden)]
pub use crate::natives::client::network_get_unreliable_resend_count_for_player as N_0x3765c3a3e8192e10;
#[doc(hidden)]
pub use crate::natives::client::network_add_entity_angled_area as N_0x376c6375ba60293a;
#[doc(hidden)]
pub use crate::natives::client::is_ped_swapping_weapon as N_0x3795688a307e1eb6;
#[doc(hidden)]
pub use crate::natives::client::network_is_transition_open_to_matchmaking as N_0x37a4494483b9f5c9;
pub use crate::natives::client::n_0x37d5f739fd494675 as N_0x37d5f739fd494675;
#[doc(hidden)]
pub use crate::natives::client::save_benchmark_recording as N_0x37deb0aa183fb6d8;
#[doc(hidden)]
pub use crate::natives::client::set_forklift_fork_height as N_0x37ebbf3117bd6a25;
pub use crate::natives::client::n_0x380b4968d1e09e55 as N_0x380b4968d1e09e55;
pub use crate::natives::client::n_0x38491439b6ba7f7d as N_0x38491439b6ba7f7d;
pub use crate::natives::client::n_0x3855fb5eb2c5e8b2 as N_0x3855fb5eb2c5e8b2;
#[doc(hidden)]
pub use crate::natives::client::set_warning_message_with_header_extended as N_0x38b55259c2e078ed;
pub use crate::natives::client::n_0x38b7c51ab1edc7d8 as N_0x38b7c51ab1edc7d8;
pub use crate::natives::client::n_0x38baaa5dd4c9d19f as N_0x38baaa5dd4c9d19f;
pub use crate::natives::client::n_0x38c1cb1cb119a016 as N_0x38c1cb1cb119a016;
#[doc(hidden)]
pub use crate::natives::client::is_player_battle_aware as N_0x38d28da81e4e9bf9;
#[doc(hidden)]
pub use crate::natives::client::set_entity_cleanup_by_engine as N_0x3910051ccecdb00c;
#[doc(hidden)]
pub use crate::natives::client::set_tyre_softness_multiplier as N_0x392183bb9ea57697;
pub use crate::natives::client::n_0x393bd2275ceb7793 as N_0x393bd2275ceb7793;
pub use crate::natives::client::n_0x39455bf4f4f55186 as N_0x39455bf4f4f55186;
#[doc(hidden)]
pub use crate::natives::client::set_synchronized_scene_hold_last_frame as N_0x394b9cd12435c981;
#[doc(hidden)]
pub use crate::natives::client::has_entity_clear_los_to_entity_2 as N_0x394bde2a7bba031e;
pub use crate::natives::client::n_0x394cd08e31313c28 as N_0x394cd08e31313c28;
pub use crate::natives::client::n_0x397baa01068baa96 as N_0x397baa01068baa96;
pub use crate::natives::client::n_0x39917e1b4cb0f911 as N_0x39917e1b4cb0f911;
pub use crate::natives::client::n_0x39a5fb7eaf150840 as N_0x39a5fb7eaf150840;
#[doc(hidden)]
pub use crate::natives::client::set_colour_of_next_text_component as N_0x39bbf623fc803eac;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_checkout_start as N_0x39be7cea8d9cc8e6;
#[doc(hidden)]
pub use crate::natives::client::set_ped_preload_variation_data as N_0x39d55a620fcb6a3a;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_hash as N_0x3a17a27d75c74887;
#[doc(hidden)]
pub use crate::natives::client::cloud_did_request_succeed as N_0x3a3d5568af297cd5;
#[doc(hidden)]
pub use crate::natives::client::get_music_vol_slider as N_0x3a48ab4445d499be;
#[doc(hidden)]
pub use crate::natives::client::network_can_bet as N_0x3a54e33660ded67f;
#[doc(hidden)]
pub use crate::natives::client::network_register_tunable_int_hash as N_0x3a8b55fda4c8ddef;
#[doc(hidden)]
pub use crate::natives::client::are_outrigger_legs_deployed as N_0x3a9128352eac9e85;
pub use crate::natives::client::n_0x3b2fd68db5f8331c as N_0x3b2fd68db5f8331c;
#[doc(hidden)]
pub use crate::natives::client::network_get_player_tutorial_session_instance as N_0x3b39236746714134;
pub use crate::natives::client::n_0x3b458ddb57038f08 as N_0x3b458ddb57038f08;
#[doc(hidden)]
pub use crate::natives::client::is_frontend_ready_for_control as N_0x3bab9a4e4f2ff5c7;
#[doc(hidden)]
pub use crate::natives::client::landing_menu_is_active as N_0x3bbbd13e5041a79e;
pub use crate::natives::client::n_0x3bd770d281982db5 as N_0x3bd770d281982db5;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_catalog_is_ready as N_0x3c4487461e9b0dcb;
pub use crate::natives::client::n_0x3c5c1e2c2ff814b1 as N_0x3c5c1e2c2ff814b1;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_begin_service as N_0x3c5fd37b5499582e;
#[doc(hidden)]
pub use crate::natives::client::spawnpoints_is_search_active as N_0x3c67506996001f5e;
pub use crate::natives::client::n_0x3c788e7f6438754d as N_0x3c788e7f6438754d;
#[doc(hidden)]
pub use crate::natives::client::network_query_respawn_results as N_0x3c891a251567dfce;
#[doc(hidden)]
pub use crate::natives::client::set_pause_menu_ped_lighting as N_0x3ca6050692bc61b0;
#[doc(hidden)]
pub use crate::natives::client::audio_is_scripted_music_playing as N_0x3d120012440e6683;
#[doc(hidden)]
pub use crate::natives::client::start_gps_multi_route as N_0x3d3d15af7bcaaf83;
#[doc(hidden)]
pub use crate::natives::client::get_used_creator_model_memory_percentage as N_0x3d3d8b3be5a83d35;
#[doc(hidden)]
pub use crate::natives::client::switch_to_input_mapping_scheme as N_0x3d42b92563939375;
#[doc(hidden)]
pub use crate::natives::client::is_mouse_rolled_over_instructional_buttons as N_0x3d9acb1eb139e702;
#[doc(hidden)]
pub use crate::natives::client::network_initialize_cash as N_0x3da5ecd1a56cba6d;
#[doc(hidden)]
pub use crate::natives::client::network_get_presence_invite_from_admin as N_0x3dbf2df0aeb7d289;
#[doc(hidden)]
pub use crate::natives::client::set_gps_multi_route_render as N_0x3dda37128dd1aca8;
pub use crate::natives::client::n_0x3de3aa516fb126a4 as N_0x3de3aa516fb126a4;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_parachute_active as N_0x3de51e9c80b116cf;
#[doc(hidden)]
pub use crate::natives::client::save_high_quality_photo as N_0x3dec726c25a11bac;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_xenon_lights_color as N_0x3dff319a831e0cdb;
#[doc(hidden)]
pub use crate::natives::client::network_set_rich_presence_string as N_0x3e200c2bcf4164eb;
pub use crate::natives::client::n_0x3e38e28a1d80ddf6 as N_0x3e38e28a1d80ddf6;
#[doc(hidden)]
pub use crate::natives::client::set_veh_has_radio_override as N_0x3e45765f3fbb582f;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_warehouse as N_0x3e4adaff1830f146;
#[doc(hidden)]
pub use crate::natives::client::get_current_radio_track_playback_time as N_0x3e65cde5215832c1;
#[doc(hidden)]
pub use crate::natives::client::is_ped_lipstick_color_valid_2 as N_0x3e802f11fbe27674;
pub use crate::natives::client::n_0x3e9679c1dfcf422c as N_0x3e9679c1dfcf422c;
pub use crate::natives::client::n_0x3ebeac6c3f81f6bd as N_0x3ebeac6c3f81f6bd;
#[doc(hidden)]
pub use crate::natives::client::set_heli_tail_boom_can_break_off as N_0x3ec8bf18aa453fe9;
#[doc(hidden)]
pub use crate::natives::client::next_onscreen_keyboard_result_will_display_using_these_fonts as N_0x3ed1438c1f5c6612;
#[doc(hidden)]
pub use crate::natives::client::set_pickup_hidden_when_uncollectable as N_0x3ed2b83ab2e82799;
#[doc(hidden)]
pub use crate::natives::client::get_north_radar_blip as N_0x3f0cf9cb7e589b88;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_personal_vehicle as N_0x3f4d00167e41e0ad;
#[doc(hidden)]
pub use crate::natives::client::network_session_set_matchmaking_property_id as N_0x3f52e880aaf6c8ca;
#[doc(hidden)]
pub use crate::natives::client::set_health_hud_display_values as N_0x3f5cc444dcaaa8f2;
#[doc(hidden)]
pub use crate::natives::client::set_ped_helmet_unk as N_0x3f7325574e41b44d;
#[doc(hidden)]
pub use crate::natives::client::network_has_transition_invite_been_acked as N_0x3f9990bf5f22759c;
pub use crate::natives::client::n_0x3fa36981311fa4ff as N_0x3fa36981311fa4ff;
pub use crate::natives::client::n_0x3fc795691834481d as N_0x3fc795691834481d;
pub use crate::natives::client::n_0x4008edf7d6e48175 as N_0x4008edf7d6e48175;
#[doc(hidden)]
pub use crate::natives::client::display_hud_when_paused_this_frame as N_0x402f9ed62087e898;
#[doc(hidden)]
pub use crate::natives::client::water_override_set_oceanwaveamplitude as N_0x405591ec8fd9096d;
#[doc(hidden)]
pub use crate::natives::client::set_heli_main_rotor_health as N_0x4056ea1105f5abd7;
pub use crate::natives::client::n_0x405dc2aef6af95b9 as N_0x405dc2aef6af95b9;
#[doc(hidden)]
pub use crate::natives::client::network_disable_proximity_migration as N_0x407091cf6037118e;
#[doc(hidden)]
pub use crate::natives::client::hint_mission_audio_bank as N_0x40763ea7b9b783e7;
pub use crate::natives::client::n_0x407dc5e97db1a4d3 as N_0x407dc5e97db1a4d3;
#[doc(hidden)]
pub use crate::natives::client::set_render_hd_only as N_0x40aefd1a244741f2;
#[doc(hidden)]
pub use crate::natives::client::return_two as N_0x40afb081f8add4ee;
#[doc(hidden)]
pub use crate::natives::client::set_ped_voice_full as N_0x40cf0d12d142a9e8;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_cached_description as N_0x40f7e66472df3e5c;
#[doc(hidden)]
pub use crate::natives::client::network_access_tunable_int_hash as N_0x40fce03e50e8dbe8;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_exclusive_driver as N_0x41062318f23ed854;
pub use crate::natives::client::n_0x4128464231e3ca0b as N_0x4128464231e3ca0b;
pub use crate::natives::client::n_0x41290b40fa63e6da as N_0x41290b40fa63e6da;
pub use crate::natives::client::n_0x412f1364fa066cfb as N_0x412f1364fa066cfb;
#[doc(hidden)]
pub use crate::natives::client::set_pm_warningscreen_active as N_0x41350b4fc28e3941;
#[doc(hidden)]
pub use crate::natives::client::is_hovering_over_mission_creator_blip as N_0x4167efe0527d706e;
#[doc(hidden)]
pub use crate::natives::client::sc_get_has_achievement_been_passed as N_0x418dc16fae452c1c;
#[doc(hidden)]
pub use crate::natives::client::network_set_in_spectator_mode_extended as N_0x419594e137637120;
pub use crate::natives::client::n_0x419615486bbf1956 as N_0x419615486bbf1956;
#[doc(hidden)]
pub use crate::natives::client::is_plane_landing_gear_intact as N_0x4198ab0022b15f87;
#[doc(hidden)]
pub use crate::natives::client::set_transform_to_submarine_uses_alternate_input as N_0x41b9fb92eded32a6;
#[doc(hidden)]
pub use crate::natives::client::set_cutscene_can_be_skipped as N_0x41faa8fb2ece8720;
#[doc(hidden)]
pub use crate::natives::client::deactivate_interior_entity_set as N_0x420bd37289eee162;
#[doc(hidden)]
pub use crate::natives::client::set_third_person_aim_cam_near_clip_this_update as N_0x42156508606de65e;
#[doc(hidden)]
pub use crate::natives::client::network_have_ros_leaderboard_write_priv as N_0x422d396f80a96547;
#[doc(hidden)]
pub use crate::natives::client::network_is_entity_fading as N_0x422f32cc7e56abad;
pub use crate::natives::client::n_0x4237e822315d8ba9 as N_0x4237e822315d8ba9;
#[doc(hidden)]
pub use crate::natives::client::set_gameplay_cam_hash as N_0x425a920fdb9a0dda;
pub use crate::natives::client::n_0x425aecf167663f48 as N_0x425aecf167663f48;
#[doc(hidden)]
pub use crate::natives::client::reserve_network_local_vehicles as N_0x42613035157e4208;
pub use crate::natives::client::n_0x4282e08174868be3 as N_0x4282e08174868be3;
pub use crate::natives::client::n_0x428ad3e26c8d9eb0 as N_0x428ad3e26c8d9eb0;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_can_save_in_garage as N_0x428baccdf5e26ead;
#[doc(hidden)]
pub use crate::natives::client::leaderboards_deaths as N_0x428eaf89e24f6c36;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_number_of_broken_off_bones as N_0x42a4beb35d372407;
#[doc(hidden)]
pub use crate::natives::client::set_thread_priority as N_0x42b65deef2edf2a1;
#[doc(hidden)]
pub use crate::natives::client::network_request_cloud_tunables as N_0x42fb3b532d526e6c;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_business_battle as N_0x42fce14f50f27291;
pub use crate::natives::client::n_0x430a7631a84c9be7 as N_0x430a7631a84c9be7;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_not_badsport as N_0x4337511fa8221d36;
pub use crate::natives::client::n_0x4348bfda56023a2f as N_0x4348bfda56023a2f;
#[doc(hidden)]
pub use crate::natives::client::reset_benchmark_recording as N_0x437138b6a830166a;
#[doc(hidden)]
pub use crate::natives::client::facebook_is_available as N_0x43865688ae10f0d7;
#[doc(hidden)]
pub use crate::natives::client::set_beast_mode_active as N_0x438822c279b73b93;
#[doc(hidden)]
pub use crate::natives::client::set_special_flight_mode_target_ratio as N_0x438b3d7ca026fe91;
#[doc(hidden)]
pub use crate::natives::client::network_clear_follow_invite as N_0x439bfde3cd0610f6;
#[doc(hidden)]
pub use crate::natives::client::get_is_arena_prop_physics_disabled as N_0x43c677f1e1158005;
#[doc(hidden)]
pub use crate::natives::client::allow_player_switch_pan as N_0x43d1680c6d19a8e9;
#[doc(hidden)]
pub use crate::natives::client::get_length_of_literal_string_in_bytes as N_0x43e4111189e54f0e;
#[doc(hidden)]
pub use crate::natives::client::network_close_transition_matchmaking as N_0x43f4dba69710e01e;
pub use crate::natives::client::n_0x43fa0dfc5df87815 as N_0x43fa0dfc5df87815;
pub use crate::natives::client::n_0x43fa7cbe20dab219 as N_0x43fa7cbe20dab219;
pub use crate::natives::client::n_0x4419966c9936071a as N_0x4419966c9936071a;
pub use crate::natives::client::n_0x444c4525ece0a4b9 as N_0x444c4525ece0a4b9;
#[doc(hidden)]
pub use crate::natives::client::set_checkpoint_icon_scale as N_0x44621483ff966526;
pub use crate::natives::client::n_0x44919cc079bb60bf as N_0x44919cc079bb60bf;
#[doc(hidden)]
pub use crate::natives::client::queue_mission_repeat_save as N_0x44a0bdc559b35f6e;
pub use crate::natives::client::n_0x44aca259d67651db as N_0x44aca259d67651db;
#[doc(hidden)]
pub use crate::natives::client::network_check_data_manager_succeeded_for_handle as N_0x44b37cdcae765aae;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_weapon_restricted_ammo as N_0x44cd1f493db2a0a6;
#[doc(hidden)]
pub use crate::natives::client::fire_air_defense_weapon as N_0x44f1012b69313374;
pub use crate::natives::client::n_0x450819d8cf90c416 as N_0x450819d8cf90c416;
#[doc(hidden)]
pub use crate::natives::client::get_ped_helmet_stored_hat_prop_index as N_0x451294e859ecc018;
#[doc(hidden)]
pub use crate::natives::client::is_ped_doing_beast_jump as N_0x451d05012ccec234;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_mod_identifier_hash as N_0x4593cf82aa179706;
#[doc(hidden)]
pub use crate::natives::client::get_timecycle_transition_modifier_index as N_0x459fd2c8d0ab78bc;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_unk_damage_multiplier as N_0x45a561a9421ab6ad;
#[doc(hidden)]
pub use crate::natives::client::network_quit_mp_to_desktop as N_0x45a83257ed02d9bc;
pub use crate::natives::client::n_0x45e816772e93a9db as N_0x45e816772e93a9db;
#[doc(hidden)]
pub use crate::natives::client::network_add_map_entity_to_synchronised_scene as N_0x45f35c0edc33b03b;
#[doc(hidden)]
pub use crate::natives::client::playstats_director_mode as N_0x46326e13da4e0546;
#[doc(hidden)]
pub use crate::natives::client::ugc_update_mission as N_0x4645de9980999e93;
#[doc(hidden)]
pub use crate::natives::client::has_closest_object_of_type_been_completely_destroyed as N_0x46494a2475701343;
#[doc(hidden)]
pub use crate::natives::client::set_disable_vehicle_petrol_tank_fires as N_0x465bf26ab9684352;
#[doc(hidden)]
pub use crate::natives::client::finalize_head_blend as N_0x4668d80430d6c299;
pub use crate::natives::client::n_0x4669b3ed80f24b4e as N_0x4669b3ed80f24b4e;
#[doc(hidden)]
pub use crate::natives::client::cell_cam_set_head_height as N_0x466da42c89865553;
#[doc(hidden)]
pub use crate::natives::client::has_network_time_started as N_0x46718aceedeafc84;
#[doc(hidden)]
pub use crate::natives::client::switch_to_input_mapping_scheme_2 as N_0x4683149ed1dde7a1;
pub use crate::natives::client::n_0x469f2ecdec046337 as N_0x469f2ecdec046337;
pub use crate::natives::client::n_0x46b05bcae43856b0 as N_0x46b05bcae43856b0;
pub use crate::natives::client::n_0x46d1a61a21f566fc as N_0x46d1a61a21f566fc;
pub use crate::natives::client::n_0x46f3add1e2d5baf2 as N_0x46f3add1e2d5baf2;
#[doc(hidden)]
pub use crate::natives::client::get_entity_bone_position_2 as N_0x46f8696933a63c9b;
#[doc(hidden)]
pub use crate::natives::client::trigger_script_crc_check_on_player as N_0x46fb3ed415c7641c;
pub use crate::natives::client::n_0x472397322e92a856 as N_0x472397322e92a856;
#[doc(hidden)]
pub use crate::natives::client::remote_cheat_detected as N_0x472841a026d26d8b;
#[doc(hidden)]
pub use crate::natives::client::get_current_number_of_cloud_photos as N_0x473151ebc762c6da;
pub use crate::natives::client::n_0x4737980e8a283806 as N_0x4737980e8a283806;
#[doc(hidden)]
pub use crate::natives::client::get_benchmark_iterations_from_command_line as N_0x4750fc27570311ec;
#[doc(hidden)]
pub use crate::natives::client::set_weapon_damage_modifier as N_0x4757f00bc6323cfe;
#[doc(hidden)]
pub use crate::natives::client::instantly_fill_ped_population as N_0x4759cc730f947c81;
#[doc(hidden)]
pub use crate::natives::client::playstats_award_badsport as N_0x47b32f5611e6e483;
#[doc(hidden)]
pub use crate::natives::client::set_cam_dof_focal_length_multiplier as N_0x47b595d60664cffa;
pub use crate::natives::client::n_0x4811bbac21c5fcd5 as N_0x4811bbac21c5fcd5;
pub use crate::natives::client::n_0x483aca1176ca93f1 as N_0x483aca1176ca93f1;
#[doc(hidden)]
pub use crate::natives::client::get_ped_hair_rgb_color as N_0x4852fc386e2e1bb5;
#[doc(hidden)]
pub use crate::natives::client::set_gameplay_cam_relative_rotation as N_0x48608c3464f58ab4;
pub use crate::natives::client::n_0x48621c9fca3ebd28 as N_0x48621c9fca3ebd28;
#[doc(hidden)]
pub use crate::natives::client::load_mission_creator_photo as N_0x4862437a486f91b0;
pub use crate::natives::client::n_0x487912fd248efddf as N_0x487912fd248efddf;
pub use crate::natives::client::n_0x4879e4fe39074cdf as N_0x4879e4fe39074cdf;
#[doc(hidden)]
pub use crate::natives::client::custom_menu_coordinates as N_0x487a82c650eb7799;
#[doc(hidden)]
pub use crate::natives::client::hud_display_loading_screen_tips as N_0x488043841bbe156f;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_redraw_instructional_buttons as N_0x4895bdea16e7c080;
#[doc(hidden)]
pub use crate::natives::client::instantly_fill_vehicle_population as N_0x48adc8a773564670;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_slipstream_leader as N_0x48c633e94a8142a7;
pub use crate::natives::client::n_0x48f069265a0e4bec as N_0x48f069265a0e4bec;
pub use crate::natives::client::n_0x490861b88f4fd846 as N_0x490861b88f4fd846;
#[doc(hidden)]
pub use crate::natives::client::disable_cam_collision_for_object as N_0x49482f9fcd825aaa;
#[doc(hidden)]
pub use crate::natives::client::network_get_presence_invite_inviter as N_0x4962cc4aa2f345b7;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_mod_color_2_name as N_0x4967a516ed23a5a1;
#[doc(hidden)]
pub use crate::natives::client::localization_get_system_language as N_0x497420e022796b3f;
#[doc(hidden)]
pub use crate::natives::client::set_transform_rate_for_animation as N_0x498218259fb7c72d;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_transfer_cash_set_telemetry_nonce_seed as N_0x498c1e05ce5f7877;
#[doc(hidden)]
pub use crate::natives::client::set_wanted_level_hidden_evasion_time as N_0x49b856b1360c47c7;
#[doc(hidden)]
pub use crate::natives::client::does_context_exist_for_this_ped as N_0x49b99bf3fda89a7a;
#[doc(hidden)]
pub use crate::natives::client::activate_rockstar_editor as N_0x49da8145672b2725;
pub use crate::natives::client::n_0x49e50bdb8ba4dab2 as N_0x49e50bdb8ba4dab2;
#[doc(hidden)]
pub use crate::natives::client::network_session_set_matchmaking_group as N_0x49ec8030f5015f8b;
#[doc(hidden)]
pub use crate::natives::client::thefeed_set_animpostfx_sound as N_0x4a0c7c9bb10abb36;
#[doc(hidden)]
pub use crate::natives::client::network_entity_area_is_occupied as N_0x4a2d4e8bf4265b0f;
#[doc(hidden)]
pub use crate::natives::client::remove_object_high_detail_model as N_0x4a39db43e47cf3aa;
pub use crate::natives::client::n_0x4a7d6e727f941747 as N_0x4a7d6e727f941747;
#[doc(hidden)]
pub use crate::natives::client::get_standard_blip_enum_id as N_0x4a9923385bdb9dad;
pub use crate::natives::client::n_0x4a9fde3a5a6d0437 as N_0x4a9fde3a5a6d0437;
pub use crate::natives::client::n_0x4ad280eb48b2d8e6 as N_0x4ad280eb48b2d8e6;
pub use crate::natives::client::n_0x4ad490ae1536933b as N_0x4ad490ae1536933b;
#[doc(hidden)]
pub use crate::natives::client::request_tennis_banks as N_0x4ada3f19be4a6047;
pub use crate::natives::client::n_0x4af92acd3141d96c as N_0x4af92acd3141d96c;
pub use crate::natives::client::n_0x4aff7e02e485e92b as N_0x4aff7e02e485e92b;
#[doc(hidden)]
pub use crate::natives::client::set_checkpoint_icon_height as N_0x4b5b4da5d79f1943;
pub use crate::natives::client::n_0x4b5b620c9b59ed34 as N_0x4b5b620c9b59ed34;
#[doc(hidden)]
pub use crate::natives::client::set_disable_decal_rendering_this_frame as N_0x4b5cfc83122df602;
#[doc(hidden)]
pub use crate::natives::client::network_set_entity_ghosted_with_owner as N_0x4ba166079d658ed4;
#[doc(hidden)]
pub use crate::natives::client::network_start_respawn_search_in_angled_area_for_player as N_0x4ba92a18502bca61;
#[doc(hidden)]
pub use crate::natives::client::door_system_get_door_pending_state as N_0x4bc2854478f3a749;
pub use crate::natives::client::n_0x4c134b4df76025d0 as N_0x4c134b4df76025d0;
pub use crate::natives::client::n_0x4c2330e61d3deb56 as N_0x4c2330e61d3deb56;
pub use crate::natives::client::n_0x4c2a9fdc22377075 as N_0x4c2a9fdc22377075;
pub use crate::natives::client::n_0x4c3b75694f7e0d9c as N_0x4c3b75694f7e0d9c;
#[doc(hidden)]
pub use crate::natives::client::cloud_has_request_completed as N_0x4c61b39930d045da;
#[doc(hidden)]
pub use crate::natives::client::set_cutscene_entity_streaming_flags as N_0x4c61c75bee8184c2;
#[doc(hidden)]
pub use crate::natives::client::set_plane_propellers_health as N_0x4c815eb175086f84;
pub use crate::natives::client::n_0x4c89fe2bdeb3f169 as N_0x4c89fe2bdeb3f169;
pub use crate::natives::client::n_0x4c9034162368e206 as N_0x4c9034162368e206;
#[doc(hidden)]
pub use crate::natives::client::get_fake_wanted_level as N_0x4c9296cbcd1b971e;
#[doc(hidden)]
pub use crate::natives::client::network_get_destroyer_of_entity as N_0x4caca84440fa26f6;
pub use crate::natives::client::n_0x4cebc1ed31e8925e as N_0x4cebc1ed31e8925e;
pub use crate::natives::client::n_0x4d02279c83be69fe as N_0x4d02279c83be69fe;
#[doc(hidden)]
pub use crate::natives::client::get_weapon_component_variant_extra_component_model as N_0x4d1cb8dc40208a17;
#[doc(hidden)]
pub use crate::natives::client::set_object_allow_low_lod_buoyancy as N_0x4d89d607cb3dd1d2;
pub use crate::natives::client::n_0x4d953df78ebf8158 as N_0x4d953df78ebf8158;
pub use crate::natives::client::n_0x4d9d109f63fee1d4 as N_0x4d9d109f63fee1d4;
pub use crate::natives::client::n_0x4dc416f246a41fc8 as N_0x4dc416f246a41fc8;
#[doc(hidden)]
pub use crate::natives::client::activity_feed_create as N_0x4dcdf92bf64236cd;
pub use crate::natives::client::n_0x4df7cfff471a7fb1 as N_0x4df7cfff471a7fb1;
#[doc(hidden)]
pub use crate::natives::client::datafile_update_save_to_cloud as N_0x4dfdd9eb705f8140;
#[doc(hidden)]
pub use crate::natives::client::set_text_justification as N_0x4e096588b13ffeca;
#[doc(hidden)]
pub use crate::natives::client::force_music_track_list as N_0x4e0af9114608257c;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_damage_modifier as N_0x4e20d2a627011e8e;
#[doc(hidden)]
pub use crate::natives::client::is_navigating_menu_content as N_0x4e3cd0ef8a489541;
#[doc(hidden)]
pub use crate::natives::client::set_custom_radio_track_list as N_0x4e404a9361f75bb2;
#[doc(hidden)]
pub use crate::natives::client::does_vehicle_allow_rappel as N_0x4e417c547182c84d;
pub use crate::natives::client::n_0x4e52e752c76e7e7a as N_0x4e52e752c76e7e7a;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_rating_negative_count as N_0x4e548c0d7ae39ff9;
#[doc(hidden)]
pub use crate::natives::client::set_police_focus_will_track_vehicle as N_0x4e74e62e0a97e901;
#[doc(hidden)]
pub use crate::natives::client::set_ped_emissive_intensity as N_0x4e90d746056e273d;
#[doc(hidden)]
pub use crate::natives::client::is_mp_gamer_tag_active as N_0x4e929e7a5796fd26;
#[doc(hidden)]
pub use crate::natives::client::set_player_is_in_animal_form as N_0x4ebb7e87aa0dbed4;
pub use crate::natives::client::n_0x4ed9c8d6da297639 as N_0x4ed9c8d6da297639;
#[doc(hidden)]
pub use crate::natives::client::force_use_audio_game_object as N_0x4f0c413926060b38;
#[doc(hidden)]
pub use crate::natives::client::cloud_check_availability as N_0x4f18196c8d38768d;
#[doc(hidden)]
pub use crate::natives::client::is_in_vehicle_cam_disabled as N_0x4f32c0d5a90a9b40;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_node_is_switched_off as N_0x4f5070aa58f69279;
#[doc(hidden)]
pub use crate::natives::client::get_disabled_control_unbound_normal as N_0x4f8a26a890fd62fb;
pub use crate::natives::client::n_0x4fcd976da686580c as N_0x4fcd976da686580c;
pub use crate::natives::client::n_0x4fcdbd3f0a813c25 as N_0x4fcdbd3f0a813c25;
#[doc(hidden)]
pub use crate::natives::client::stat_save_migration_cancel as N_0x4fef53183c3c6414;
#[doc(hidden)]
pub use crate::natives::client::extend_world_boundary_for_player as N_0x5006d96c995a5827;
#[doc(hidden)]
pub use crate::natives::client::disable_individual_plane_propeller as N_0x500873a45724c863;
#[doc(hidden)]
pub use crate::natives::client::playstats_background_script_action as N_0x5009dfd741329729;
#[doc(hidden)]
pub use crate::natives::client::playstats_earned_mc_points as N_0x501478855a6074ce;
#[doc(hidden)]
pub use crate::natives::client::set_ped_cycle_vehicle_weapons_only as N_0x50276ef8172f5f12;
#[doc(hidden)]
pub use crate::natives::client::set_fly_cam_horizontal_response as N_0x503f5920162365b2;
#[doc(hidden)]
pub use crate::natives::client::set_interior_zoom_level_increased as N_0x504dfe62a1692296;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_has_kers as N_0x50634e348c8d44ef;
pub use crate::natives::client::n_0x5068f488ddb54dd8 as N_0x5068f488ddb54dd8;
#[doc(hidden)]
pub use crate::natives::client::get_pickup_object as N_0x5099bc55630b25ae;
pub use crate::natives::client::n_0x50a8a36201dbf83e as N_0x50a8a36201dbf83e;
#[doc(hidden)]
pub use crate::natives::client::enable_script_cull_model_this_frame as N_0x50c375537449f369;
#[doc(hidden)]
pub use crate::natives::client::setup_shop_ped_apparel_query as N_0x50f457823ce6eb5f;
pub use crate::natives::client::n_0x511f1a683387c7e2 as N_0x511f1a683387c7e2;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_ai_target_kill as N_0x515b4a22e4d3c6d7;
#[doc(hidden)]
pub use crate::natives::client::playstats_ban_alert as N_0x516fc96eb88eefe5;
#[doc(hidden)]
pub use crate::natives::client::network_spent_vip_utility_charges as N_0x5182a339a3474510;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_can_leak_oil as N_0x51bb2d88d31a914b;
pub use crate::natives::client::n_0x51db102f4a3ba5e0 as N_0x51db102f4a3ba5e0;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_delete_character_slot as N_0x51f1a8e48c3d2f6d;
pub use crate::natives::client::n_0x51f30db60626a20e as N_0x51f30db60626a20e;
#[doc(hidden)]
pub use crate::natives::client::network_apply_transition_parameter as N_0x521638ada1ba0d18;
#[doc(hidden)]
pub use crate::natives::client::open_reportugc_menu as N_0x523a590c1a3cc0d3;
#[doc(hidden)]
pub use crate::natives::client::clear_ped_damage_decal_by_zone as N_0x523c79aeefcc4a2a;
#[doc(hidden)]
pub use crate::natives::client::network_set_local_player_sync_look_at as N_0x524ff0aeff9c3973;
#[doc(hidden)]
pub use crate::natives::client::datafile_select_ugc_player_data as N_0x52818819057f2b40;
#[doc(hidden)]
pub use crate::natives::client::does_rayfire_map_object_exist as N_0x52af537a0c5b8aad;
#[doc(hidden)]
pub use crate::natives::client::set_ped_highly_perceptive as N_0x52d59ab61ddc05dd;
pub use crate::natives::client::n_0x5324a0e3e4ce3570 as N_0x5324a0e3e4ce3570;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_vehicle_autoshop as N_0x533073e8a596008c;
#[doc(hidden)]
pub use crate::natives::client::lower_retractable_wheels as N_0x5335be58c083e74e;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_model_estimated_agility as N_0x53409b5163d5b846;
#[doc(hidden)]
pub use crate::natives::client::does_vehicle_tyre_exist as N_0x534e36d4db9ecc5d;
#[doc(hidden)]
pub use crate::natives::client::race_gallery_fullscreen as N_0x5354c5ba2ea868a4;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_estimated_max_speed as N_0x53af99baa671ca47;
#[doc(hidden)]
pub use crate::natives::client::network_session_get_private_slots as N_0x53afd64c6758f2f9;
pub use crate::natives::client::n_0x53c10c8bd774f2c9 as N_0x53c10c8bd774f2c9;
pub use crate::natives::client::n_0x53c31853ec9531ff as N_0x53c31853ec9531ff;
pub use crate::natives::client::n_0x53cae13e9b426993 as N_0x53cae13e9b426993;
pub use crate::natives::client::n_0x53ddc75bc3ac0a90 as N_0x53ddc75bc3ac0a90;
#[doc(hidden)]
pub use crate::natives::client::cell_cam_set_distance as N_0x53f4892d18ec90a4;
pub use crate::natives::client::n_0x5407b7288d0478b7 as N_0x5407b7288d0478b7;
#[doc(hidden)]
pub use crate::natives::client::set_blip_hidden_on_legend as N_0x54318c915d27e4ce;
#[doc(hidden)]
pub use crate::natives::client::has_loaded_mp_data_set as N_0x544810ed9db6bbe6;
#[doc(hidden)]
pub use crate::natives::client::set_oppressor_transform_state as N_0x544996c0081abdeb;
pub use crate::natives::client::n_0x547237aa71ab44de as N_0x547237aa71ab44de;
#[doc(hidden)]
pub use crate::natives::client::add_vehicle_combat_angled_avoidance_area as N_0x54b0f614960f4a5f;
pub use crate::natives::client::n_0x54e22ea2c1956a8d as N_0x54e22ea2c1956a8d;
pub use crate::natives::client::n_0x54f157e0336a3822 as N_0x54f157e0336a3822;
pub use crate::natives::client::n_0x5501b7a5cdb79d37 as N_0x5501b7a5cdb79d37;
#[doc(hidden)]
pub use crate::natives::client::race_gallery_add_blip as N_0x551df99658db6ee8;
#[doc(hidden)]
pub use crate::natives::client::distant_cop_car_sirens as N_0x552369f549563ad5;
pub use crate::natives::client::n_0x55384438fc55ad8e as N_0x55384438fc55ad8e;
pub use crate::natives::client::n_0x5539c3ebf104a53a as N_0x5539c3ebf104a53a;
#[doc(hidden)]
pub use crate::natives::client::thefeed_set_scripted_menu_height as N_0x55598d21339cb998;
pub use crate::natives::client::n_0x5574637681911fda as N_0x5574637681911fda;
#[doc(hidden)]
pub use crate::natives::client::has_cheat_string_just_been_entered as N_0x557e43c447e700a8;
pub use crate::natives::client::n_0x559ebf901a8c68e0 as N_0x559ebf901a8c68e0;
pub use crate::natives::client::n_0x55a1e095db052fa5 as N_0x55a1e095db052fa5;
pub use crate::natives::client::n_0x55a8becaf28a4eb7 as N_0x55a8becaf28a4eb7;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_id as N_0x55aa95f481d694d2;
#[doc(hidden)]
pub use crate::natives::client::sc_email_message_clear_recip_list as N_0x55df6db45179236e;
#[doc(hidden)]
pub use crate::natives::client::activate_interior_entity_set as N_0x55e86af2712b36a1;
pub use crate::natives::client::n_0x55ecf4d13d9903b0 as N_0x55ecf4d13d9903b0;
pub use crate::natives::client::n_0x55f5a5f07134de60 as N_0x55f5a5f07134de60;
pub use crate::natives::client::n_0x55fcc0c390620314 as N_0x55fcc0c390620314;
pub use crate::natives::client::n_0x560b423d73015e77 as N_0x560b423d73015e77;
#[doc(hidden)]
pub use crate::natives::client::get_player_fake_wanted_level as N_0x56105e599cab0efa;
#[doc(hidden)]
pub use crate::natives::client::set_relationship_group_dont_affect_wanted_level as N_0x5615e0c5eb2bc6e2;
#[doc(hidden)]
pub use crate::natives::client::get_ai_blip as N_0x56176892826a4fe8;
#[doc(hidden)]
pub use crate::natives::client::add_ped_decoration_from_hashes_in_corona as N_0x5619bfa07cfd7833;
#[doc(hidden)]
pub use crate::natives::client::network_report_myself as N_0x5626d9d6810730d5;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_weapon_disabled as N_0x563b65a643ed072e;
#[doc(hidden)]
pub use crate::natives::client::network_player_index_is_cheater as N_0x565e430db3b05bec;
#[doc(hidden)]
pub use crate::natives::client::stat_get_cancel_save_migration_status as N_0x567384dfa67029e6;
#[doc(hidden)]
pub use crate::natives::client::set_facial_clipset_override as N_0x5687c7f05b39e401;
pub use crate::natives::client::n_0x5688585e6d563cd8 as N_0x5688585e6d563cd8;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_tank_turret_position as N_0x56b94c6d7127dfba;
#[doc(hidden)]
pub use crate::natives::client::thefeed_auto_post_gametips_on as N_0x56c8b608cfd49854;
#[doc(hidden)]
pub use crate::natives::client::network_session_get_matchmaking_group_free as N_0x56ce820830ef040b;
#[doc(hidden)]
pub use crate::natives::client::clear_ped_blood_damage_by_zone as N_0x56e3b78c5408d9f4;
pub use crate::natives::client::n_0x56eb5e94318d3fb6 as N_0x56eb5e94318d3fb6;
#[doc(hidden)]
pub use crate::natives::client::set_player_target_level as N_0x5702b917b99db1cd;
#[doc(hidden)]
pub use crate::natives::client::set_ped_increased_avoidance_radius as N_0x570389d1c3de3c6b;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_force_dont_detach_vehicle as N_0x571feb383f629926;
#[doc(hidden)]
pub use crate::natives::client::set_ped_blocks_pathing_when_dead as N_0x576594e8d64375e2;
#[doc(hidden)]
pub use crate::natives::client::set_allow_comma_on_text_input as N_0x577599cced639ca2;
#[doc(hidden)]
pub use crate::natives::client::texture_download_has_failed as N_0x5776ed562c134687;
#[doc(hidden)]
pub use crate::natives::client::network_override_send_restrictions_all as N_0x57b192b4d4ad23d5;
pub use crate::natives::client::n_0x57d760d55f54e071 as N_0x57d760d55f54e071;
#[doc(hidden)]
pub use crate::natives::client::thefeed_force_render_off as N_0x583049884a2eee3c;
#[doc(hidden)]
pub use crate::natives::client::network_clan_get_emblem_txd_name as N_0x5835d9cd92e83184;
pub use crate::natives::client::n_0x583df8e3d4afbd98 as N_0x583df8e3d4afbd98;
pub use crate::natives::client::n_0x5845066d8a1ea7f7 as N_0x5845066d8a1ea7f7;
pub use crate::natives::client::n_0x584770794d758c18 as N_0x584770794d758c18;
#[doc(hidden)]
pub use crate::natives::client::network_hash_from_gamer_handle as N_0x58575ac3cf2ca8ec;
#[doc(hidden)]
pub use crate::natives::client::get_max_ammo_by_type as N_0x585847c5e4e11709;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_model_value as N_0x5873c14a52d74236;
#[doc(hidden)]
pub use crate::natives::client::door_system_find_existing_door as N_0x589f80b325cc82c5;
#[doc(hidden)]
pub use crate::natives::client::cancel_onscreen_keyboard as N_0x58a39be597ce99cd;
#[doc(hidden)]
pub use crate::natives::client::leaderboards_get_cache_number_of_rows as N_0x58a651cd201d89ad;
pub use crate::natives::client::n_0x58bb377bec7cd5f4 as N_0x58bb377bec7cd5f4;
#[doc(hidden)]
pub use crate::natives::client::open_commerce_store as N_0x58c21165f6545892;
#[doc(hidden)]
pub use crate::natives::client::network_get_displaynames_from_handles as N_0x58cc181719256197;
pub use crate::natives::client::n_0x59328eb08c5ceb2b as N_0x59328eb08c5ceb2b;
#[doc(hidden)]
pub use crate::natives::client::network_get_ros_privilege_24 as N_0x593570c289a77688;
pub use crate::natives::client::n_0x593feae1f73392d4 as N_0x593feae1f73392d4;
pub use crate::natives::client::n_0x59424bd75174c9b1 as N_0x59424bd75174c9b1;
#[doc(hidden)]
pub use crate::natives::client::network_check_user_content_privileges as N_0x595f028698072dd9;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_creator_num as N_0x597f8dba9b206fc7;
#[doc(hidden)]
pub use crate::natives::client::are_plane_wings_intact as N_0x5991a01434ce9677;
#[doc(hidden)]
pub use crate::natives::client::network_get_random_int as N_0x599e4fa1f87eb5ff;
#[doc(hidden)]
pub use crate::natives::client::get_local_player_gamepad_aim_state as N_0x59b9a7af4c95133c;
pub use crate::natives::client::n_0x59c3757b3b7408e8 as N_0x59c3757b3b7408e8;
pub use crate::natives::client::n_0x59d421683d31835a as N_0x59d421683d31835a;
#[doc(hidden)]
pub use crate::natives::client::network_join_previously_failed_session as N_0x59df79317f85a7e0;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_audio_engine_damage_factor as N_0x59e7b488451f4d3a;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_modify_result as N_0x5a0a3d1a186a5508;
pub use crate::natives::client::n_0x5a34cd9c3c5bec44 as N_0x5a34cd9c3c5bec44;
pub use crate::natives::client::n_0x5a43c76f7fc7ba5f as N_0x5a43c76f7fc7ba5f;
pub use crate::natives::client::n_0x5a556b229a169402 as N_0x5a556b229a169402;
#[doc(hidden)]
pub use crate::natives::client::network_is_transition_private as N_0x5a6aa44ff8e931e6;
#[doc(hidden)]
pub use crate::natives::client::network_start_respawn_search_for_player as N_0x5a6ffa2433e2f14c;
pub use crate::natives::client::n_0x5a7f62fda59759bd as N_0x5a7f62fda59759bd;
#[doc(hidden)]
pub use crate::natives::client::are_profile_settings_valid as N_0x5aa3befa29f03ad4;
#[doc(hidden)]
pub use crate::natives::client::get_boat_vehicle_model_agility as N_0x5aa3f878a178c4fc;
#[doc(hidden)]
pub use crate::natives::client::release_ped_preload_variation_data as N_0x5aab586ffec0fd96;
pub use crate::natives::client::n_0x5ad3932daeb1e5d3 as N_0x5ad3932daeb1e5d3;
#[doc(hidden)]
pub use crate::natives::client::network_did_get_gamer_status_succeed as N_0x5ae17c6b0134b7f1;
pub use crate::natives::client::n_0x5b0316762afd4a64 as N_0x5b0316762afd4a64;
pub use crate::natives::client::n_0x5b1f2e327b6b6fe1 as N_0x5b1f2e327b6b6fe1;
#[doc(hidden)]
pub use crate::natives::client::get_player_switch_interp_out_current_time as N_0x5b48a06dd0e792a5;
#[doc(hidden)]
pub use crate::natives::client::network_get_primary_clan_data_success as N_0x5b4f04f19376a0ba;
#[doc(hidden)]
pub use crate::natives::client::has_loaded_sp_data_set as N_0x5b50abb1fe3746f4;
pub use crate::natives::client::n_0x5b6010b3cbc29095 as N_0x5b6010b3cbc29095;
pub use crate::natives::client::n_0x5b73c77d9eb66e24 as N_0x5b73c77d9eb66e24;
#[doc(hidden)]
pub use crate::natives::client::get_control_unbound_normal as N_0x5b84d09cec5209c5;
#[doc(hidden)]
pub use crate::natives::client::network_session_voice_set_timeout as N_0x5b8ed3db018927b1;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_controls_inverted as N_0x5b91b229243351a8;
pub use crate::natives::client::n_0x5b9853296731e88d as N_0x5b9853296731e88d;
pub use crate::natives::client::n_0x5ba68a0840d546ac as N_0x5ba68a0840d546ac;
pub use crate::natives::client::n_0x5bbcf35bf6e456f7 as N_0x5bbcf35bf6e456f7;
#[doc(hidden)]
pub use crate::natives::client::network_spent_jukebox as N_0x5bcde0f640c773d2;
pub use crate::natives::client::n_0x5bd5f255321c4aaf as N_0x5bd5f255321c4aaf;
pub use crate::natives::client::n_0x5bf29846c6527c54 as N_0x5bf29846c6527c54;
#[doc(hidden)]
pub use crate::natives::client::get_pause_menu_position as N_0x5bff36d6ed83e0ae;
#[doc(hidden)]
pub use crate::natives::client::set_state_of_rayfire_map_object as N_0x5c29f698d404c5e1;
pub use crate::natives::client::n_0x5c3b791d580e0bc2 as N_0x5c3b791d580e0bc2;
pub use crate::natives::client::n_0x5c41e6babc9e2112 as N_0x5c41e6babc9e2112;
pub use crate::natives::client::n_0x5c48a1d6e3b33179 as N_0x5c48a1d6e3b33179;
#[doc(hidden)]
pub use crate::natives::client::attach_entity_bone_to_entity_bone as N_0x5c48b75732c8456c;
pub use crate::natives::client::n_0x5c497525f803486b as N_0x5c497525f803486b;
#[doc(hidden)]
pub use crate::natives::client::sc_licenseplate_get_isvalid_status as N_0x5c4ebffa98bdb41c;
#[doc(hidden)]
pub use crate::natives::client::network_set_choice_migrate_options as N_0x5c707a667df8b9fa;
#[doc(hidden)]
pub use crate::natives::client::get_new_selected_mission_creator_blip as N_0x5c90988e7c8e1af4;
#[doc(hidden)]
pub use crate::natives::client::set_follow_turret_seat_cam as N_0x5c90cab09951a12f;
#[doc(hidden)]
pub use crate::natives::client::ugc_policies_make_private as N_0x5cae833b0ee0c500;
#[doc(hidden)]
pub use crate::natives::client::network_get_vc_balance as N_0x5cbad97e059e1b94;
pub use crate::natives::client::n_0x5cdaed54b34b0ed0 as N_0x5cdaed54b34b0ed0;
#[doc(hidden)]
pub use crate::natives::client::terraingrid_set_colours as N_0x5ce62918f8d703c7;
#[doc(hidden)]
pub use crate::natives::client::network_has_received_host_broadcast_data as N_0x5d10b3795f3fc886;
#[doc(hidden)]
pub use crate::natives::client::refresh_closest_ocean_shoreline as N_0x5d2bfaab8d956e0e;
#[doc(hidden)]
pub use crate::natives::client::release_pedheadshot_img_upload as N_0x5d517b27cf6ecd04;
#[doc(hidden)]
pub use crate::natives::client::get_shop_ped_prop as N_0x5d5caff661ddf6fc;
#[doc(hidden)]
pub use crate::natives::client::set_gameplay_hint_anim_offsetx as N_0x5d7b620dae436138;
pub use crate::natives::client::n_0x5d96cfb59da076a0 as N_0x5d96cfb59da076a0;
#[doc(hidden)]
pub use crate::natives::client::network_spent_ballistic_equipment as N_0x5d97630a8a0ef123;
#[doc(hidden)]
pub use crate::natives::client::playstats_idle_kick as N_0x5da3a8de8cb6226f;
#[doc(hidden)]
pub use crate::natives::client::set_weapon_object_livery_color as N_0x5da825a85d0ea6e6;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_audibly_damaged as N_0x5db8010ee71fdef2;
pub use crate::natives::client::n_0x5dbf05db5926d089 as N_0x5dbf05db5926d089;
#[doc(hidden)]
pub use crate::natives::client::set_player_bluetooth_state as N_0x5dc40a8869c22141;
#[doc(hidden)]
pub use crate::natives::client::network_is_transition_solo as N_0x5dc577201723960a;
pub use crate::natives::client::n_0x5debd9c4dc995692 as N_0x5debd9c4dc995692;
#[doc(hidden)]
pub use crate::natives::client::ugc_request_cached_description as N_0x5e0165278f6339ee;
#[doc(hidden)]
pub use crate::natives::client::get_ambient_voice_name_hash as N_0x5e203da2ba15d436;
#[doc(hidden)]
pub use crate::natives::client::ugc_has_create_finished as N_0x5e24341a7f92a74b;
pub use crate::natives::client::n_0x5e3aa4ca2b6fb0ee as N_0x5e3aa4ca2b6fb0ee;
pub use crate::natives::client::n_0x5e569ec46ec21cae as N_0x5e569ec46ec21cae;
#[doc(hidden)]
pub use crate::natives::client::reset_deep_ocean_scaler as N_0x5e5e99285ae812db;
#[doc(hidden)]
pub use crate::natives::client::does_latest_brief_string_exist as N_0x5e657ef1099edd65;
#[doc(hidden)]
pub use crate::natives::client::cascade_shadows_set_entity_tracker_scale as N_0x5e9daf5a20f15908;
#[doc(hidden)]
pub use crate::natives::client::network_have_online_privilege_2 as N_0x5ea784d197556507;
#[doc(hidden)]
pub use crate::natives::client::get_pickup_hash as N_0x5eaad83f8cfb4575;
pub use crate::natives::client::n_0x5ead2bf6484852e4 as N_0x5ead2bf6484852e4;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_roof_livery_count as N_0x5ecb40269053c0d4;
pub use crate::natives::client::n_0x5ecd378ee64450ab as N_0x5ecd378ee64450ab;
#[doc(hidden)]
pub use crate::natives::client::network_get_timeout_time as N_0x5ed0356a0ce3a34f;
pub use crate::natives::client::n_0x5edef0cf8c1dab3c as N_0x5edef0cf8c1dab3c;
pub use crate::natives::client::n_0x5ee5632f47ae9695 as N_0x5ee5632f47ae9695;
#[doc(hidden)]
pub use crate::natives::client::cascade_shadows_set_cascade_bounds_scale as N_0x5f0f3f56635809ef;
#[doc(hidden)]
pub use crate::natives::client::set_player_short_switch_style as N_0x5f2013f8bc24ee69;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_in_when_friendly_fov as N_0x5f35f6732c3fbba0;
#[doc(hidden)]
pub use crate::natives::client::is_player_veh_radio_enable as N_0x5f43d83fd6738741;
pub use crate::natives::client::n_0x5f456788b05faeac as N_0x5f456788b05faeac;
pub use crate::natives::client::n_0x5f6df3d92271e8a1 as N_0x5f6df3d92271e8a1;
#[doc(hidden)]
pub use crate::natives::client::show_heading_indicator_on_blip as N_0x5fbca48327b914df;
#[doc(hidden)]
pub use crate::natives::client::get_menu_ped_float_stat as N_0x5fbd7095fe7ae57f;
#[doc(hidden)]
pub use crate::natives::client::get_is_player_driving_on_highway as N_0x5fc472c501ccadb3;
#[doc(hidden)]
pub use crate::natives::client::network_pay_employee_wage as N_0x5fd5ed82cbbe9989;
pub use crate::natives::client::n_0x5ff2c33b13a02a11 as N_0x5ff2c33b13a02a11;
#[doc(hidden)]
pub use crate::natives::client::disable_ped_heatscale_override as N_0x600048c60d5c2c51;
pub use crate::natives::client::n_0x600f8cb31c7aab6e as N_0x600f8cb31c7aab6e;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_roof_livery as N_0x60190048c0764a26;
#[doc(hidden)]
pub use crate::natives::client::is_ped_blush_color_valid as N_0x604e810189ee3a59;
#[doc(hidden)]
pub use crate::natives::client::network_have_ros_social_club_priv as N_0x606e4d3e3cccf3eb;
#[doc(hidden)]
pub use crate::natives::client::is_explosion_active_in_area as N_0x6070104b699b2ef4;
#[doc(hidden)]
pub use crate::natives::client::allow_sonar_blips as N_0x60734cc207c9833c;
#[doc(hidden)]
pub use crate::natives::client::add_cam_spline_node_using_gameplay_frame as N_0x609278246a29ca34;
#[doc(hidden)]
pub use crate::natives::client::show_signin_ui as N_0x60e892ba4f5bdca4;
pub use crate::natives::client::n_0x60edd13eb3ac1ff3 as N_0x60edd13eb3ac1ff3;
pub use crate::natives::client::n_0x60eedc12af66e846 as N_0x60eedc12af66e846;
pub use crate::natives::client::n_0x6100b3cefd43452e as N_0x6100b3cefd43452e;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_bend_job as N_0x61326ee6df15b0ca;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_colour as N_0x613ed644950626ae;
pub use crate::natives::client::n_0x613f125ba3bd2eb9 as N_0x613f125ba3bd2eb9;
pub use crate::natives::client::n_0x615d3925e87a3b26 as N_0x615d3925e87a3b26;
#[doc(hidden)]
pub use crate::natives::client::toggle_use_pickups_for_player as N_0x616093ec6b139dd9;
#[doc(hidden)]
pub use crate::natives::client::set_conversation_audio_placeholder as N_0x61631f5df50d1c34;
#[doc(hidden)]
pub use crate::natives::client::was_ped_knocked_out as N_0x61767f73eaceed21;
pub use crate::natives::client::n_0x617f49c2668e6155 as N_0x617f49c2668e6155;
#[doc(hidden)]
pub use crate::natives::client::ugc_clear_offline_query as N_0x61a885d3f7cfee9a;
#[doc(hidden)]
pub use crate::natives::client::set_script_gfx_draw_order as N_0x61bb1d9b3a95d802;
#[doc(hidden)]
pub use crate::natives::client::get_packed_int_stat_key as N_0x61e111e323419e07;
pub use crate::natives::client::n_0x61f95e5bb3e0a8c6 as N_0x61f95e5bb3e0a8c6;
#[doc(hidden)]
pub use crate::natives::client::water_override_set_rippleminbumpiness as N_0x6216b116083a7cb4;
#[doc(hidden)]
pub use crate::natives::client::is_ped_playing_base_clip_in_scenario as N_0x621c6e4729388e41;
pub use crate::natives::client::n_0x62374889a4d59f72 as N_0x62374889a4d59f72;
pub use crate::natives::client::n_0x62454a641b41f3c5 as N_0x62454a641b41f3c5;
#[doc(hidden)]
pub use crate::natives::client::set_network_vehicle_as_ghost as N_0x6274c4712850841e;
pub use crate::natives::client::n_0x629526aba383bcaa as N_0x629526aba383bcaa;
#[doc(hidden)]
pub use crate::natives::client::network_accept_invite as N_0x62a0296c1bb1ceb3;
#[doc(hidden)]
pub use crate::natives::client::hide_ped_blood_damage_by_zone as N_0x62ab793144de75dc;
#[doc(hidden)]
pub use crate::natives::client::facebook_is_sending_data as N_0x62b9fec9a11f10ef;
#[doc(hidden)]
pub use crate::natives::client::is_any_entity_attached_to_handler_frame as N_0x62ca17b74c435651;
pub use crate::natives::client::n_0x62e849b7eb28e770 as N_0x62e849b7eb28e770;
#[doc(hidden)]
pub use crate::natives::client::create_synchronized_scene_2 as N_0x62ec273d00187dca;
pub use crate::natives::client::n_0x62ecfcfdee7885d6 as N_0x62ecfcfdee7885d6;
#[doc(hidden)]
pub use crate::natives::client::network_is_player_fading as N_0x631dc5dff4b110e3;
#[doc(hidden)]
pub use crate::natives::client::get_mouse_event as N_0x632b2940c67f4ea9;
#[doc(hidden)]
pub use crate::natives::client::is_heli_landing_area_blocked as N_0x634148744f385576;
#[doc(hidden)]
pub use crate::natives::client::clear_facial_clipset_override as N_0x637822dc2afeebf8;
#[doc(hidden)]
pub use crate::natives::client::network_get_instance_id_of_this_script as N_0x638a3a81733086db;
#[doc(hidden)]
pub use crate::natives::client::is_entry_point_for_seat_clear as N_0x639431e895b9aa57;
pub use crate::natives::client::n_0x63b406d7884bfa95 as N_0x63b406d7884bfa95;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_visibility as N_0x63bb75abedc1f6a0;
pub use crate::natives::client::n_0x63eb2b972a218cac as N_0x63eb2b972a218cac;
pub use crate::natives::client::n_0x63ecf581bc70e363 as N_0x63ecf581bc70e363;
pub use crate::natives::client::n_0x641f272b52e2f0f8 as N_0x641f272b52e2f0f8;
#[doc(hidden)]
pub use crate::natives::client::reset_input_mapping_scheme as N_0x643ed62d5ea3bebd;
#[doc(hidden)]
pub use crate::natives::client::save_recording_clip as N_0x644546ec5287471b;
pub use crate::natives::client::n_0x6483c25849031c4f as N_0x6483c25849031c4f;
#[doc(hidden)]
pub use crate::natives::client::ugc_update_content as N_0x648e7a5434af7969;
#[doc(hidden)]
pub use crate::natives::client::use_vehicle_cam_stunt_settings_this_update as N_0x6493cf69859b116a;
pub use crate::natives::client::n_0x649c97d52332341a as N_0x649c97d52332341a;
pub use crate::natives::client::n_0x64d779659bc37b19 as N_0x64d779659bc37b19;
pub use crate::natives::client::n_0x64e5c4cc82847b73 as N_0x64e5c4cc82847b73;
#[doc(hidden)]
pub use crate::natives::client::network_finish_broadcasting_data as N_0x64f62afb081e260d;
pub use crate::natives::client::n_0x6501129c9e0ffa05 as N_0x6501129c9e0ffa05;
#[doc(hidden)]
pub use crate::natives::client::network_is_transition_closed_friends as N_0x6512765e3be78c50;
#[doc(hidden)]
pub use crate::natives::client::link_static_emitter_to_entity as N_0x651d3228960d08af;
#[doc(hidden)]
pub use crate::natives::client::get_shape_test_result_including_material as N_0x65287525d951f6be;
pub use crate::natives::client::n_0x65482bfd0923c8a1 as N_0x65482bfd0923c8a1;
#[doc(hidden)]
pub use crate::natives::client::door_system_get_open_ratio as N_0x65499865fca6e5ec;
pub use crate::natives::client::n_0x6551b1f7f6cd46ea as N_0x6551b1f7f6cd46ea;
#[doc(hidden)]
pub use crate::natives::client::get_weapon_component_variant_extra_component_count as N_0x6558ac7c17bfef58;
#[doc(hidden)]
pub use crate::natives::client::set_ghosted_entity_alpha as N_0x658500ae6d723a7e;
#[doc(hidden)]
pub use crate::natives::client::clear_ped_env_dirt as N_0x6585d955a68452a5;
#[doc(hidden)]
pub use crate::natives::client::network_has_game_been_altered as N_0x659cf2ef7f550c4f;
pub use crate::natives::client::n_0x659f9d71f52843f8 as N_0x659f9d71f52843f8;
pub use crate::natives::client::n_0x65b080555ea48149 as N_0x65b080555ea48149;
pub use crate::natives::client::n_0x65d2ebb47e1cec21 as N_0x65d2ebb47e1cec21;
#[doc(hidden)]
pub use crate::natives::client::request_scaleform_movie_with_ignore_super_widescreen as N_0x65e7e78842e74cdb;
#[doc(hidden)]
pub use crate::natives::client::is_player_bluetooth_enable as N_0x65faee425de637b0;
#[doc(hidden)]
pub use crate::natives::client::set_cam_controls_mini_map_heading as N_0x661b5c8654add825;
#[doc(hidden)]
pub use crate::natives::client::get_commerce_item_id as N_0x662635855957c411;
#[doc(hidden)]
pub use crate::natives::client::get_boat_boom_position_ratio as N_0x6636c535f6cc2725;
#[doc(hidden)]
pub use crate::natives::client::set_ped_can_torso_vehicle_ik as N_0x6647c5f6f5792496;
#[doc(hidden)]
pub use crate::natives::client::has_ped_preload_variation_data_finished as N_0x66680a92700f43df;
#[doc(hidden)]
pub use crate::natives::client::clone_ped_ex as N_0x668fd40bcba5de48;
pub use crate::natives::client::n_0x66972397e0757e7a as N_0x66972397e0757e7a;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_pickup_magnet_reduced_falloff as N_0x66979acf5102fd2f;
pub use crate::natives::client::n_0x66a49d021870fe88 as N_0x66a49d021870fe88;
#[doc(hidden)]
pub use crate::natives::client::network_get_ros_privilege_9 as N_0x66b59cffd78467af;
#[doc(hidden)]
pub use crate::natives::client::trigger_siren as N_0x66c3fb05206041ba;
pub use crate::natives::client::n_0x66e3aaface2d1eb8 as N_0x66e3aaface2d1eb8;
pub use crate::natives::client::n_0x66e7cb63c97b7d20 as N_0x66e7cb63c97b7d20;
#[doc(hidden)]
pub use crate::natives::client::network_set_invite_on_call_for_invite_menu as N_0x66f010a4b031a331;
#[doc(hidden)]
pub use crate::natives::client::is_any_entity_entirely_inside_garage as N_0x673ed815d6e323b7;
pub use crate::natives::client::n_0x675721c9f644d161 as N_0x675721c9f644d161;
pub use crate::natives::client::n_0x675d19c6067cae08 as N_0x675d19c6067cae08;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_get_by_category as N_0x678bb03c1a3bd51e;
pub use crate::natives::client::n_0x678f86d8fc040bdb as N_0x678f86d8fc040bdb;
#[doc(hidden)]
pub use crate::natives::client::network_has_social_club_account as N_0x67a5589628e0cff6;
#[doc(hidden)]
pub use crate::natives::client::clear_gps_multi_route as N_0x67eedea1b9bafd94;
#[doc(hidden)]
pub use crate::natives::client::add_pop_multiplier_area as N_0x67f6413d3220e18d;
pub use crate::natives::client::n_0x67fc09bc554a75e5 as N_0x67fc09bc554a75e5;
#[doc(hidden)]
pub use crate::natives::client::set_bink_should_skip as N_0x6805d58caa427b72;
pub use crate::natives::client::n_0x68103e2247887242 as N_0x68103e2247887242;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_job_bonus as N_0x6816fb4416760775;
#[doc(hidden)]
pub use crate::natives::client::is_in_power_saving_mode as N_0x684a41975f077262;
#[doc(hidden)]
pub use crate::natives::client::get_total_successful_stunt_jumps as N_0x6856ec3d35c81ea4;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_pickup_magnet_falloff as N_0x685d5561680d088b;
#[doc(hidden)]
pub use crate::natives::client::is_any_hostile_ped_near_point as N_0x68772db2b2526f9f;
#[doc(hidden)]
pub use crate::natives::client::clear_ped_stored_hat_prop as N_0x687c0b594907d2e8;
pub use crate::natives::client::n_0x68b562e124cc0aef as N_0x68b562e124cc0aef;
#[doc(hidden)]
pub use crate::natives::client::stat_set_profile_setting_value as N_0x68f01422be1d838f;
#[doc(hidden)]
pub use crate::natives::client::give_loadout_to_ped as N_0x68f8be6af5cdf8a6;
pub use crate::natives::client::n_0x690a61a6d13583f6 as N_0x690a61a6d13583f6;
pub use crate::natives::client::n_0x690b76bd2763e068 as N_0x690b76bd2763e068;
pub use crate::natives::client::n_0x692d58df40657e8c as N_0x692d58df40657e8c;
#[doc(hidden)]
pub use crate::natives::client::ugc_set_player_data as N_0x692d808c34a82143;
pub use crate::natives::client::n_0x693478acbd7f18e7 as N_0x693478acbd7f18e7;
#[doc(hidden)]
pub use crate::natives::client::set_entity_requires_more_expensive_river_check as N_0x694e00132f2823ed;
#[doc(hidden)]
pub use crate::natives::client::network_register_tunable_bool_hash as N_0x697f508861875b42;
pub use crate::natives::client::n_0x699e4a5c8c893a18 as N_0x699e4a5c8c893a18;
#[doc(hidden)]
pub use crate::natives::client::playstats_carclub_prize as N_0x69c922b677621428;
pub use crate::natives::client::n_0x69ef772b192614c1 as N_0x69ef772b192614c1;
#[doc(hidden)]
pub use crate::natives::client::add_replay_stat_value as N_0x69fe6dc87bd2a5e9;
#[doc(hidden)]
pub use crate::natives::client::is_ped_in_high_cover as N_0x6a03bf943d767c93;
#[doc(hidden)]
pub use crate::natives::client::free_memory_for_low_quality_photo as N_0x6a12d88881435dca;
#[doc(hidden)]
pub use crate::natives::client::override_multiplayer_chat_prefix as N_0x6a1738b4323fe2d9;
#[doc(hidden)]
pub use crate::natives::client::network_spent_from_rockstar as N_0x6a445b64ed7abeb5;
pub use crate::natives::client::n_0x6a51f78772175a51 as N_0x6a51f78772175a51;
pub use crate::natives::client::n_0x6a5d89d7769a40d8 as N_0x6a5d89d7769a40d8;
pub use crate::natives::client::n_0x6a60e43998228229 as N_0x6a60e43998228229;
pub use crate::natives::client::n_0x6a7f19756f1a9016 as N_0x6a7f19756f1a9016;
pub use crate::natives::client::n_0x6a973569ba094650 as N_0x6a973569ba094650;
pub use crate::natives::client::n_0x6ad0bd5e087866cb as N_0x6ad0bd5e087866cb;
#[doc(hidden)]
pub use crate::natives::client::has_vehicle_phone_explosive_device as N_0x6adaabd3068c5235;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_message_send_bounty_presence_event as N_0x6afd2cd753feef83;
#[doc(hidden)]
pub use crate::natives::client::network_block_kicked_players as N_0x6b07b9ce4d390375;
#[doc(hidden)]
pub use crate::natives::client::set_ambient_peds_drop_money as N_0x6b0e6172c9a4d902;
#[doc(hidden)]
pub use crate::natives::client::flash_minimap_display_with_color as N_0x6b1de27ee78e6a19;
pub use crate::natives::client::n_0x6b7e4fb50d5f3d65 as N_0x6b7e4fb50d5f3d65;
#[doc(hidden)]
pub use crate::natives::client::door_system_set_door_state as N_0x6bab9442830c7f53;
pub use crate::natives::client::n_0x6bc0acd0673acebe as N_0x6bc0acd0673acebe;
#[doc(hidden)]
pub use crate::natives::client::set_player_invincible_keep_ragdoll_enabled as N_0x6bc97f4f4bb3c04b;
pub use crate::natives::client::n_0x6bccf9948492fd85 as N_0x6bccf9948492fd85;
pub use crate::natives::client::n_0x6bfb12ce158e3dd4 as N_0x6bfb12ce158e3dd4;
pub use crate::natives::client::n_0x6bff5f84102df80a as N_0x6bff5f84102df80a;
#[doc(hidden)]
pub use crate::natives::client::network_get_player_index_from_ped as N_0x6c0e2e0125610278;
#[doc(hidden)]
pub use crate::natives::client::network_get_respawn_result_flags as N_0x6c34f1208b8923fd;
#[doc(hidden)]
pub use crate::natives::client::datafile_clear_watch_list as N_0x6cc86e78358d5119;
#[doc(hidden)]
pub use crate::natives::client::can_ped_see_hated_ped as N_0x6cd5a433374d4cfb;
pub use crate::natives::client::n_0x6cd79468a1e595c6 as N_0x6cd79468a1e595c6;
#[doc(hidden)]
pub use crate::natives::client::set_use_waypoint_as_destination as N_0x6cdd58146a436083;
#[doc(hidden)]
pub use crate::natives::client::enable_entity_unk as N_0x6ce177d014502e8a;
pub use crate::natives::client::n_0x6ce50e47f5543d0c as N_0x6ce50e47f5543d0c;
pub use crate::natives::client::n_0x6cebe002e58dee97 as N_0x6cebe002e58dee97;
#[doc(hidden)]
pub use crate::natives::client::network_get_global_multiplayer_clock as N_0x6d03bfbd643b2a02;
#[doc(hidden)]
pub use crate::natives::client::ugc_query_recently_created_content as N_0x6d4cb481fac835e8;
pub use crate::natives::client::n_0x6d6840cee8845831 as N_0x6d6840cee8845831;
#[doc(hidden)]
pub use crate::natives::client::clear_vehicle_route_history as N_0x6d6af961b72728ae;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_pickup_magnet_pull_rope_length as N_0x6d8eac07506291fb;
#[doc(hidden)]
pub use crate::natives::client::grass_lod_shrink_script_areas as N_0x6d955f6a9e0295b1;
#[doc(hidden)]
pub use crate::natives::client::create_mp_gamer_tag_with_crew_color as N_0x6dd05e9d83efa4c9;
#[doc(hidden)]
pub use crate::natives::client::get_script_gfx_position as N_0x6dd8f5aa635eb4b2;
#[doc(hidden)]
pub use crate::natives::client::cascade_shadows_set_aircraft_mode as N_0x6ddbf9dffc4ac080;
pub use crate::natives::client::n_0x6dee77aff8c21bd1 as N_0x6dee77aff8c21bd1;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_reduce_traction as N_0x6dee944e1ee90cfb;
#[doc(hidden)]
pub use crate::natives::client::get_is_auto_save_off as N_0x6e04f06094c87047;
pub use crate::natives::client::n_0x6e0a5253375c4584 as N_0x6e0a5253375c4584;
#[doc(hidden)]
pub use crate::natives::client::is_mp_gamer_tag_movie_active as N_0x6e0eb3eb47c8d7aa;
#[doc(hidden)]
pub use crate::natives::client::get_minimap_fow_coordinate_is_revealed as N_0x6e31b91145873922;
pub use crate::natives::client::n_0x6e4361ff3e8cd7ca as N_0x6e4361ff3e8cd7ca;
pub use crate::natives::client::n_0x6e91b04e08773030 as N_0x6e91b04e08773030;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_daily_objectives as N_0x6ea318c91c1a8786;
pub use crate::natives::client::n_0x6eaaefc76acc311f as N_0x6eaaefc76acc311f;
pub use crate::natives::client::n_0x6ebfb22d646ffc18 as N_0x6ebfb22d646ffc18;
#[doc(hidden)]
pub use crate::natives::client::remove_warning_message_list_items as N_0x6ef54ab721dc6242;
#[doc(hidden)]
pub use crate::natives::client::thefeed_only_show_tooltips as N_0x6f1554b0cc2089fa;
pub use crate::natives::client::n_0x6f2135b6129620c1 as N_0x6f2135b6129620c1;
#[doc(hidden)]
pub use crate::natives::client::is_mission_complete_ready_for_ui as N_0x6f259f82d873b8b8;
pub use crate::natives::client::n_0x6f361b8889a792a3 as N_0x6f361b8889a792a3;
#[doc(hidden)]
pub use crate::natives::client::get_commerce_item_cat as N_0x6f44cbf56d79fac0;
#[doc(hidden)]
pub use crate::natives::client::start_networked_particle_fx_looped_on_entity as N_0x6f60e89a7b64ee1d;
#[doc(hidden)]
pub use crate::natives::client::network_override_team_restrictions as N_0x6f697a66ce78674e;
#[doc(hidden)]
pub use crate::natives::client::is_online_policies_menu_active as N_0x6f72cd94f7b5b68c;
#[doc(hidden)]
pub use crate::natives::client::register_text_label_to_save_2 as N_0x6f7794f28c6b2535;
pub use crate::natives::client::n_0x6fb7bb3607d27fa2 as N_0x6fb7bb3607d27fa2;
pub use crate::natives::client::n_0x6fcf8ddea146c45b as N_0x6fcf8ddea146c45b;
pub use crate::natives::client::n_0x6fd97159fe3c971a as N_0x6fd97159fe3c971a;
pub use crate::natives::client::n_0x6fd992c4a1c1b986 as N_0x6fd992c4a1c1b986;
#[doc(hidden)]
pub use crate::natives::client::set_player_vehicle_alarm_audio_active as N_0x6fddad856e36988a;
pub use crate::natives::client::n_0x6fddf453c0c756ec as N_0x6fddf453c0c756ec;
#[doc(hidden)]
pub use crate::natives::client::sc_licenseplate_get_count as N_0x700569dba175a77c;
pub use crate::natives::client::n_0x701fda1e82076ba4 as N_0x701fda1e82076ba4;
pub use crate::natives::client::n_0x702bc4d605522539 as N_0x702bc4d605522539;
pub use crate::natives::client::n_0x7033eefd9b28088e as N_0x7033eefd9b28088e;
pub use crate::natives::client::n_0x703cc7f60cbb2b57 as N_0x703cc7f60cbb2b57;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_user_name as N_0x703f12425eca8bf5;
pub use crate::natives::client::n_0x705a276ebff3133d as N_0x705a276ebff3133d;
#[doc(hidden)]
pub use crate::natives::client::is_navmesh_required_region_owned_by_any_thread as N_0x705a844002b39dc0;
#[doc(hidden)]
pub use crate::natives::client::set_restart_custom_position as N_0x706b5edcaa7fa663;
#[doc(hidden)]
pub use crate::natives::client::set_first_person_aim_cam_zoom_factor as N_0x70894bd0915c5bca;
#[doc(hidden)]
pub use crate::natives::client::has_cutscene_cut_this_frame as N_0x708bdd8cd795b043;
pub use crate::natives::client::n_0x70a382adec069dd3 as N_0x70a382adec069dd3;
#[doc(hidden)]
pub use crate::natives::client::script_overrides_wind_elevation as N_0x70b8ec8fc108a634;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_has_player_record as N_0x70ea8da57840f9be;
pub use crate::natives::client::n_0x710bcda8071eded1 as N_0x710bcda8071eded1;
pub use crate::natives::client::n_0x711794453cfd692b as N_0x711794453cfd692b;
pub use crate::natives::client::n_0x7148e0f43d11f0d9 as N_0x7148e0f43d11f0d9;
#[doc(hidden)]
pub use crate::natives::client::remove_all_sticky_bombs_from_entity as N_0x715135f4b82ac90d;
#[doc(hidden)]
pub use crate::natives::client::get_task_move_network_state as N_0x717e4d1f2048376d;
#[doc(hidden)]
pub use crate::natives::client::playstats_random_mission_done as N_0x71862b1d855f32e1;
pub use crate::natives::client::n_0x71b008056e5692d6 as N_0x71b008056e5692d6;
#[doc(hidden)]
pub use crate::natives::client::is_cutscene_playback_flag_set as N_0x71b74d2ae19338d0;
#[doc(hidden)]
pub use crate::natives::client::set_minimap_golf_course as N_0x71bdb63dbaf8da59;
#[doc(hidden)]
pub use crate::natives::client::network_has_invite_been_acked as N_0x71dc455f5cd1c2b1;
pub use crate::natives::client::n_0x71e7b2e657449aad as N_0x71e7b2e657449aad;
#[doc(hidden)]
pub use crate::natives::client::get_ped_decorations_state as N_0x71eab450d86954a1;
#[doc(hidden)]
pub use crate::natives::client::network_do_transition_quickmatch as N_0x71fb0ebcd4915d56;
#[doc(hidden)]
pub use crate::natives::client::get_commerce_item_texturename as N_0x722f5d28b61c5ea8;
pub use crate::natives::client::n_0x723c1ce13fbfdb67 as N_0x723c1ce13fbfdb67;
pub use crate::natives::client::n_0x7241ccb7d020db69 as N_0x7241ccb7d020db69;
#[doc(hidden)]
pub use crate::natives::client::network_is_network_id_a_clone as N_0x7242f8b741ce1086;
pub use crate::natives::client::n_0x725012a415dba050 as N_0x725012a415dba050;
#[doc(hidden)]
pub use crate::natives::client::network_remove_all_transition_invite as N_0x726e0375c7a26368;
#[doc(hidden)]
pub use crate::natives::client::network_get_presence_invite_playlist_current as N_0x728c4cc7920cd102;
pub use crate::natives::client::n_0x7295c203dd659dfe as N_0x7295c203dd659dfe;
#[doc(hidden)]
pub use crate::natives::client::network_clan_animation as N_0x729e3401f0430686;
pub use crate::natives::client::n_0x72beccf4b829522e as N_0x72beccf4b829522e;
#[doc(hidden)]
pub use crate::natives::client::hud_set_weapon_wheel_top_slot as N_0x72c1056d678bb7d8;
#[doc(hidden)]
pub use crate::natives::client::release_all_commerce_item_images as N_0x72d0706cd6ccdb58;
#[doc(hidden)]
pub use crate::natives::client::network_have_user_content_privileges as N_0x72d918c99bcacc54;
#[doc(hidden)]
pub use crate::natives::client::trigger_sonar_blip as N_0x72dd432f3cdfc0ee;
#[doc(hidden)]
pub use crate::natives::client::queue_mission_repeat_load as N_0x72de52178c291cb5;
pub use crate::natives::client::n_0x72eb7ba9b69bf6ab as N_0x72eb7ba9b69bf6ab;
pub use crate::natives::client::n_0x73001e34f85137f8 as N_0x73001e34f85137f8;
#[doc(hidden)]
pub use crate::natives::client::network_can_spend_money_2 as N_0x7303e27cc6532080;
#[doc(hidden)]
pub use crate::natives::client::set_variable_on_under_water_stream as N_0x733adf241531e5c2;
pub use crate::natives::client::n_0x733c87d4ce22bea2 as N_0x733c87d4ce22bea2;
pub use crate::natives::client::n_0x734e1714d077da9a as N_0x734e1714d077da9a;
#[doc(hidden)]
pub use crate::natives::client::have_all_streaming_requests_completed as N_0x7350823473013c02;
pub use crate::natives::client::n_0x73561d4425a021a2 as N_0x73561d4425a021a2;
#[doc(hidden)]
pub use crate::natives::client::network_unregister_networked_entity as N_0x7368e683bb9038d6;
#[doc(hidden)]
pub use crate::natives::client::draw_sprite_poly_2 as N_0x736d7aa1b750856b;
pub use crate::natives::client::n_0x737e398138550fff as N_0x737e398138550fff;
pub use crate::natives::client::n_0x741a3d8380319a81 as N_0x741a3d8380319a81;
pub use crate::natives::client::n_0x742b58f723233ed9 as N_0x742b58f723233ed9;
#[doc(hidden)]
pub use crate::natives::client::show_tick_on_blip as N_0x74513ea3e505181e;
#[doc(hidden)]
pub use crate::natives::client::network_is_offline_invite_pending as N_0x74698374c45701d2;
#[doc(hidden)]
pub use crate::natives::client::network_session_is_closed_crew as N_0x74732c6ca90da2b4;
pub use crate::natives::client::n_0x74a0fd0688f1ee45 as N_0x74a0fd0688f1ee45;
#[doc(hidden)]
pub use crate::natives::client::is_aim_cam_third_person_active as N_0x74bd83ea840f6bc9;
#[doc(hidden)]
pub use crate::natives::client::enable_movie_keyframe_wait as N_0x74c180030fde4b69;
#[doc(hidden)]
pub use crate::natives::client::allow_player_switch_outro as N_0x74de2e8739086740;
pub use crate::natives::client::n_0x74fb3e29e6d10fa9 as N_0x74fb3e29e6d10fa9;
#[doc(hidden)]
pub use crate::natives::client::get_sound_id_from_network_id as N_0x75262fd12d0a1c84;
#[doc(hidden)]
pub use crate::natives::client::network_clan_is_rockstar_clan as N_0x7543bb439f63792b;
pub use crate::natives::client::n_0x754615490a029508 as N_0x754615490a029508;
#[doc(hidden)]
pub use crate::natives::client::are_plane_propellers_intact as N_0x755d6d5267cbbd7e;
#[doc(hidden)]
pub use crate::natives::client::disable_vehicle_world_collision as N_0x75627043c6aa90ad;
#[doc(hidden)]
pub use crate::natives::client::sc_profanity_check_string as N_0x75632c5ecd7ed843;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_ramp_upwards_launch_motion as N_0x756ae6e962168a04;
#[doc(hidden)]
pub use crate::natives::client::override_microphone_settings as N_0x75773e11ba459e90;
#[doc(hidden)]
pub use crate::natives::client::stat_get_number_of_minutes as N_0x7583b4be4c5a41b5;
#[doc(hidden)]
pub use crate::natives::client::force_pickup_regenerate as N_0x758a5c1b3b1e1990;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_rating_count as N_0x759299c5bb31d2a9;
pub use crate::natives::client::n_0x759650634f07b6b4 as N_0x759650634f07b6b4;
#[doc(hidden)]
pub use crate::natives::client::show_height_on_blip as N_0x75a16c3da34f1245;
pub use crate::natives::client::n_0x75ba1cb3b7d40caf as N_0x75ba1cb3b7d40caf;
#[doc(hidden)]
pub use crate::natives::client::open_social_club_menu as N_0x75d3691713c3b05a;
pub use crate::natives::client::n_0x760910b49d2b98ea as N_0x760910b49d2b98ea;
#[doc(hidden)]
pub use crate::natives::client::add_text_component_substring_phone_number as N_0x761b77454205a61d;
pub use crate::natives::client::n_0x762db2d380b48d04 as N_0x762db2d380b48d04;
#[doc(hidden)]
pub use crate::natives::client::display_hud_when_dead_this_frame as N_0x7669f9e39dc17063;
#[doc(hidden)]
pub use crate::natives::client::set_floating_help_text_screen_position as N_0x7679cc1bcebe3d4c;
#[doc(hidden)]
pub use crate::natives::client::is_scaleform_movie_method_return_value_ready as N_0x768ff8961ba904d6;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_total as N_0x769951e2455e2eb5;
pub use crate::natives::client::n_0x76b3f29d3f967692 as N_0x76b3f29d3f967692;
pub use crate::natives::client::n_0x76bba2cee66d47e9 as N_0x76bba2cee66d47e9;
#[doc(hidden)]
pub use crate::natives::client::network_has_social_networking_sharing_priv as N_0x76bf03fadbf154f5;
pub use crate::natives::client::n_0x76d26a22750e849e as N_0x76d26a22750e849e;
#[doc(hidden)]
pub use crate::natives::client::network_has_follow_invite as N_0x76d9b976c4c09fde;
#[doc(hidden)]
pub use crate::natives::client::network_get_vc_bank_balance as N_0x76ef28da05ea395a;
#[doc(hidden)]
pub use crate::natives::client::set_radio_station_music_only as N_0x774bd811f656a122;
#[doc(hidden)]
pub use crate::natives::client::clear_dynamic_pause_menu_error_message as N_0x7792424aa0eac32e;
#[doc(hidden)]
pub use crate::natives::client::get_debug_camera as N_0x77c3cec46be286f6;
#[doc(hidden)]
pub use crate::natives::client::set_fake_pausemap_player_position_this_frame as N_0x77e2dd177910e1cf;
#[doc(hidden)]
pub use crate::natives::client::pause_menuception_go_deeper as N_0x77f16b447824da6c;
#[doc(hidden)]
pub use crate::natives::client::set_object_force_vehicles_to_avoid as N_0x77f33f2ccf64b3aa;
pub use crate::natives::client::n_0x77faddcbe3499df7 as N_0x77faddcbe3499df7;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_literal_string as N_0x77fe3402004cd1b0;
pub use crate::natives::client::n_0x7808619f31ff22db as N_0x7808619f31ff22db;
pub use crate::natives::client::n_0x7813e8b8c4ae4799 as N_0x7813e8b8c4ae4799;
#[doc(hidden)]
pub use crate::natives::client::set_movement_mode_override as N_0x781de8fa214e87d2;
pub use crate::natives::client::n_0x78321bea235fd8cd as N_0x78321bea235fd8cd;
#[doc(hidden)]
pub use crate::natives::client::has_ped_preload_prop_data_finished as N_0x784002a632822099;
#[doc(hidden)]
pub use crate::natives::client::set_floating_help_text_world_position as N_0x784ba7e0eceb4178;
#[doc(hidden)]
pub use crate::natives::client::set_local_player_can_collect_portable_pickups as N_0x78857fc65cadb909;
#[doc(hidden)]
pub use crate::natives::client::set_floating_help_text_style as N_0x788e7fd431bd67f1;
#[doc(hidden)]
pub use crate::natives::client::get_player_switch_jump_cut_index as N_0x78c0d93253149435;
#[doc(hidden)]
pub use crate::natives::client::set_ped_cloth_package_index as N_0x78c4e9961db3eb5b;
pub use crate::natives::client::n_0x78ceee41f49f421f as N_0x78ceee41f49f421f;
pub use crate::natives::client::n_0x78e8e3a640178255 as N_0x78e8e3a640178255;
#[doc(hidden)]
pub use crate::natives::client::hired_limo as N_0x792271ab35c356a4;
pub use crate::natives::client::n_0x793ff272d5b365f4 as N_0x793ff272d5b365f4;
pub use crate::natives::client::n_0x796a877e459b99ea as N_0x796a877e459b99ea;
#[doc(hidden)]
pub use crate::natives::client::network_set_current_data_manager_handle as N_0x796a87b3b68d1f3d;
#[doc(hidden)]
pub use crate::natives::client::reserve_network_local_objects as N_0x797f9c5e661d920e;
#[doc(hidden)]
pub use crate::natives::client::draw_sphere as N_0x799017f9e3b10112;
#[doc(hidden)]
pub use crate::natives::client::playstats_acquired_hidden_package as N_0x79ab33f0fbfac40c;
#[doc(hidden)]
pub use crate::natives::client::set_table_games_camera_this_update as N_0x79c0e43eb9b944e2;
pub use crate::natives::client::n_0x79d310a861697cc9 as N_0x79d310a861697cc9;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_extended_removal_range as N_0x79df7e806202ce01;
pub use crate::natives::client::n_0x79edac677ca62f81 as N_0x79edac677ca62f81;
pub use crate::natives::client::n_0x7a42b2e236e71415 as N_0x7a42b2e236e71415;
#[doc(hidden)]
pub use crate::natives::client::stop_current_playing_speech as N_0x7a73d05a607734c7;
pub use crate::natives::client::n_0x7ac24eab6d74118d as N_0x7ac24eab6d74118d;
#[doc(hidden)]
pub use crate::natives::client::network_set_script_ready_for_events as N_0x7ac752103856fb20;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_unlock_tu_with_color as N_0x7ae0589093a2e088;
pub use crate::natives::client::n_0x7b18da61f6bae9d5 as N_0x7b18da61f6bae9d5;
#[doc(hidden)]
pub use crate::natives::client::set_main_player_blip_colour as N_0x7b21e0bb01e8224a;
#[doc(hidden)]
pub use crate::natives::client::is_screenblur_fade_running as N_0x7b226c785a52a0a9;
#[doc(hidden)]
pub use crate::natives::client::get_filename_for_audio_conversation as N_0x7b5280eba9840c72;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_big_text as N_0x7b7723747ccb55b6;
#[doc(hidden)]
pub use crate::natives::client::ignore_menu_preference_for_bonnet_camera_this_update as N_0x7b8a361c1813fbef;
pub use crate::natives::client::n_0x7bae68775557ae0b as N_0x7bae68775557ae0b;
pub use crate::natives::client::n_0x7bbe7ff626a591fe as N_0x7bbe7ff626a591fe;
#[doc(hidden)]
pub use crate::natives::client::set_cam_spline_node_extra_flags as N_0x7bf1a54ae67ac070;
#[doc(hidden)]
pub use crate::natives::client::detach_container_from_handler_frame as N_0x7c0043fdff6436bc;
#[doc(hidden)]
pub use crate::natives::client::stop_bring_vehicle_to_halt as N_0x7c06330bfdda182e;
pub use crate::natives::client::n_0x7c226d5346d4d10a as N_0x7c226d5346d4d10a;
pub use crate::natives::client::n_0x7c4fccd2e4deb394 as N_0x7c4fccd2e4deb394;
#[doc(hidden)]
pub use crate::natives::client::get_are_camera_controls_disabled as N_0x7c814d2fb49f40c0;
#[doc(hidden)]
pub use crate::natives::client::network_spent_player_healthcare as N_0x7c99101f7fce2ee5;
#[doc(hidden)]
pub use crate::natives::client::water_override_set_ripplebumpiness as N_0x7c9c0b1eeb1f9072;
#[doc(hidden)]
pub use crate::natives::client::get_ai_blip_2 as N_0x7cd934010e115c2c;
#[doc(hidden)]
pub use crate::natives::client::set_ped_voice_group as N_0x7cdc8c3b89f661b3;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_description_hash as N_0x7cf0448787b23758;
pub use crate::natives::client::n_0x7d36291161859389 as N_0x7d36291161859389;
pub use crate::natives::client::n_0x7d395ea61622e116 as N_0x7d395ea61622e116;
#[doc(hidden)]
pub use crate::natives::client::streamvol_has_loaded as N_0x7d41e9d2d17c5b2d;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_allow_homing_missle_lockon as N_0x7d6f9a3ef26136a0;
#[doc(hidden)]
pub use crate::natives::client::request_ped_visibility_tracking as N_0x7d7a2e43e74e2eb8;
pub use crate::natives::client::n_0x7d8ba05688ad64c7 as N_0x7d8ba05688ad64c7;
pub use crate::natives::client::n_0x7db18ca8cad5b098 as N_0x7db18ca8cad5b098;
pub use crate::natives::client::n_0x7db53b37a2f211a0 as N_0x7db53b37a2f211a0;
#[doc(hidden)]
pub use crate::natives::client::set_cam_dof_fnumber_of_lens as N_0x7dd234d6f3914c5b;
pub use crate::natives::client::n_0x7e07c78925d5fd96 as N_0x7e07c78925d5fd96;
#[doc(hidden)]
pub use crate::natives::client::get_menu_layout_changed_event_details as N_0x7e17be53e1aaabaf;
pub use crate::natives::client::n_0x7e2bd3ef6c205f09 as N_0x7e2bd3ef6c205f09;
pub use crate::natives::client::n_0x7e6946f68a38b74f as N_0x7e6946f68a38b74f;
#[doc(hidden)]
pub use crate::natives::client::update_sound_coord as N_0x7ec3c679d0e7e46b;
pub use crate::natives::client::n_0x7ec6f9a478a6a512 as N_0x7ec6f9a478a6a512;
#[doc(hidden)]
pub use crate::natives::client::set_interior_zoom_level_decreased as N_0x7ec8aba5e74b3d7a;
pub use crate::natives::client::n_0x7ecdf98587e92dec as N_0x7ecdf98587e92dec;
#[doc(hidden)]
pub use crate::natives::client::start_shape_test_los_probe as N_0x7ee9f5d83dd4f90e;
pub use crate::natives::client::n_0x7eec2a316c250073 as N_0x7eec2a316c250073;
pub use crate::natives::client::n_0x7ef7649b64d7ff10 as N_0x7ef7649b64d7ff10;
pub use crate::natives::client::n_0x7f2c4cdf2e82df4c as N_0x7f2c4cdf2e82df4c;
#[doc(hidden)]
pub use crate::natives::client::is_synchronized_scene_hold_last_frame as N_0x7f2f4f13ac5257ef;
#[doc(hidden)]
pub use crate::natives::client::disable_input_group as N_0x7f4724035fdca1dd;
pub use crate::natives::client::n_0x7f8f6405f4777af6 as N_0x7f8f6405f4777af6;
pub use crate::natives::client::n_0x7f96f23fa9b73327 as N_0x7f96f23fa9b73327;
pub use crate::natives::client::n_0x7fa5d82b8f58ec06 as N_0x7fa5d82b8f58ec06;
pub use crate::natives::client::n_0x7fcc39c46c3c03bd as N_0x7fcc39c46c3c03bd;
#[doc(hidden)]
pub use crate::natives::client::ugc_request_content_data_from_params as N_0x7fd2990af016795e;
pub use crate::natives::client::n_0x7ffcbfee44ecfabf as N_0x7ffcbfee44ecfabf;
pub use crate::natives::client::n_0x80054d7fcc70eec6 as N_0x80054d7fcc70eec6;
pub use crate::natives::client::n_0x801879a9b4f4b2fb as N_0x801879a9b4f4b2fb;
#[doc(hidden)]
pub use crate::natives::client::stop_cutscene_audio as N_0x806058bbdc136e06;
#[doc(hidden)]
pub use crate::natives::client::set_player_is_in_director_mode as N_0x808519373fd336a3;
#[doc(hidden)]
pub use crate::natives::client::get_replay_stat_at_index as N_0x8098c8d6597aae18;
#[doc(hidden)]
pub use crate::natives::client::get_control_group_instructional_button as N_0x80c2fd58d720c801;
#[doc(hidden)]
pub use crate::natives::client::get_packed_bool_stat_key as N_0x80c75307b1c42837;
pub use crate::natives::client::n_0x80e3357fdef45c21 as N_0x80e3357fdef45c21;
#[doc(hidden)]
pub use crate::natives::client::add_text_component_substring_blip_name as N_0x80ead8e2e1d5d52e;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_cam_fov as N_0x80ec114669daeff4;
#[doc(hidden)]
pub use crate::natives::client::thefeed_clear_frozen_post as N_0x80fe4f3ab4e1b62a;
pub use crate::natives::client::n_0x810b5fcc52ec7ff0 as N_0x810b5fcc52ec7ff0;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_is_session_refresh_pending as N_0x810e8431c0614bf9;
#[doc(hidden)]
pub use crate::natives::client::network_is_cloud_background_script_request_pending as N_0x8132c0eb8b2b3293;
#[doc(hidden)]
pub use crate::natives::client::network_money_can_bet as N_0x81404f3dc124fe5b;
#[doc(hidden)]
pub use crate::natives::client::sc_licenseplate_get_add_status as N_0x8147fff6a718e1ad;
pub use crate::natives::client::n_0x814af7dcaacc597b as N_0x814af7dcaacc597b;
#[doc(hidden)]
pub use crate::natives::client::network_get_entity_net_script_id as N_0x815f18ad865f057f;
#[doc(hidden)]
pub use crate::natives::client::apply_ped_blood_damage_by_zone as N_0x816f6981c60bf53b;
pub use crate::natives::client::n_0x817b86108eb94e51 as N_0x817b86108eb94e51;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_weapon_restricted_ammo as N_0x8181ce2f25cb9bb7;
#[doc(hidden)]
pub use crate::natives::client::is_ped_shader_effect_valid as N_0x81aa517fbba05d39;
pub use crate::natives::client::n_0x81cbae94390f9f89 as N_0x81cbae94390f9f89;
#[doc(hidden)]
pub use crate::natives::client::network_spent_request_job as N_0x8204da7934df3155;
pub use crate::natives::client::n_0x820e9892a77e97cd as N_0x820e9892a77e97cd;
#[doc(hidden)]
pub use crate::natives::client::network_manual_delete_character as N_0x821418c727fcacd7;
#[doc(hidden)]
pub use crate::natives::client::special_ability_activate as N_0x821fdc827d6f4090;
#[doc(hidden)]
pub use crate::natives::client::thefeed_get_first_visible_delete_remaining as N_0x82352748437638ca;
pub use crate::natives::client::n_0x8235f1bead557629 as N_0x8235f1bead557629;
#[doc(hidden)]
pub use crate::natives::client::network_get_player_owns_waypoint as N_0x82377b65e943f72d;
pub use crate::natives::client::n_0x823ec8e82ba45986 as N_0x823ec8e82ba45986;
pub use crate::natives::client::n_0x8269816f6cfd40f8 as N_0x8269816f6cfd40f8;
pub use crate::natives::client::n_0x826d1ee4d1cafc78 as N_0x826d1ee4d1cafc78;
#[doc(hidden)]
pub use crate::natives::client::set_control_light_effect_color as N_0x8290252fff36acb5;
pub use crate::natives::client::n_0x829cd22e043a2577 as N_0x829cd22e043a2577;
#[doc(hidden)]
pub use crate::natives::client::network_should_show_connectivity_troubleshooting as N_0x82a2b386716608f1;
#[doc(hidden)]
pub use crate::natives::client::set_ped_cloth_prone as N_0x82a3d6d9cc2cb8e3;
pub use crate::natives::client::n_0x82acc484ffa3b05f as N_0x82acc484ffa3b05f;
#[doc(hidden)]
pub use crate::natives::client::display_player_name_tags_on_blips as N_0x82cedc33687e1f50;
pub use crate::natives::client::n_0x82e0ac411e41a5b4 as N_0x82e0ac411e41a5b4;
#[doc(hidden)]
pub use crate::natives::client::sc_profanity_get_check_is_pending as N_0x82e4a58babc15ae7;
pub use crate::natives::client::n_0x82ebb79e258fa2b7 as N_0x82ebb79e258fa2b7;
#[doc(hidden)]
pub use crate::natives::client::get_projectile_near_ped as N_0x82fde6a57ee4ee44;
pub use crate::natives::client::n_0x830c3a44eb3f2cf9 as N_0x830c3a44eb3f2cf9;
#[doc(hidden)]
pub use crate::natives::client::set_entity_angular_velocity as N_0x8339643499d1222e;
pub use crate::natives::client::n_0x834344a414c7c85d as N_0x834344a414c7c85d;
pub use crate::natives::client::n_0x83660b734994124d as N_0x83660b734994124d;
pub use crate::natives::client::n_0x836b62713e0534ca as N_0x836b62713e0534ca;
#[doc(hidden)]
pub use crate::natives::client::set_network_enable_vehicle_position_correction as N_0x838da0936a24ed4d;
#[doc(hidden)]
pub use crate::natives::client::set_ped_phone_palette_idx as N_0x83a169eabcdb10a2;
#[doc(hidden)]
pub use crate::natives::client::set_cam_spline_node_ease as N_0x83b8201ed82a9a2d;
#[doc(hidden)]
pub use crate::natives::client::datafile_start_save_to_cloud as N_0x83bcce3224735f05;
#[doc(hidden)]
pub use crate::natives::client::network_check_communication_privileges as N_0x83f28ce49fbbffba;
#[doc(hidden)]
pub use crate::natives::client::disable_vehicle_neon_lights as N_0x83f813570ff519de;
pub use crate::natives::client::n_0x83fe8d7229593017 as N_0x83fe8d7229593017;
#[doc(hidden)]
pub use crate::natives::client::get_lockon_distance_of_current_ped_weapon as N_0x840f03e9041e2c9c;
pub use crate::natives::client::n_0x8410c5e0cd847b9d as N_0x8410c5e0cd847b9d;
#[doc(hidden)]
pub use crate::natives::client::sc_gamerdata_get_bool as N_0x8416fe4e4629d7d7;
#[doc(hidden)]
pub use crate::natives::client::set_ped_preferred_cover_set as N_0x8421eb4da7e391b9;
pub use crate::natives::client::n_0x8423541e8b3a1589 as N_0x8423541e8b3a1589;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_is_context_active as N_0x84698ab38d0c6636;
#[doc(hidden)]
pub use crate::natives::client::get_entity_heading_from_eulers as N_0x846bf6291198a71e;
#[doc(hidden)]
pub use crate::natives::client::playstats_dupe_detection as N_0x848b66100ee33b05;
pub use crate::natives::client::n_0x84a810b375e69c0e as N_0x84a810b375e69c0e;
pub use crate::natives::client::n_0x84b418e93894ac1c as N_0x84b418e93894ac1c;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_destroying_contraband as N_0x84c0116d012e8fc2;
pub use crate::natives::client::n_0x84de3b5fb3e666f0 as N_0x84de3b5fb3e666f0;
pub use crate::natives::client::n_0x84dfc579c2fc214c as N_0x84dfc579c2fc214c;
#[doc(hidden)]
pub use crate::natives::client::set_hydraulic_wheel_value as N_0x84ea99c62cb3ef0c;
#[doc(hidden)]
pub use crate::natives::client::set_car_high_speed_bump_severity_multiplier as N_0x84fd40f56075e816;
pub use crate::natives::client::n_0x851cd923176eba7c as N_0x851cd923176eba7c;
pub use crate::natives::client::n_0x8533cafde1f0f336 as N_0x8533cafde1f0f336;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_is_message_displayed as N_0x853648fd1063a213;
#[doc(hidden)]
pub use crate::natives::client::network_has_valid_ros_credentials as N_0x85443ff4c328f53b;
#[doc(hidden)]
pub use crate::natives::client::sc_profanity_get_string_passed as N_0x85535acf97fc0969;
#[doc(hidden)]
pub use crate::natives::client::network_session_is_in_voice_session as N_0x855bc38818f6f684;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_business_product as N_0x8586789730b10caf;
pub use crate::natives::client::n_0x858ec9fd25de04aa as N_0x858ec9fd25de04aa;
#[doc(hidden)]
pub use crate::natives::client::network_queue_gamer_for_status as N_0x85a0ef54a500882c;
#[doc(hidden)]
pub use crate::natives::client::are_entities_entirely_inside_garage as N_0x85b6c850546fdde2;
pub use crate::natives::client::n_0x85f6c9aba1de2bcf as N_0x85f6c9aba1de2bcf;
#[doc(hidden)]
pub use crate::natives::client::is_scaleform_movie_deleting as N_0x86255b1fc929e33e;
pub use crate::natives::client::n_0x8634cef2522d987b as N_0x8634cef2522d987b;
pub use crate::natives::client::n_0x8664170ef165c4a6 as N_0x8664170ef165c4a6;
#[doc(hidden)]
pub use crate::natives::client::hide_portable_pickup_when_detached as N_0x867458251d47ccb2;
#[doc(hidden)]
pub use crate::natives::client::get_gps_blip_route_found as N_0x869daacbbe9fa006;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_weapons_disabled as N_0x86b4b6212cb8b627;
#[doc(hidden)]
pub use crate::natives::client::network_clear_get_gamer_status as N_0x86e0660e4f5c956d;
pub use crate::natives::client::n_0x870289a558348378 as N_0x870289a558348378;
pub use crate::natives::client::n_0x870b8b7a766615c8 as N_0x870b8b7a766615c8;
#[doc(hidden)]
pub use crate::natives::client::has_pedheadshot_img_upload_failed as N_0x876928dddfccc9cd;
#[doc(hidden)]
pub use crate::natives::client::set_pickup_rope_length_for_cargobob as N_0x877c1eaeac531023;
#[doc(hidden)]
pub use crate::natives::client::set_trailer_legs_lowered as N_0x878c75c09fbdb942;
#[doc(hidden)]
pub use crate::natives::client::draw_scaleform_movie_3d as N_0x87d51d72255d4e78;
pub use crate::natives::client::n_0x87ddeb611b329a9c as N_0x87ddeb611b329a9c;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_message_get_bounty_data as N_0x87e0052f08bd64e6;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_rating_positive_count as N_0x87e5c46c187fe0ae;
#[doc(hidden)]
pub use crate::natives::client::network_is_friend_handle_online as N_0x87eb7a3ffcb314db;
#[doc(hidden)]
pub use crate::natives::client::network_get_presence_invite_is_tournament as N_0x8806cebfabd3ce05;
pub use crate::natives::client::n_0x88087ee1f28024ae as N_0x88087ee1f28024ae;
#[doc(hidden)]
pub use crate::natives::client::force_close_text_input_box as N_0x8817605c2ba76200;
pub use crate::natives::client::n_0x8821196d91fa2de5 as N_0x8821196d91fa2de5;
#[doc(hidden)]
pub use crate::natives::client::is_store_available_to_user as N_0x883d79c4071e18b3;
pub use crate::natives::client::n_0x88578f6ec36b4a3a as N_0x88578f6ec36b4a3a;
#[doc(hidden)]
pub use crate::natives::client::stat_get_save_migration_status as N_0x886913bbeaca68c1;
pub use crate::natives::client::n_0x887fa38787de8c72 as N_0x887fa38787de8c72;
pub use crate::natives::client::n_0x8881c98a31117998 as N_0x8881c98a31117998;
pub use crate::natives::client::n_0x88b588b41ff7868e as N_0x88b588b41ff7868e;
#[doc(hidden)]
pub use crate::natives::client::stop_recording_and_discard_clip as N_0x88bb3507ed41a240;
pub use crate::natives::client::n_0x88bc673ca9e0ae99 as N_0x88bc673ca9e0ae99;
#[doc(hidden)]
pub use crate::natives::client::set_ped_path_climb_cost_modifier as N_0x88e32db8c1a4aa4b;
#[doc(hidden)]
pub use crate::natives::client::set_local_player_can_use_pickups_with_this_model as N_0x88eaec617cd26926;
#[doc(hidden)]
pub use crate::natives::client::get_network_time_accurate as N_0x89023fbbf9200e9f;
#[doc(hidden)]
pub use crate::natives::client::network_spent_upgrade_sub as N_0x89049a84065ce68e;
#[doc(hidden)]
pub use crate::natives::client::play_stream_from_ped as N_0x89049dd63c08b5d1;
#[doc(hidden)]
pub use crate::natives::client::network_set_vehicle_wheels_destructible as N_0x890e2c5abed7236d;
#[doc(hidden)]
pub use crate::natives::client::get_focus_ped_on_screen as N_0x89215ec747df244a;
#[doc(hidden)]
pub use crate::natives::client::set_entity_for_null_conv_ped as N_0x892b6ab8f33606f5;
pub use crate::natives::client::n_0x8951eb9c6906d3c8 as N_0x8951eb9c6906d3c8;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_get_transaction_manager_data as N_0x897433d292b44130;
pub use crate::natives::client::n_0x8989cbd7b4e82534 as N_0x8989cbd7b4e82534;
#[doc(hidden)]
pub use crate::natives::client::get_state_of_rayfire_map_object as N_0x899ba936634a322e;
#[doc(hidden)]
pub use crate::natives::client::reset_particle_fx_override as N_0x89c8553dd3274aae;
#[doc(hidden)]
pub use crate::natives::client::is_handler_frame_above_container as N_0x89d630cf5ea96d23;
#[doc(hidden)]
pub use crate::natives::client::does_scenario_blocking_area_exist as N_0x8a24b067d175a7bd;
#[doc(hidden)]
pub use crate::natives::client::patch_decal_diffuse_map as N_0x8a35c742130c6080;
pub use crate::natives::client::n_0x8a4416c0db05fa66 as N_0x8a4416c0db05fa66;
#[doc(hidden)]
pub use crate::natives::client::interrupt_conversation_and_pause as N_0x8a694d7a68f8dc38;
#[doc(hidden)]
pub use crate::natives::client::request_models_in_room as N_0x8a7a40100edfec58;
#[doc(hidden)]
pub use crate::natives::client::network_buy_fairground_ride as N_0x8a7b3952dd64d2b5;
#[doc(hidden)]
pub use crate::natives::client::playstats_stop_tracking_stunts as N_0x8a800daccc0da55d;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_is_message_displayed as N_0x8a9ba1ab3e237613;
#[doc(hidden)]
pub use crate::natives::client::loadingscreen_get_load_freemode_with_event_name as N_0x8aa464d4e0f6accd;
#[doc(hidden)]
pub use crate::natives::client::enable_aircraft_obstacle_avoidance as N_0x8aa9180de2fedd45;
#[doc(hidden)]
pub use crate::natives::client::get_heightmap_top_z_for_area as N_0x8abe8608576d9ce3;
pub use crate::natives::client::n_0x8b0c2964ba471961 as N_0x8b0c2964ba471961;
pub use crate::natives::client::n_0x8b4ffc790ca131ef as N_0x8b4ffc790ca131ef;
#[doc(hidden)]
pub use crate::natives::client::network_session_set_matchmaking_group_max as N_0x8b6a4dd0af9ce215;
pub use crate::natives::client::n_0x8b9cdbd6c566c38c as N_0x8b9cdbd6c566c38c;
#[doc(hidden)]
pub use crate::natives::client::set_gameplay_cam_follow_ped_this_update as N_0x8bbacbf51da047a8;
#[doc(hidden)]
pub use crate::natives::client::get_player_health_recharge_limit as N_0x8bc515bae4aaf8ff;
#[doc(hidden)]
pub use crate::natives::client::get_status_of_texture_download as N_0x8bd6c6dea20e82c6;
#[doc(hidden)]
pub use crate::natives::client::get_ground_z_and_normal_for_3d_coord as N_0x8bdc7bfc57a81e76;
#[doc(hidden)]
pub use crate::natives::client::network_access_tunable_int as N_0x8be1146dfd5d4468;
pub use crate::natives::client::n_0x8bf907833be275de as N_0x8bf907833be275de;
#[doc(hidden)]
pub use crate::natives::client::replay_free_cam_get_max_range as N_0x8bfceb5ea1b161b6;
#[doc(hidden)]
pub use crate::natives::client::task_perform_sequence_locally as N_0x8c33220c8d78ca0d;
#[doc(hidden)]
pub use crate::natives::client::create_parachute_bag_object as N_0x8c4f3bf23b6237db;
pub use crate::natives::client::n_0x8c8d2739ba44af0f as N_0x8c8d2739ba44af0f;
pub use crate::natives::client::n_0x8c9d11605e59d955 as N_0x8c9d11605e59d955;
pub use crate::natives::client::n_0x8caab2bd3ea58bd4 as N_0x8caab2bd3ea58bd4;
pub use crate::natives::client::n_0x8cc469ab4d349b7c as N_0x8cc469ab4d349b7c;
pub use crate::natives::client::n_0x8cde909a0370bb3a as N_0x8cde909a0370bb3a;
pub use crate::natives::client::n_0x8cff648fbd7330f1 as N_0x8cff648fbd7330f1;
#[doc(hidden)]
pub use crate::natives::client::network_is_psn_available as N_0x8d11e61a4abf49cc;
#[doc(hidden)]
pub use crate::natives::client::get_extra_content_pack_has_been_installed as N_0x8d30f648014a92b5;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_sprayable as N_0x8d474c8faeff6cde;
pub use crate::natives::client::n_0x8d74e26f54b4e5c3 as N_0x8d74e26f54b4e5c3;
pub use crate::natives::client::n_0x8d768602adef2245 as N_0x8d768602adef2245;
#[doc(hidden)]
pub use crate::natives::client::get_coords_of_projectile_type_in_area as N_0x8d7a43ec6a5fea45;
pub use crate::natives::client::n_0x8d8adb562f09a245 as N_0x8d8adb562f09a245;
pub use crate::natives::client::n_0x8d9df6eca8768583 as N_0x8d9df6eca8768583;
#[doc(hidden)]
pub use crate::natives::client::attach_cam_to_vehicle_bone as N_0x8db3f12a02caef72;
#[doc(hidden)]
pub use crate::natives::client::set_mouse_cursor_style as N_0x8db8cffd58b62552;
#[doc(hidden)]
pub use crate::natives::client::find_random_point_in_space as N_0x8dc9675797123522;
pub use crate::natives::client::n_0x8dca505a5c196f05 as N_0x8dca505a5c196f05;
pub use crate::natives::client::n_0x8e243837643d9583 as N_0x8e243837643d9583;
#[doc(hidden)]
pub use crate::natives::client::allow_player_switch_ascent as N_0x8e2a065abdae6994;
#[doc(hidden)]
pub use crate::natives::client::set_hydraulic_wheel_state as N_0x8ea86df356801c7d;
pub use crate::natives::client::n_0x8ec74ceb042e7cff as N_0x8ec74ceb042e7cff;
pub use crate::natives::client::n_0x8ef52acaecc51d9c as N_0x8ef52acaecc51d9c;
#[doc(hidden)]
pub use crate::natives::client::script_race_get_player_split_time as N_0x8ef5573a1f801a5c;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_crew_rankup as N_0x8efccf6ec66d85e4;
pub use crate::natives::client::n_0x8f08017f9d7c47bd as N_0x8f08017f9d7c47bd;
pub use crate::natives::client::n_0x8f0d5ba1c2cc91d7 as N_0x8f0d5ba1c2cc91d7;
#[doc(hidden)]
pub use crate::natives::client::network_can_communicate_with_gamer_2 as N_0x8f5d1ad832aeb06c;
#[doc(hidden)]
pub use crate::natives::client::datafile_delete_requested_file as N_0x8f5ea1c01d65a100;
#[doc(hidden)]
pub use crate::natives::client::set_boat_sinks_when_wrecked as N_0x8f719973e1445ba2;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_override_button_text as N_0x8f9ee5687f8eeccd;
#[doc(hidden)]
pub use crate::natives::client::play_tennis_dive_anim as N_0x8fa9c42fc5d7c64b;
#[doc(hidden)]
pub use crate::natives::client::set_ped_can_play_ambient_idles as N_0x8fd89a6240813fd0;
#[doc(hidden)]
pub use crate::natives::client::set_gps_custom_route_render as N_0x900086f371220b6f;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_steering_bias_scalar as N_0x9007a2f21dc108d4;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_line_count as N_0x9040dfb09be75706;
#[doc(hidden)]
pub use crate::natives::client::is_pausemap_in_interior_mode as N_0x9049fe339d5f6f6f;
#[doc(hidden)]
pub use crate::natives::client::datafile_get_file_dict as N_0x906b778ca1dc72b6;
pub use crate::natives::client::n_0x906ca41a4b74eca4 as N_0x906ca41a4b74eca4;
pub use crate::natives::client::n_0x908311265d42a820 as N_0x908311265d42a820;
pub use crate::natives::client::n_0x9097eb6d4bb9a12a as N_0x9097eb6d4bb9a12a;
#[doc(hidden)]
pub use crate::natives::client::get_menu_ped_masked_int_stat as N_0x90a6526cf0381030;
#[doc(hidden)]
pub use crate::natives::client::get_status_of_take_mission_creator_photo as N_0x90a78ecaa4e78453;
#[doc(hidden)]
pub use crate::natives::client::set_ambient_vehicle_range_multiplier_this_frame as N_0x90b6da738a9a25da;
pub use crate::natives::client::n_0x90cd7c6871fbf1b4 as N_0x90cd7c6871fbf1b4;
#[doc(hidden)]
pub use crate::natives::client::playstats_quickfix_tool as N_0x90d0622866e80445;
#[doc(hidden)]
pub use crate::natives::client::set_enable_arena_prop_physics as N_0x911024442f4898f0;
#[doc(hidden)]
pub use crate::natives::client::is_reportugc_menu_open as N_0x9135584d09a3437e;
pub use crate::natives::client::n_0x916ca67d26fd1e37 as N_0x916ca67d26fd1e37;
#[doc(hidden)]
pub use crate::natives::client::add_dispatch_spawn_blocking_angled_area as N_0x918c7b2d2ff3928b;
#[doc(hidden)]
pub use crate::natives::client::set_disable_vehicle_engine_fires as N_0x91a0bd635321f145;
#[doc(hidden)]
pub use crate::natives::client::network_get_ros_privilege_25 as N_0x91b87c55093de351;
#[doc(hidden)]
pub use crate::natives::client::has_filled_vehicle_population as N_0x91d6dd290888cbab;
#[doc(hidden)]
pub use crate::natives::client::create_air_defence_sphere as N_0x91ef34584710be99;
pub use crate::natives::client::n_0x91ef6ee6419e5b97 as N_0x91ef6ee6419e5b97;
#[doc(hidden)]
pub use crate::natives::client::force_room_for_game_viewport as N_0x920d853f3e17f1da;
#[doc(hidden)]
pub use crate::natives::client::is_task_move_network_active as N_0x921ce12c489c4c41;
pub use crate::natives::client::n_0x9237e334f6e43156 as N_0x9237e334f6e43156;
#[doc(hidden)]
pub use crate::natives::client::network_request_cloud_background_scripts as N_0x924426bffd82e915;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_disable_busyspinner as N_0x9245e81072704b8a;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_sell_bunker as N_0x9251b6abf2d0a5b4;
#[doc(hidden)]
pub use crate::natives::client::network_spent_carclub as N_0x925227803a0eaa1b;
#[doc(hidden)]
pub use crate::natives::client::get_position_of_vehicle_recording_id_at_time as N_0x92523b76657a517d;
#[doc(hidden)]
pub use crate::natives::client::start_benchmark_recording as N_0x92790862e36c2ada;
#[doc(hidden)]
pub use crate::natives::client::playstats_start_tracking_stunts as N_0x928dbfb892638ef3;
#[doc(hidden)]
pub use crate::natives::client::prevent_collection_of_portable_pickup as N_0x92aefb5f6e294023;
#[doc(hidden)]
pub use crate::natives::client::task_plane_taxi as N_0x92c360b5f15d2302;
#[doc(hidden)]
pub use crate::natives::client::clear_extra_timecycle_modifier as N_0x92ccc17a7a2285da;
pub use crate::natives::client::n_0x92da6e70ef249bd1 as N_0x92da6e70ef249bd1;
#[doc(hidden)]
pub use crate::natives::client::thefeed_set_next_post_background_color as N_0x92f0da1e27db96dc;
pub use crate::natives::client::n_0x92fc0eedfac04a14 as N_0x92fc0eedfac04a14;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_get_message_is_read_at_index as N_0x93028f1db42bfd08;
#[doc(hidden)]
pub use crate::natives::client::request_scaleform_script_hud_movie as N_0x9304881d6f6537ea;
#[doc(hidden)]
pub use crate::natives::client::sc_profanity_get_string_status as N_0x930de22f07b1cce3;
pub use crate::natives::client::n_0x930f504203f561c9 as N_0x930f504203f561c9;
pub use crate::natives::client::n_0x933bbeeb8c61b5f4 as N_0x933bbeeb8c61b5f4;
#[doc(hidden)]
pub use crate::natives::client::network_pay_match_entry_fee as N_0x9346e14f2af74d46;
#[doc(hidden)]
pub use crate::natives::client::network_spent_im_ability as N_0x93aa4165cb67e925;
#[doc(hidden)]
pub use crate::natives::client::ugc_did_get_succeed as N_0x941e5306bcd7c2c7;
pub use crate::natives::client::n_0x94538037ee44f5cf as N_0x94538037ee44f5cf;
pub use crate::natives::client::n_0x9465e683b12d3f6b as N_0x9465e683b12d3f6b;
pub use crate::natives::client::n_0x9489659372a81585 as N_0x9489659372a81585;
pub use crate::natives::client::n_0x949f397a288b28b3 as N_0x949f397a288b28b3;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_hook_can_attach as N_0x94a68da412c4007d;
#[doc(hidden)]
pub use crate::natives::client::network_is_getting_gamer_status as N_0x94a8394d150b013a;
#[doc(hidden)]
pub use crate::natives::client::network_session_crew_matchmaking as N_0x94bc51e9449d917f;
#[doc(hidden)]
pub use crate::natives::client::stat_get_packed_int_mask as N_0x94f12abf9c79e339;
#[doc(hidden)]
pub use crate::natives::client::lock_radio_station as N_0x94f2e83ead7e6b82;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_set_telemetry_nonce_seed as N_0x9507d4271988e1ae;
#[doc(hidden)]
pub use crate::natives::client::init_synch_scene_audio_with_entity as N_0x950a154b8dab6185;
#[doc(hidden)]
pub use crate::natives::client::set_ped_vehicle_forced_seat_usage as N_0x952f06beecd775cc;
#[doc(hidden)]
pub use crate::natives::client::register_pedheadshot_transparent as N_0x953563ce563143af;
#[doc(hidden)]
pub use crate::natives::client::clear_area_leave_vehicle_health as N_0x957838aaf91bd12d;
pub use crate::natives::client::n_0x95a7dabddbb78ae7 as N_0x95a7dabddbb78ae7;
pub use crate::natives::client::n_0x95baf97c82464629 as N_0x95baf97c82464629;
#[doc(hidden)]
pub use crate::natives::client::set_trailer_legs_raised as N_0x95cf53b3d687f9fa;
#[doc(hidden)]
pub use crate::natives::client::remove_multiplayer_wallet_cash as N_0x95cf81bd06ee1887;
#[doc(hidden)]
pub use crate::natives::client::override_ped_badge_texture as N_0x95eb5e34f821babe;
#[doc(hidden)]
pub use crate::natives::client::network_get_age_group as N_0x9614b71f8adb982b;
pub use crate::natives::client::n_0x9640e30a7f395e4b as N_0x9640e30a7f395e4b;
pub use crate::natives::client::n_0x9641588dab93b4b5 as N_0x9641588dab93b4b5;
#[doc(hidden)]
pub use crate::natives::client::clear_launch_params as N_0x966dd84fb6a46017;
#[doc(hidden)]
pub use crate::natives::client::add_petrol_trail_decal_info as N_0x967278682cb6967a;
#[doc(hidden)]
pub use crate::natives::client::get_is_player_in_animal_form as N_0x9689123e3f213aa5;
pub use crate::natives::client::n_0x96e2929292a4db77 as N_0x96e2929292a4db77;
pub use crate::natives::client::n_0x96e6d5150dbf1c09 as N_0x96e6d5150dbf1c09;
#[doc(hidden)]
pub use crate::natives::client::set_object_stunt_prop_speedup as N_0x96ee0eba0163df80;
#[doc(hidden)]
pub use crate::natives::client::get_cutscene_end_time as N_0x971d7b15bcdbef99;
#[doc(hidden)]
pub use crate::natives::client::set_object_texture_variation as N_0x971da0055324d033;
#[doc(hidden)]
pub use crate::natives::client::network_access_tunable_float_hash as N_0x972bc203bbc4c4d5;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_doors_locked_for_non_script_players as N_0x9737a37136f07e75;
pub use crate::natives::client::n_0x973d76aa760a6cb6 as N_0x973d76aa760a6cb6;
#[doc(hidden)]
pub use crate::natives::client::network_is_multiplayer_disabled as N_0x9747292807126eda;
#[doc(hidden)]
pub use crate::natives::client::set_max_health_hud_display as N_0x975d66a0bc17064c;
#[doc(hidden)]
pub use crate::natives::client::network_respawn_coords as N_0x9769f811d1785b03;
#[doc(hidden)]
pub use crate::natives::client::can_pay_goon as N_0x9777734dad16992f;
pub use crate::natives::client::n_0x977ca98939e82e4b as N_0x977ca98939e82e4b;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_cam_far_dof as N_0x9780f32bcaf72431;
pub use crate::natives::client::n_0x97841634ef7df1d6 as N_0x97841634ef7df1d6;
#[doc(hidden)]
pub use crate::natives::client::network_get_background_loading_recipients as N_0x97a770beef227e2b;
#[doc(hidden)]
pub use crate::natives::client::set_ped_ai_blip_notice_range as N_0x97c65887d4b37fa9;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_crewtag as N_0x97c9e4e7024a8f2c;
#[doc(hidden)]
pub use crate::natives::client::set_force_hd_vehicle as N_0x97ce68cb032583f0;
#[doc(hidden)]
pub use crate::natives::client::network_override_send_restrictions as N_0x97dd4c5944cc2e6a;
pub use crate::natives::client::n_0x97e7e2c04245115b as N_0x97e7e2c04245115b;
pub use crate::natives::client::n_0x97ffb4adeed08066 as N_0x97ffb4adeed08066;
#[doc(hidden)]
pub use crate::natives::client::set_mouse_cursor_visible as N_0x98215325a695e78a;
pub use crate::natives::client::n_0x9849de24fcf23ccc as N_0x9849de24fcf23ccc;
pub use crate::natives::client::n_0x98c3cf913d895111 as N_0x98c3cf913d895111;
#[doc(hidden)]
pub use crate::natives::client::draw_showroom as N_0x98c4fe6ec34154ca;
pub use crate::natives::client::n_0x98d18905bf723b99 as N_0x98d18905bf723b99;
pub use crate::natives::client::n_0x98e2bc1ca26287c3 as N_0x98e2bc1ca26287c3;
pub use crate::natives::client::n_0x98edf76a7271e4f2 as N_0x98edf76a7271e4f2;
#[doc(hidden)]
pub use crate::natives::client::get_entity_attached_to_cargobob as N_0x99093f60746708ca;
pub use crate::natives::client::n_0x9911f4a24485f653 as N_0x9911f4a24485f653;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_has_player_bookmarked as N_0x993cbe59d350d225;
#[doc(hidden)]
pub use crate::natives::client::network_spent_robbed_by_mugger as N_0x995a65f15f581359;
#[doc(hidden)]
pub use crate::natives::client::get_num_successful_stunt_jumps as N_0x996dd1e1e02f1008;
pub use crate::natives::client::n_0x998e18ceb44487fc as N_0x998e18ceb44487fc;
pub use crate::natives::client::n_0x99a05839c46ce316 as N_0x99a05839c46ce316;
#[doc(hidden)]
pub use crate::natives::client::start_petrol_trail_decals as N_0x99ac7f0d8b9c893d;
#[doc(hidden)]
pub use crate::natives::client::add_vehicle_phone_explosive_device as N_0x99ad4cccb128cbc9;
#[doc(hidden)]
pub use crate::natives::client::network_apply_cached_player_head_blend_data as N_0x99b72c7abde5c910;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_kers_allowed as N_0x99c82f8a139f3e4e;
pub use crate::natives::client::n_0x99cad8e7afdb60fa as N_0x99cad8e7afdb60fa;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_message_do_apply as N_0x9a2c8064b6c1e41a;
#[doc(hidden)]
pub use crate::natives::client::set_ambient_voice_name_hash as N_0x9a53ded9921de990;
pub use crate::natives::client::n_0x9a62ec95ae10e011 as N_0x9a62ec95ae10e011;
#[doc(hidden)]
pub use crate::natives::client::get_cloud_time_as_int as N_0x9a73240b49945c76;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_generator_area_of_interest as N_0x9a75585fb2e54fad;
pub use crate::natives::client::n_0x9a77dfd295e29b09 as N_0x9a77dfd295e29b09;
#[doc(hidden)]
pub use crate::natives::client::have_vehicle_mods_streamed_in as N_0x9a83f5f9963775ef;
#[doc(hidden)]
pub use crate::natives::client::suppress_crime_this_frame as N_0x9a987297ed8bd838;
#[doc(hidden)]
pub use crate::natives::client::network_get_primary_clan_data_clear as N_0x9aa46badad0e27ed;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_flight_nozzle_position_immediate as N_0x9aa47fff660cb932;
pub use crate::natives::client::n_0x9ac92eed5e4793ab as N_0x9ac92eed5e4793ab;
pub use crate::natives::client::n_0x9b079e5221d984d3 as N_0x9b079e5221d984d3;
#[doc(hidden)]
pub use crate::natives::client::block_dispatch_service_resource_creation as N_0x9b2bd3773123ea2f;
pub use crate::natives::client::n_0x9b4bd21d69b1e609 as N_0x9b4bd21d69b1e609;
pub use crate::natives::client::n_0x9b5016a6433a68c5 as N_0x9b5016a6433a68c5;
#[doc(hidden)]
pub use crate::natives::client::query_movie_mesh_set_state as N_0x9b6e70c5ceef4eeb;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_mp_bag_large_count as N_0x9b9aa95688f78dd3;
#[doc(hidden)]
pub use crate::natives::client::door_system_set_automatic_distance as N_0x9ba001cb45cbf627;
pub use crate::natives::client::n_0x9bd7bd55e4533183 as N_0x9bd7bd55e4533183;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_countermeasure_count as N_0x9bda23bf666f0855;
pub use crate::natives::client::n_0x9bddc73cc6a115d4 as N_0x9bddc73cc6a115d4;
#[doc(hidden)]
pub use crate::natives::client::network_spent_autoshop_modifications as N_0x9bea350d7c48061b;
pub use crate::natives::client::n_0x9becd4b9fef3f8a6 as N_0x9becd4b9fef3f8a6;
#[doc(hidden)]
pub use crate::natives::client::ugc_query_my_content as N_0x9bf438815f5d96ea;
#[doc(hidden)]
pub use crate::natives::client::sound_vehicle_horn_this_frame as N_0x9c11908013ea4715;
pub use crate::natives::client::n_0x9c6a6c19b6c0c496 as N_0x9c6a6c19b6c0c496;
#[doc(hidden)]
pub use crate::natives::client::create_non_networked_ambient_pickup as N_0x9c93764223e29c50;
#[doc(hidden)]
pub use crate::natives::client::datafile_select_ugc_stats as N_0x9cb0bfa7a9342c3d;
#[doc(hidden)]
pub use crate::natives::client::golf_trail_set_shader_params as N_0x9cfdd90b2b844bf7;
pub use crate::natives::client::n_0x9d252648778160df as N_0x9d252648778160df;
#[doc(hidden)]
pub use crate::natives::client::network_spent_request_heist as N_0x9d26502bb97bfe62;
pub use crate::natives::client::n_0x9d30687c57baa0bb as N_0x9d30687c57baa0bb;
#[doc(hidden)]
pub use crate::natives::client::set_horn_permanently_on_time as N_0x9d3af56e94c9ae98;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_silent as N_0x9d44fcce98450843;
#[doc(hidden)]
pub use crate::natives::client::network_earn_job_bonus_heist_award as N_0x9d4fdbb035229669;
pub use crate::natives::client::n_0x9d724b400a7e8ffc as N_0x9d724b400a7e8ffc;
#[doc(hidden)]
pub use crate::natives::client::get_ped_helmet_stored_hat_tex_index as N_0x9d728c1e12bf5518;
#[doc(hidden)]
pub use crate::natives::client::seethrough_set_fade_end_distance as N_0x9d75795b9dc6ebbf;
pub use crate::natives::client::n_0x9d7afcbf21c51712 as N_0x9d7afcbf21c51712;
#[doc(hidden)]
pub use crate::natives::client::set_player_rockstar_editor_disabled as N_0x9d8d44adbba61ef2;
#[doc(hidden)]
pub use crate::natives::client::create_air_defence_angled_area as N_0x9da58cdbf6bdbc08;
#[doc(hidden)]
pub use crate::natives::client::set_ped_cover_clipset_override as N_0x9dba107b4937f809;
#[doc(hidden)]
pub use crate::natives::client::enable_alien_blood_vfx as N_0x9dce1f0f78260875;
#[doc(hidden)]
pub use crate::natives::client::network_disable_invincible_flashing as N_0x9dd368bf06983221;
pub use crate::natives::client::n_0x9de5d2f723575ed0 as N_0x9de5d2f723575ed0;
#[doc(hidden)]
pub use crate::natives::client::network_is_player_equal_to_index as N_0x9de986fc9a87c474;
pub use crate::natives::client::n_0x9dfe13ecdc1ec196 as N_0x9dfe13ecdc1ec196;
pub use crate::natives::client::n_0x9e30e91fb03a2caf as N_0x9e30e91fb03a2caf;
#[doc(hidden)]
pub use crate::natives::client::invalidate_vehicle_idle_cam as N_0x9e4cfff989258472;
pub use crate::natives::client::n_0x9e6542f0ce8e70a3 as N_0x9e6542f0ce8e70a3;
#[doc(hidden)]
pub use crate::natives::client::set_social_club_tour as N_0x9e778248d6685fe0;
#[doc(hidden)]
pub use crate::natives::client::get_ground_z_excluding_objects_for_3d_coord as N_0x9e82f0f362881b29;
#[doc(hidden)]
pub use crate::natives::client::set_entity_completely_disable_collision as N_0x9ebc85ed0fffe51c;
pub use crate::natives::client::n_0x9ebd751e5787baf2 as N_0x9ebd751e5787baf2;
pub use crate::natives::client::n_0x9ec8858184cd253a as N_0x9ec8858184cd253a;
#[doc(hidden)]
pub use crate::natives::client::shutdown_and_load_most_recent_save as N_0x9eca15adfe141431;
pub use crate::natives::client::n_0x9edd76e87d5d51ba as N_0x9edd76e87d5d51ba;
pub use crate::natives::client::n_0x9f260bfb59adbca3 as N_0x9f260bfb59adbca3;
pub use crate::natives::client::n_0x9f3f689b814f2599 as N_0x9f3f689b814f2599;
#[doc(hidden)]
pub use crate::natives::client::water_override_set_ripplemaxbumpiness as N_0x9f5e6bb6b34540da;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_crew_content as N_0x9f6e2821885caee2;
pub use crate::natives::client::n_0x9f97da93681f87ea as N_0x9f97da93681f87ea;
pub use crate::natives::client::n_0x9fcb3cbfb3ead69a as N_0x9fcb3cbfb3ead69a;
#[doc(hidden)]
pub use crate::natives::client::set_ped_weapon_livery_color as N_0x9fe5633880ecd8ed;
pub use crate::natives::client::n_0x9fedf86898f100e9 as N_0x9fedf86898f100e9;
pub use crate::natives::client::n_0xa01bc64dd4bfbbac as N_0xa01bc64dd4bfbbac;
#[doc(hidden)]
pub use crate::natives::client::request_menu_ped_model as N_0xa0261aef7acfc51e;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_cam_near_dof as N_0xa03502fc581f7d9b;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_gang_pickup as N_0xa03d4ace0a3284ce;
#[doc(hidden)]
pub use crate::natives::client::is_command_line_benchmark_value_set as N_0xa049a5be0f04f2f8;
#[doc(hidden)]
pub use crate::natives::client::network_join_group_activity as N_0xa06509a691d12be4;
#[doc(hidden)]
pub use crate::natives::client::playstats_activity_done as N_0xa071e0ed98f91286;
pub use crate::natives::client::n_0xa08fe5e49bdc39dd as N_0xa08fe5e49bdc39dd;
#[doc(hidden)]
pub use crate::natives::client::network_do_transition_quickmatch_async as N_0xa091a5e44f0072e5;
#[doc(hidden)]
pub use crate::natives::client::is_music_oneshot_playing as N_0xa097ab275061fb21;
#[doc(hidden)]
pub use crate::natives::client::get_size_of_save_data as N_0xa09f896ce912481f;
pub use crate::natives::client::n_0xa0ad167e4b39d9a2 as N_0xa0ad167e4b39d9a2;
pub use crate::natives::client::n_0xa0cefcea390aab9b as N_0xa0cefcea390aab9b;
#[doc(hidden)]
pub use crate::natives::client::set_player_underwater_time_remaining as N_0xa0d3e4f7aafb7e78;
#[doc(hidden)]
pub use crate::natives::client::get_road_boundary_using_heading as N_0xa0f8a7517a273c05;
pub use crate::natives::client::n_0xa0f93d5465b3094d as N_0xa0f93d5465b3094d;
pub use crate::natives::client::n_0xa0fa4ec6a05da44e as N_0xa0fa4ec6a05da44e;
pub use crate::natives::client::n_0xa0fe76168a189ddb as N_0xa0fe76168a189ddb;
#[doc(hidden)]
pub use crate::natives::client::set_force_player_to_jump as N_0xa1183bcfee0f93d1;
pub use crate::natives::client::n_0xa12d3a5a3753cc23 as N_0xa12d3a5a3753cc23;
#[doc(hidden)]
pub use crate::natives::client::network_clan_is_emblem_ready as N_0xa134777ff7f33331;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_start_session as N_0xa135ac892a58fc07;
#[doc(hidden)]
pub use crate::natives::client::thefeed_force_render_on as N_0xa13c11e1b5c06bfc;
#[doc(hidden)]
pub use crate::natives::client::hud_weapon_wheel_get_slot_hash as N_0xa13e93403f26c812;
#[doc(hidden)]
pub use crate::natives::client::is_network_id_owned_by_participant as N_0xa1607996431332df;
pub use crate::natives::client::n_0xa17784fca9548d15 as N_0xa17784fca9548d15;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_pickup_magnet_effect_radius as N_0xa17bad153b51547e;
#[doc(hidden)]
pub use crate::natives::client::is_this_model_an_amphibious_quadbike as N_0xa1a9fc1c76a6730d;
pub use crate::natives::client::n_0xa1ae736541b0fca3 as N_0xa1ae736541b0fca3;
#[doc(hidden)]
pub use crate::natives::client::has_cut_file_loaded as N_0xa1c996c2a744262e;
#[doc(hidden)]
pub use crate::natives::client::attach_entity_to_cargobob as N_0xa1dd82f3ccf9a01e;
#[doc(hidden)]
pub use crate::natives::client::ugc_clear_modify_result as N_0xa1e5e0204a6fcc70;
pub use crate::natives::client::n_0xa213b11dff526300 as N_0xa213b11dff526300;
#[doc(hidden)]
pub use crate::natives::client::disable_head_blend_palette_color as N_0xa21c118553bbdf02;
pub use crate::natives::client::n_0xa238192f33110615 as N_0xa238192f33110615;
pub use crate::natives::client::n_0xa247f9ef01d8082e as N_0xa247f9ef01d8082e;
#[doc(hidden)]
pub use crate::natives::client::clear_restart_custom_position as N_0xa2716d40842eaf79;
pub use crate::natives::client::n_0xa2767257a320fc82 as N_0xa2767257a320fc82;
#[doc(hidden)]
pub use crate::natives::client::has_director_mode_been_triggered as N_0xa277800a9eae340e;
#[doc(hidden)]
pub use crate::natives::client::network_session_force_cancel_invite as N_0xa29177f7703b5644;
#[doc(hidden)]
pub use crate::natives::client::set_network_vehicle_position_update_multiplier as N_0xa2a707979fe754dc;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_node_is_gps_allowed as N_0xa2ae5c478b96e3b6;
pub use crate::natives::client::n_0xa2c1f5e92afe49ed as N_0xa2c1f5e92afe49ed;
pub use crate::natives::client::n_0xa2c9ac24b4061285 as N_0xa2c9ac24b4061285;
pub use crate::natives::client::n_0xa2ccbe62cd4c91a4 as N_0xa2ccbe62cd4c91a4;
pub use crate::natives::client::n_0xa2e9c1ab8a92e8cd as N_0xa2e9c1ab8a92e8cd;
#[doc(hidden)]
pub use crate::natives::client::request_commerce_item_image as N_0xa2f952104fc6dd4b;
pub use crate::natives::client::n_0xa306f470d1660581 as N_0xa306f470d1660581;
#[doc(hidden)]
pub use crate::natives::client::leaderboards_read_any_pending as N_0xa31fd15197b192bd;
#[doc(hidden)]
pub use crate::natives::client::terraingrid_activate as N_0xa356990e161c9e65;
#[doc(hidden)]
pub use crate::natives::client::set_ped_should_play_normal_scenario_exit as N_0xa3a9299c4f2adb98;
pub use crate::natives::client::n_0xa3c53804bdb68ed2 as N_0xa3c53804bdb68ed2;
pub use crate::natives::client::n_0xa3f3564a5b3646c0 as N_0xa3f3564a5b3646c0;
#[doc(hidden)]
pub use crate::natives::client::trigger_script_event_2 as N_0xa40cc53df8e50837;
#[doc(hidden)]
pub use crate::natives::client::network_get_vc_wallet_balance as N_0xa40f9c2623f6a8b5;
#[doc(hidden)]
pub use crate::natives::client::force_cinematic_rendering_this_update as N_0xa41bcd7213805aac;
#[doc(hidden)]
pub use crate::natives::client::register_noir_screen_effect_this_frame as N_0xa44ff770dfbc5dae;
#[doc(hidden)]
pub use crate::natives::client::golf_trail_get_visual_control_point as N_0xa4664972a9b8f8ba;
pub use crate::natives::client::n_0xa468e0be12b12c70 as N_0xa468e0be12b12c70;
pub use crate::natives::client::n_0xa46b73faa3460ae1 as N_0xa46b73faa3460ae1;
#[doc(hidden)]
pub use crate::natives::client::golf_trail_get_max_height as N_0xa4819f5e23e2ffad;
pub use crate::natives::client::n_0xa4822f1cf23f4810 as N_0xa4822f1cf23f4810;
#[doc(hidden)]
pub use crate::natives::client::hud_weapon_wheel_get_selected_hash as N_0xa48931185f0536fe;
pub use crate::natives::client::n_0xa4a0065e39c9f25c as N_0xa4a0065e39c9f25c;
pub use crate::natives::client::n_0xa4a9a4c40e615885 as N_0xa4a9a4c40e615885;
#[doc(hidden)]
pub use crate::natives::client::hide_area_and_vehicle_name_this_frame as N_0xa4dede28b1814289;
pub use crate::natives::client::n_0xa51338e0dccd4065 as N_0xa51338e0dccd4065;
pub use crate::natives::client::n_0xa51b086b0b2c0f7a as N_0xa51b086b0b2c0f7a;
#[doc(hidden)]
pub use crate::natives::client::golf_trail_set_enabled as N_0xa51c4b86b71652ae;
pub use crate::natives::client::n_0xa52d5247a4227e14 as N_0xa52d5247a4227e14;
#[doc(hidden)]
pub use crate::natives::client::set_ped_audio_gender as N_0xa5342d390cda41d6;
#[doc(hidden)]
pub use crate::natives::client::spawnpoints_is_search_complete as N_0xa586fbeb32a53dbb;
#[doc(hidden)]
pub use crate::natives::client::stat_migrate_save as N_0xa5c80d8e768a9e66;
#[doc(hidden)]
pub use crate::natives::client::network_add_ped_to_synchronised_scene_with_ik as N_0xa5eafe473e45c442;
#[doc(hidden)]
pub use crate::natives::client::ugc_create_mission as N_0xa5efc3e847d60507;
#[doc(hidden)]
pub use crate::natives::client::set_audio_script_cleanup_time as N_0xa5f377b175a699c5;
#[doc(hidden)]
pub use crate::natives::client::spawnpoints_get_num_search_results as N_0xa635c11b8c44afc2;
#[doc(hidden)]
pub use crate::natives::client::set_cam_spline_node_velocity_scale as N_0xa6385deb180f319f;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_basket_end as N_0xa65568121df2ea26;
#[doc(hidden)]
pub use crate::natives::client::get_room_key_for_game_viewport as N_0xa6575914d2a0b450;
pub use crate::natives::client::n_0xa660faf550eb37e5 as N_0xa660faf550eb37e5;
#[doc(hidden)]
pub use crate::natives::client::begin_take_high_quality_photo as N_0xa67c35c56eb1bd9d;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_use_vehicle_health as N_0xa67f9c46d612b6f1;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_message_send_ugc_stat_update_event as N_0xa68d3d229f4f3b06;
#[doc(hidden)]
pub use crate::natives::client::network_has_ros_privilege as N_0xa699957e60d80214;
#[doc(hidden)]
pub use crate::natives::client::datafile_select_ugc_data as N_0xa69ac4ade82b57a4;
#[doc(hidden)]
pub use crate::natives::client::remove_stealth_kill as N_0xa6a12939f16d85be;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_roof_livery as N_0xa6d3a8750dc73270;
pub use crate::natives::client::n_0xa6eef01087181edd as N_0xa6eef01087181edd;
pub use crate::natives::client::n_0xa6f54bb2ffca35ea as N_0xa6f54bb2ffca35ea;
#[doc(hidden)]
pub use crate::natives::client::network_get_string_bank_balance as N_0xa6fa3979bed01b81;
pub use crate::natives::client::n_0xa6fceccf4721d679 as N_0xa6fceccf4721d679;
pub use crate::natives::client::n_0xa7092afe81944852 as N_0xa7092afe81944852;
#[doc(hidden)]
pub use crate::natives::client::get_wanted_level_parole_duration as N_0xa72200f51875fea4;
#[doc(hidden)]
pub use crate::natives::client::get_max_num_network_pickups as N_0xa72835064dd63e4c;
#[doc(hidden)]
pub use crate::natives::client::register_int64_to_save as N_0xa735353c77334ea0;
#[doc(hidden)]
pub use crate::natives::client::network_session_block_join_requests as N_0xa73667484d7037c3;
pub use crate::natives::client::n_0xa736cf7fb7c5bff4 as N_0xa736cf7fb7c5bff4;
#[doc(hidden)]
pub use crate::natives::client::unload_cloud_hat as N_0xa74802fb8d0b7814;
#[doc(hidden)]
pub use crate::natives::client::network_spent_vehicle_export_mods as N_0xa75ccf58a60a5fd1;
#[doc(hidden)]
pub use crate::natives::client::facebook_do_unk_check as N_0xa75e2b6733da5142;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_club_management_participation as N_0xa75eac69f59e96e7;
pub use crate::natives::client::n_0xa761d4ac6115623d as N_0xa761d4ac6115623d;
#[doc(hidden)]
pub use crate::natives::client::override_lodscale_this_frame as N_0xa76359fc80b2438e;
#[doc(hidden)]
pub use crate::natives::client::sc_gamerdata_get_float as N_0xa770c8eec6fb2ac5;
pub use crate::natives::client::n_0xa7862bc5ed1dfd7e as N_0xa7862bc5ed1dfd7e;
pub use crate::natives::client::n_0xa78b8fa58200da56 as N_0xa78b8fa58200da56;
#[doc(hidden)]
pub use crate::natives::client::seethrough_set_fade_start_distance as N_0xa78de25577300ba1;
#[doc(hidden)]
pub use crate::natives::client::water_override_set_shorewavemaxamplitude as N_0xa7a1127490312c36;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_category as N_0xa7bab11e7c9c6c5a;
#[doc(hidden)]
pub use crate::natives::client::set_relationship_to_player as N_0xa7c511fa1c5bda38;
pub use crate::natives::client::n_0xa7dcdf4ded40a8f4 as N_0xa7dcdf4ded40a8f4;
#[doc(hidden)]
pub use crate::natives::client::network_override_coords_and_heading as N_0xa7e30de9272b6d49;
#[doc(hidden)]
pub use crate::natives::client::get_task_move_network_signal_bool as N_0xa7ffba498e4aaf67;
#[doc(hidden)]
pub use crate::natives::client::set_can_climb_on_entity as N_0xa80ae305e0a3044f;
#[doc(hidden)]
pub use crate::natives::client::water_override_fade_in as N_0xa8434f1dff41d6e7;
pub use crate::natives::client::n_0xa85a21582451e951 as N_0xa85a21582451e951;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_override_button_text as N_0xa86911979638106f;
pub use crate::natives::client::n_0xa8733668d1047b51 as N_0xa8733668d1047b51;
#[doc(hidden)]
pub use crate::natives::client::set_network_id_always_exists_for_player as N_0xa8a024587329f36a;
#[doc(hidden)]
pub use crate::natives::client::block_speech_context_group as N_0xa8a7d434afb4b97b;
pub use crate::natives::client::n_0xa8acb6459542a8c8 as N_0xa8acb6459542a8c8;
#[doc(hidden)]
pub use crate::natives::client::set_blip_squared_rotation as N_0xa8b6afdac320ac87;
#[doc(hidden)]
pub use crate::natives::client::thefeed_flush_queue as N_0xa8fdb297a8d25fba;
#[doc(hidden)]
pub use crate::natives::client::add_point_to_gps_multi_route as N_0xa905192a6781c41b;
#[doc(hidden)]
pub use crate::natives::client::n_0x8881c98a31117998 as N_0xa90e7227a9303fa9;
#[doc(hidden)]
pub use crate::natives::client::network_clear_character_wallet as N_0xa921ded15fdf28f5;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_is_verified as N_0xa9240a96c74cca13;
pub use crate::natives::client::n_0xa943fd1722e11efd as N_0xa943fd1722e11efd;
pub use crate::natives::client::n_0xa95cfb4e02390842 as N_0xa95cfb4e02390842;
pub use crate::natives::client::n_0xa95f667a755725da as N_0xa95f667a755725da;
#[doc(hidden)]
pub use crate::natives::client::enable_exterior_cull_model_this_frame as N_0xa97f257d0151a6ab;
pub use crate::natives::client::n_0xa9b61a329bfdcbea as N_0xa9b61a329bfdcbea;
#[doc(hidden)]
pub use crate::natives::client::thefeed_is_paused as N_0xa9cbfd40b3fa3010;
#[doc(hidden)]
pub use crate::natives::client::get_shop_ped_outfit_prop_variant as N_0xa9f9c2e0fde11cbb;
pub use crate::natives::client::n_0xaa059c615de9dd03 as N_0xaa059c615de9dd03;
#[doc(hidden)]
pub use crate::natives::client::get_variation_chosen_for_scripted_line as N_0xaa19f5572c38b564;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_award as N_0xaa295b6f28bd587d;
#[doc(hidden)]
pub use crate::natives::client::clear_vehicle_phone_explosive_device as N_0xaa3f739abddcf21f;
pub use crate::natives::client::n_0xaa525dff66bb82f5 as N_0xaa525dff66bb82f5;
pub use crate::natives::client::n_0xaa5fafcd2c5f5e47 as N_0xaa5fafcd2c5f5e47;
pub use crate::natives::client::n_0xaa653ae61924b0a0 as N_0xaa653ae61924b0a0;
#[doc(hidden)]
pub use crate::natives::client::network_access_tunable_bool as N_0xaa6a47a573abb75a;
#[doc(hidden)]
pub use crate::natives::client::set_launch_control_enabled as N_0xaa6a6098851c396f;
pub use crate::natives::client::n_0xaa76052dda9bfc3e as N_0xaa76052dda9bfc3e;
#[doc(hidden)]
pub use crate::natives::client::set_network_cutscene_entities as N_0xaaa553e7dd28a457;
pub use crate::natives::client::n_0xaaa6a3698a69e048 as N_0xaaa6a3698a69e048;
#[doc(hidden)]
pub use crate::natives::client::switch_to_multi_firstpart as N_0xaab3200ed59016bc;
pub use crate::natives::client::n_0xaabd62873ffb1a33 as N_0xaabd62873ffb1a33;
pub use crate::natives::client::n_0xaae9be70ec7c69ab as N_0xaae9be70ec7c69ab;
pub use crate::natives::client::n_0xab04325045427aae as N_0xab04325045427aae;
pub use crate::natives::client::n_0xab13a5565480b6d9 as N_0xab13a5565480b6d9;
pub use crate::natives::client::n_0xab31ef4de6800ce9 as N_0xab31ef4de6800ce9;
#[doc(hidden)]
pub use crate::natives::client::network_can_spend_money as N_0xab3caa6b422164da;
#[doc(hidden)]
pub use crate::natives::client::begin_scaleform_movie_method_on_frontend as N_0xab58c27c2e6123c6;
#[doc(hidden)]
pub use crate::natives::client::stop_ped_speaking_synced as N_0xab6781a5f3101470;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_busyspinner_on as N_0xaba17d7ce615adbf;
#[doc(hidden)]
pub use crate::natives::client::get_power_saving_mode_duration as N_0xabb2fa71c83a1b72;
#[doc(hidden)]
pub use crate::natives::client::network_session_voice_connect_to_player as N_0xabd5e88b8a2d3db2;
#[doc(hidden)]
pub use crate::natives::client::network_spent_buy_truck as N_0xac272c0ae01b4bd8;
pub use crate::natives::client::n_0xac2890471901861c as N_0xac2890471901861c;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_default_horn_ignore_mods as N_0xacb5dcca1ec76840;
#[doc(hidden)]
pub use crate::natives::client::new_load_scene_start_sphere as N_0xaccfb4acf53551b0;
#[doc(hidden)]
pub use crate::natives::client::set_last_driven_vehicle as N_0xacfb2463cc22bed2;
pub use crate::natives::client::n_0xad27d957598e49e9 as N_0xad27d957598e49e9;
#[doc(hidden)]
pub use crate::natives::client::set_plane_turbulence_multiplier as N_0xad2d28a1afdff131;
#[doc(hidden)]
pub use crate::natives::client::allow_player_switch_descent as N_0xad5fdf34b81bfe79;
#[doc(hidden)]
pub use crate::natives::client::datafile_watch_request_id as N_0xad6875bbc0fc899c;
pub use crate::natives::client::n_0xad73ce5a09e42d12 as N_0xad73ce5a09e42d12;
pub use crate::natives::client::n_0xadb57e5b663cca8b as N_0xadb57e5b663cca8b;
pub use crate::natives::client::n_0xadd6627c4d325458 as N_0xadd6627c4d325458;
#[doc(hidden)]
pub use crate::natives::client::playstats_race_to_point_mission_done as N_0xaddd1c754e2e2914;
#[doc(hidden)]
pub use crate::natives::client::thefeed_auto_post_gametips_off as N_0xaded7f5748acafe6;
pub use crate::natives::client::n_0xadf084fb8f075d06 as N_0xadf084fb8f075d06;
pub use crate::natives::client::n_0xae3fee8709b39dcb as N_0xae3fee8709b39dcb;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_unparsed_scaleform_string as N_0xae4e8157d9ecf087;
pub use crate::natives::client::n_0xae51bc858f32ba66 as N_0xae51bc858f32ba66;
pub use crate::natives::client::n_0xaeab987727c5a8a4 as N_0xaeab987727c5a8a4;
pub use crate::natives::client::n_0xaedf1bc1c133d6e3 as N_0xaedf1bc1c133d6e3;
#[doc(hidden)]
pub use crate::natives::client::network_have_communication_privileges as N_0xaeef48cdf5b6ce7c;
#[doc(hidden)]
pub use crate::natives::client::are_heli_stub_wings_deployed as N_0xaef12960fa943792;
#[doc(hidden)]
pub use crate::natives::client::detach_entity_from_cargobob as N_0xaf03011701811146;
#[doc(hidden)]
pub use crate::natives::client::set_mapdatacullbox_enabled as N_0xaf12610c644a35c9;
pub use crate::natives::client::n_0xaf348afcb575a441 as N_0xaf348afcb575a441;
#[doc(hidden)]
pub use crate::natives::client::is_warning_message_ready_for_control as N_0xaf42195a42c63bba;
#[doc(hidden)]
pub use crate::natives::client::network_can_access_multiplayer as N_0xaf50da1a3f8b1ba4;
pub use crate::natives::client::n_0xaf60e6a2936f982a as N_0xaf60e6a2936f982a;
#[doc(hidden)]
pub use crate::natives::client::network_override_transition_chat as N_0xaf66059a131aa269;
#[doc(hidden)]
pub use crate::natives::client::disable_rockstar_editor_camera_changes as N_0xaf66dcee6609b148;
#[doc(hidden)]
pub use crate::natives::client::is_minimap_rendering as N_0xaf754f20eb5cd51a;
#[doc(hidden)]
pub use crate::natives::client::playstats_crate_created as N_0xafc7e5e075a96f46;
pub use crate::natives::client::n_0xafc976fd0580c7b3 as N_0xafc976fd0580c7b3;
#[doc(hidden)]
pub use crate::natives::client::network_pay_utility_bill as N_0xafe08b35ec0c9eae;
pub use crate::natives::client::n_0xafe24e4d29249e4a as N_0xafe24e4d29249e4a;
#[doc(hidden)]
pub use crate::natives::client::drop_ambient_prop as N_0xaff4710e2a0a6c12;
pub use crate::natives::client::n_0xaff47709f1d5dcce as N_0xaff47709f1d5dcce;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_force_afterburner as N_0xb055a34527cb8fd7;
#[doc(hidden)]
pub use crate::natives::client::network_has_entity_been_registered_with_this_thread as N_0xb07d3185e11657a5;
#[doc(hidden)]
pub use crate::natives::client::set_disable_superdummy_mode as N_0xb088e9a47ae6edd5;
#[doc(hidden)]
pub use crate::natives::client::set_incident_requested_units as N_0xb08b85d860e7ba3c;
#[doc(hidden)]
pub use crate::natives::client::set_floating_help_text_to_entity as N_0xb094bc1db4018240;
#[doc(hidden)]
pub use crate::natives::client::is_ped_exclusive_driver_of_vehicle as N_0xb09d25e77c33eb3f;
#[doc(hidden)]
pub use crate::natives::client::set_task_move_network_signal_bool as N_0xb0a6cfd2c69c1088;
#[doc(hidden)]
pub use crate::natives::client::is_boat_anchored as N_0xb0ad1238a709b1a2;
#[doc(hidden)]
pub use crate::natives::client::loadingscreen_set_load_freemode as N_0xb0c56bd3d808d863;
#[doc(hidden)]
pub use crate::natives::client::cascade_shadows_set_shadow_sample_type as N_0xb11d94bc55f41932;
#[doc(hidden)]
pub use crate::natives::client::remove_current_rise as N_0xb1252e3e59a82aaf;
#[doc(hidden)]
pub use crate::natives::client::remove_pop_multiplier_area as N_0xb129e447a2eda4bf;
pub use crate::natives::client::n_0xb1381b97f70c7b30 as N_0xb1381b97f70c7b30;
#[doc(hidden)]
pub use crate::natives::client::set_ped_has_ai_blip_with_color as N_0xb13dcb4c6faad238;
pub use crate::natives::client::n_0xb13e88e655e5a3bc as N_0xb13e88e655e5a3bc;
#[doc(hidden)]
pub use crate::natives::client::lock_loading_screen_buttons as N_0xb1577667c3708f9b;
pub use crate::natives::client::n_0xb17bc6453f6cf5ac as N_0xb17bc6453f6cf5ac;
pub use crate::natives::client::n_0xb1b6216ca2e7b55e as N_0xb1b6216ca2e7b55e;
#[doc(hidden)]
pub use crate::natives::client::golf_trail_set_fixed_control_point as N_0xb1bb03742917a5d6;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_crate_drop as N_0xb1cc1b9ec3007a2a;
pub use crate::natives::client::n_0xb1d2bb1e1631f5b1 as N_0xb1d2bb1e1631f5b1;
#[doc(hidden)]
pub use crate::natives::client::set_enable_arena_prop_physics_on_ped as N_0xb20834a7dd3d8896;
#[doc(hidden)]
pub use crate::natives::client::is_damage_tracker_active_on_player as N_0xb2092a1eaa7fd45f;
#[doc(hidden)]
pub use crate::natives::client::set_special_ability as N_0xb214d570ead7f81a;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_is_session_valid as N_0xb24f0944da203d9e;
#[doc(hidden)]
pub use crate::natives::client::set_deploy_heli_stub_wings as N_0xb251e0b33e58b424;
#[doc(hidden)]
pub use crate::natives::client::allow_ambient_vehicles_to_avoid_adverse_conditions as N_0xb264c4d2f2b0a78b;
pub use crate::natives::client::n_0xb26f670685631727 as N_0xb26f670685631727;
pub use crate::natives::client::n_0xb282749d5e028163 as N_0xb282749d5e028163;
#[doc(hidden)]
pub use crate::natives::client::set_force_low_lod_anchor_mode as N_0xb28b1fe5bfadd7f5;
#[doc(hidden)]
pub use crate::natives::client::busyspinner_is_displaying as N_0xb2a592b04648a9cb;
#[doc(hidden)]
pub use crate::natives::client::spawnpoints_start_search_in_angled_area as N_0xb2aff10216defa2f;
#[doc(hidden)]
pub use crate::natives::client::get_last_driven_vehicle as N_0xb2d06faede65b577;
pub use crate::natives::client::n_0xb2d0bde54f0e8e5a as N_0xb2d0bde54f0e8e5a;
pub use crate::natives::client::n_0xb2e0c0d6922d31f2 as N_0xb2e0c0d6922d31f2;
pub use crate::natives::client::n_0xb2ebe8cbc58b90e9 as N_0xb2ebe8cbc58b90e9;
pub use crate::natives::client::n_0xb309ebea797e001f as N_0xb309ebea797e001f;
#[doc(hidden)]
pub use crate::natives::client::get_entity_bone_count as N_0xb328dcc3a3aa401b;
pub use crate::natives::client::n_0xb3352e018d6f89df as N_0xb3352e018d6f89df;
#[doc(hidden)]
pub use crate::natives::client::get_base_element_metadata as N_0xb335f761606db47c;
pub use crate::natives::client::n_0xb37e4e6a2388ca7b as N_0xb37e4e6a2388ca7b;
pub use crate::natives::client::n_0xb3c641f3630bf6da as N_0xb3c641f3630bf6da;
#[doc(hidden)]
pub use crate::natives::client::clear_tactical_analysis_points as N_0xb3cd58cca6cda852;
pub use crate::natives::client::n_0xb3da2606774a8e2d as N_0xb3da2606774a8e2d;
#[doc(hidden)]
pub use crate::natives::client::water_override_set_oceanwavemaxamplitude as N_0xb3e6360dde733e82;
#[doc(hidden)]
pub use crate::natives::client::get_weapon_object_livery_color as N_0xb3ea4feabf41464b;
#[doc(hidden)]
pub use crate::natives::client::get_pickup_generation_range_multiplier as N_0xb3eca65c7317f174;
#[doc(hidden)]
pub use crate::natives::client::network_clan_any_download_membership_pending as N_0xb3f64a6a91432477;
#[doc(hidden)]
pub use crate::natives::client::network_spent_autoshop_property_utility_fee as N_0xb40f96d6d252839b;
#[doc(hidden)]
pub use crate::natives::client::get_commerce_item_name as N_0xb4271092ca7edf48;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_mod_color_1_name as N_0xb45085b721efd38c;
pub use crate::natives::client::n_0xb45eff719d8427a6 as N_0xb45eff719d8427a6;
#[doc(hidden)]
pub use crate::natives::client::set_profile_setting_prologue_complete as N_0xb475f27c6a994d65;
#[doc(hidden)]
pub use crate::natives::client::set_can_ped_equip_weapon as N_0xb4771b9aaf4e68e4;
#[doc(hidden)]
pub use crate::natives::client::get_rayfire_map_object as N_0xb48fced898292e52;
#[doc(hidden)]
pub use crate::natives::client::network_spent_pa_service_dancer as N_0xb49eca122467d05f;
#[doc(hidden)]
pub use crate::natives::client::network_session_change_slots as N_0xb4ab419e0d86acae;
#[doc(hidden)]
pub use crate::natives::client::remove_portal_settings_override as N_0xb4bbfd9cd8b3922b;
pub use crate::natives::client::n_0xb4c2ec463672474e as N_0xb4c2ec463672474e;
#[doc(hidden)]
pub use crate::natives::client::set_ped_shoot_ordnance_weapon as N_0xb4c8d77c80c0421e;
pub use crate::natives::client::n_0xb4deae67f35e2acd as N_0xb4deae67f35e2acd;
#[doc(hidden)]
pub use crate::natives::client::get_task_move_network_event as N_0xb4f47213df45a64c;
#[doc(hidden)]
pub use crate::natives::client::cancel_all_police_reports as N_0xb4f90faf7670b16f;
#[doc(hidden)]
pub use crate::natives::client::network_get_primary_clan_data_pending as N_0xb5074db804e28ce7;
#[doc(hidden)]
pub use crate::natives::client::clear_ped_scuba_gear_variation as N_0xb50eb4ccb29704ac;
pub use crate::natives::client::n_0xb51b9ab9ef81868c as N_0xb51b9ab9ef81868c;
pub use crate::natives::client::n_0xb542de8c3d1cb210 as N_0xb542de8c3d1cb210;
pub use crate::natives::client::n_0xb552929b85fc27ec as N_0xb552929b85fc27ec;
pub use crate::natives::client::n_0xb569f41f3e7e83a4 as N_0xb569f41f3e7e83a4;
#[doc(hidden)]
pub use crate::natives::client::can_request_assets_for_cutscene_entity as N_0xb56bbbcc2955d9cb;
#[doc(hidden)]
pub use crate::natives::client::network_can_view_gamer_user_content as N_0xb57a49545ba53ce7;
#[doc(hidden)]
pub use crate::natives::client::clear_reminder_message as N_0xb57d8dd645cfa2cf;
#[doc(hidden)]
pub use crate::natives::client::init_creator_budget as N_0xb5a4db34fe89b88a;
pub use crate::natives::client::n_0xb5b58e24868cb09e as N_0xb5b58e24868cb09e;
pub use crate::natives::client::n_0xb5b7742424bd4445 as N_0xb5b7742424bd4445;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_exclusive_driver_2 as N_0xb5c51b5502e85e83;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_siren_audio_on as N_0xb5cc40fbcb586380;
pub use crate::natives::client::n_0xb5d3453c98456528 as N_0xb5d3453c98456528;
pub use crate::natives::client::n_0xb606e6cc59664972 as N_0xb606e6cc59664972;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_versus_tu as N_0xb6871b0555b02996;
pub use crate::natives::client::n_0xb68cfaf83a02768d as N_0xb68cfaf83a02768d;
#[doc(hidden)]
pub use crate::natives::client::thefeed_sps_extend_widescreen_off as N_0xb695e2cd0a2da9ee;
#[doc(hidden)]
pub use crate::natives::client::door_system_set_open_ratio as N_0xb6e6fba95c7324ac;
#[doc(hidden)]
pub use crate::natives::client::playstats_copy_rank_into_new_slot as N_0xb7257ba2550ea10a;
pub use crate::natives::client::n_0xb743f735c03d7810 as N_0xb743f735c03d7810;
pub use crate::natives::client::n_0xb746d20b17f2a229 as N_0xb746d20b17f2a229;
#[doc(hidden)]
pub use crate::natives::client::spawnpoints_get_search_result_flags as N_0xb782f8238512bad5;
pub use crate::natives::client::n_0xb7b873520c84c118 as N_0xb7b873520c84c118;
pub use crate::natives::client::n_0xb7c6d80fb371659a as N_0xb7c6d80fb371659a;
#[doc(hidden)]
pub use crate::natives::client::network_update_player_scars as N_0xb7c7f6ad6424304b;
#[doc(hidden)]
pub use crate::natives::client::unpatch_decal_diffuse_map as N_0xb7ed70c49521a61d;
#[doc(hidden)]
pub use crate::natives::client::show_outline_indicator_on_blip as N_0xb81656bc81fe24d1;
#[doc(hidden)]
pub use crate::natives::client::enable_stunt_jump_audio as N_0xb81cf134aeb56ffb;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_tuner_award as N_0xb846f547d3792df6;
#[doc(hidden)]
pub use crate::natives::client::add_tactical_analysis_point as N_0xb8721407ee9c3ff6;
pub use crate::natives::client::n_0xb885852c39cc265d as N_0xb885852c39cc265d;
#[doc(hidden)]
pub use crate::natives::client::set_task_vehicle_goto_plane_min_height_above_terrain as N_0xb893215d8d4c015b;
#[doc(hidden)]
pub use crate::natives::client::is_ped_sheltered as N_0xb8b52e498014f5b0;
#[doc(hidden)]
pub use crate::natives::client::water_override_set_shorewaveamplitude as N_0xb8f87ead7533b176;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_keep_engine_on_when_abandoned as N_0xb8fbc8b1330ca9b4;
pub use crate::natives::client::n_0xb9351a07a0d458b1 as N_0xb9351a07a0d458b1;
#[doc(hidden)]
pub use crate::natives::client::begin_scaleform_movie_method_on_frontend_header as N_0xb9449845f73f5e9c;
#[doc(hidden)]
pub use crate::natives::client::is_ped_helmet_unk as N_0xb9496ce47546db2c;
pub use crate::natives::client::n_0xb9562064627ff9db as N_0xb9562064627ff9db;
#[doc(hidden)]
pub use crate::natives::client::set_deep_ocean_scaler as N_0xb96b00e976be977f;
#[doc(hidden)]
pub use crate::natives::client::water_override_set_rippledisturb as N_0xb9854dfde0d833d6;
#[doc(hidden)]
pub use crate::natives::client::reset_global_actionscript_flag as N_0xb99c4e4d9499df29;
#[doc(hidden)]
pub use crate::natives::client::set_help_message_text_style as N_0xb9c362babecddc7a;
pub use crate::natives::client::n_0xb9cf1f793a9f1bf1 as N_0xb9cf1f793a9f1bf1;
#[doc(hidden)]
pub use crate::natives::client::network_spent_from_bank as N_0xb9f7a469460e7a4a;
pub use crate::natives::client::n_0xba0127da25fd54c9 as N_0xba0127da25fd54c9;
pub use crate::natives::client::n_0xba3d194057c79a7b as N_0xba3d194057c79a7b;
#[doc(hidden)]
pub use crate::natives::client::set_hidof_override as N_0xba3d65906822bed5;
#[doc(hidden)]
pub use crate::natives::client::network_session_is_visible as N_0xba416d68c631496a;
pub use crate::natives::client::n_0xba4b8d83bdc75551 as N_0xba4b8d83bdc75551;
#[doc(hidden)]
pub use crate::natives::client::get_ngstat_bool_hash as N_0xba52ff538ed2bc71;
#[doc(hidden)]
pub use crate::natives::client::is_ped_defensive_area_active as N_0xba63d9fe45412247;
#[doc(hidden)]
pub use crate::natives::client::suppress_frontend_rendering_this_frame as N_0xba751764f0821256;
pub use crate::natives::client::n_0xba7f0b77d80a4eb7 as N_0xba7f0b77d80a4eb7;
#[doc(hidden)]
pub use crate::natives::client::register_pedheadshot_3 as N_0xba8805a1108a2515;
pub use crate::natives::client::n_0xba8d65c1c65702e5 as N_0xba8d65c1c65702e5;
#[doc(hidden)]
pub use crate::natives::client::get_is_boat_capsized as N_0xba91d045575699ad;
#[doc(hidden)]
pub use crate::natives::client::ugc_clear_query_results as N_0xba96394a0eecfa65;
pub use crate::natives::client::n_0xba9749cc94c1fd85 as N_0xba9749cc94c1fd85;
#[doc(hidden)]
pub use crate::natives::client::network_are_social_club_policies_current as N_0xba9775570db788cf;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_max_speed as N_0xbaa045b4e42f3c06;
pub use crate::natives::client::n_0xbaa2f0490e146be8 as N_0xbaa2f0490e146be8;
#[doc(hidden)]
pub use crate::natives::client::network_is_friend_index_online as N_0xbad8f2a42b844821;
#[doc(hidden)]
pub use crate::natives::client::thefeed_set_flush_animpostfx as N_0xbae4f9b97cd43b30;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_path as N_0xbaf6babf9e7ccc13;
#[doc(hidden)]
pub use crate::natives::client::get_extra_timecycle_modifier_index as N_0xbb0527ec6341496d;
pub use crate::natives::client::n_0xbb2333bb87ddd87f as N_0xbb2333bb87ddd87f;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_get_message_type_at_index as N_0xbb8ea16ecbc976c4;
pub use crate::natives::client::n_0xbb90e12cac1dab25 as N_0xbb90e12cac1dab25;
#[doc(hidden)]
pub use crate::natives::client::playstats_robbery_finale as N_0xbba55be9aaaabf44;
#[doc(hidden)]
pub use crate::natives::client::get_gps_blip_route_length as N_0xbbb45c3cf5c8aa85;
#[doc(hidden)]
pub use crate::natives::client::set_current_player_tcmodifier as N_0xbbf327ded94e4deb;
#[doc(hidden)]
pub use crate::natives::client::has_player_been_shot_by_cop as N_0xbc0753c9ca14b506;
pub use crate::natives::client::n_0xbc0ce682d4d05650 as N_0xbc0ce682d4d05650;
#[doc(hidden)]
pub use crate::natives::client::is_rockstar_message_ready_for_script as N_0xbc1cc91205ec8d6e;
#[doc(hidden)]
pub use crate::natives::client::network_hash_from_player_handle as N_0xbc1d768f2f5d6c05;
#[doc(hidden)]
pub use crate::natives::client::set_lights_cutoff_distance_tweak as N_0xbc3cca5844452b06;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_carclub_membership as N_0xbc6227792a188e2e;
pub use crate::natives::client::n_0xbc9490ca15aea8fb as N_0xbc9490ca15aea8fb;
#[doc(hidden)]
pub use crate::natives::client::is_streamvol_active as N_0xbc9823ab80a3dcac;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_tuner_finale as N_0xbcb266247193ac61;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_pickup_magnet_strength as N_0xbcbfcd9d1dac19e2;
#[doc(hidden)]
pub use crate::natives::client::set_create_weapon_object_light_source as N_0xbce595371a5fbaaf;
pub use crate::natives::client::n_0xbcedb009461da156 as N_0xbcedb009461da156;
#[doc(hidden)]
pub use crate::natives::client::set_first_person_cam_pitch_range as N_0xbcfc632db7673bf0;
#[doc(hidden)]
pub use crate::natives::client::set_player_weapon_defense_modifier_2 as N_0xbcfde9ede4cf27dc;
#[doc(hidden)]
pub use crate::natives::client::network_cache_local_player_head_blend_data as N_0xbd0be0bfc927eac1;
pub use crate::natives::client::n_0xbd0efb25cca8f97a as N_0xbd0efb25cca8f97a;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_busyspinner_on as N_0xbd12f8228410d9b4;
#[doc(hidden)]
pub use crate::natives::client::set_boat_is_sinking as N_0xbd32e46aa95c1dd2;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_catalog_item_exists as N_0xbd4d7eaf8a30f637;
pub use crate::natives::client::n_0xbd545d44cce70597 as N_0xbd545d44cce70597;
#[doc(hidden)]
pub use crate::natives::client::disable_switch_outro_fx as N_0xbd605b8e0e18b3bb;
pub use crate::natives::client::n_0xbdb6f89c729cf388 as N_0xbdb6f89c729cf388;
#[doc(hidden)]
pub use crate::natives::client::set_player_tcmodifier_transition as N_0xbdeb86f4d5809204;
pub use crate::natives::client::n_0xbe197eaa669238f4 as N_0xbe197eaa669238f4;
pub use crate::natives::client::n_0xbe3db208333d9844 as N_0xbe3db208333d9844;
#[doc(hidden)]
pub use crate::natives::client::network_session_activity_quickmatch as N_0xbe3e347a87aceb82;
#[doc(hidden)]
pub use crate::natives::client::transform_to_submarine as N_0xbe4c854ffdb6eebe;
#[doc(hidden)]
pub use crate::natives::client::playstats_spent_pi_custom_loadout as N_0xbe509b0a3693de8b;
pub use crate::natives::client::n_0xbe5c1255a1830ff5 as N_0xbe5c1255a1830ff5;
pub use crate::natives::client::n_0xbeb2d9a1d9a8f55a as N_0xbeb2d9a1d9a8f55a;
#[doc(hidden)]
pub use crate::natives::client::clear_tv_channel_playlist as N_0xbeb3d46bb7f043c0;
#[doc(hidden)]
pub use crate::natives::client::activate_damage_tracker_on_player as N_0xbec0816ff5acbcda;
pub use crate::natives::client::n_0xbed8ca5ff5e04113 as N_0xbed8ca5ff5e04113;
pub use crate::natives::client::n_0xbed9f5693f34ed17 as N_0xbed9f5693f34ed17;
#[doc(hidden)]
pub use crate::natives::client::datafile_is_save_pending as N_0xbedb96a7584aa8cf;
pub use crate::natives::client::n_0xbef34b1d9624d5dd as N_0xbef34b1d9624d5dd;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_name as N_0xbf09786a7fcab582;
pub use crate::natives::client::n_0xbf22e0f32968e967 as N_0xbf22e0f32968e967;
pub use crate::natives::client::n_0xbf371cd2b64212fd as N_0xbf371cd2b64212fd;
#[doc(hidden)]
pub use crate::natives::client::use_footstep_script_sweeteners as N_0xbf4dc1784be94dfa;
#[doc(hidden)]
pub use crate::natives::client::draw_hud_over_fade_this_frame as N_0xbf4f34a85ca2970c;
#[doc(hidden)]
pub use crate::natives::client::set_next_player_tcmodifier as N_0xbf59707b3e5ed531;
pub use crate::natives::client::n_0xbf72910d0f26f025 as N_0xbf72910d0f26f025;
#[doc(hidden)]
pub use crate::natives::client::set_handle_rockstar_message_via_script as N_0xbfa0a56a817c6c7d;
pub use crate::natives::client::n_0xbfafdb5faaa5c5ab as N_0xbfafdb5faaa5c5ab;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_model_max_braking_max_mods as N_0xbfba3ba79cff7ebf;
#[doc(hidden)]
pub use crate::natives::client::shoot_single_bullet_between_coords_ignore_entity_new as N_0xbfe5756e7407064a;
#[doc(hidden)]
pub use crate::natives::client::create_fake_mp_gamer_tag as N_0xbfefe3321a3f5015;
pub use crate::natives::client::n_0xbffe53ae7e67fcdc as N_0xbffe53ae7e67fcdc;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_root_content_id as N_0xc0173d6bff4e0348;
pub use crate::natives::client::n_0xc01d2470f22cde5a as N_0xc01d2470f22cde5a;
#[doc(hidden)]
pub use crate::natives::client::network_is_door_networked as N_0xc01e93fac20c3346;
pub use crate::natives::client::n_0xc03fab2c2f92289b as N_0xc03fab2c2f92289b;
pub use crate::natives::client::n_0xc0416b061f2b7e5e as N_0xc0416b061f2b7e5e;
#[doc(hidden)]
pub use crate::natives::client::get_dlc_vehicle_mod_lock_hash as N_0xc098810437312fff;
#[doc(hidden)]
pub use crate::natives::client::network_is_local_talking as N_0xc0d2af00bcc234ca;
pub use crate::natives::client::n_0xc0e0d686ddfc6eae as N_0xc0e0d686ddfc6eae;
pub use crate::natives::client::n_0xc0ed6438e6d39ba8 as N_0xc0ed6438e6d39ba8;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_upgrade_autoshop_location as N_0xc10322a8d3e061ee;
#[doc(hidden)]
pub use crate::natives::client::network_send_presence_transition_invite as N_0xc116ff9b4d488291;
pub use crate::natives::client::n_0xc13c38e47ea5df31 as N_0xc13c38e47ea5df31;
pub use crate::natives::client::n_0xc141b8917e0017ec as N_0xc141b8917e0017ec;
#[doc(hidden)]
pub use crate::natives::client::network_ugc_nav as N_0xc1447451ddb512f0;
pub use crate::natives::client::n_0xc14bd9f5337219b2 as N_0xc14bd9f5337219b2;
#[doc(hidden)]
pub use crate::natives::client::is_door_registered_with_system as N_0xc153c43ea202c8c1;
#[doc(hidden)]
pub use crate::natives::client::enable_stall_warning_sounds as N_0xc15907d667f7cfb2;
#[doc(hidden)]
pub use crate::natives::client::get_shop_ped_apparel_variant_component_count as N_0xc17ad0e5752becda;
pub use crate::natives::client::n_0xc1805d05e6d4fe10 as N_0xc1805d05e6d4fe10;
#[doc(hidden)]
pub use crate::natives::client::network_spent_import_export_repair as N_0xc1952f3773ba18fe;
#[doc(hidden)]
pub use crate::natives::client::network_session_validate_join as N_0xc19f6c8e7865a6ff;
pub use crate::natives::client::n_0xc1e963c58664b556 as N_0xc1e963c58664b556;
#[doc(hidden)]
pub use crate::natives::client::set_ped_heatscale_override as N_0xc1f6ebf9a3d55538;
#[doc(hidden)]
pub use crate::natives::client::get_boat_boom_position_ratio_2 as N_0xc1f981a6f74f0c23;
#[doc(hidden)]
pub use crate::natives::client::set_player_switch_outro as N_0xc208b673ce446b61;
#[doc(hidden)]
pub use crate::natives::client::network_has_ros_privilege_end_date as N_0xc22912b1d85f26b1;
#[doc(hidden)]
pub use crate::natives::client::request_cutscene_with_playback_list as N_0xc23de0e91c30b58c;
#[doc(hidden)]
pub use crate::natives::client::set_hydraulic_wheel_state_transition as N_0xc24075310a8b9cd1;
#[doc(hidden)]
pub use crate::natives::client::is_animal_vocalization_playing as N_0xc265df9fb44a9fbd;
#[doc(hidden)]
pub use crate::natives::client::set_achievement_progress as N_0xc2afffdabbdc2c5c;
#[doc(hidden)]
pub use crate::natives::client::network_clear_property_id as N_0xc2b82527ca77053e;
pub use crate::natives::client::n_0xc2c97ea97711d1ae as N_0xc2c97ea97711d1ae;
#[doc(hidden)]
pub use crate::natives::client::set_multiplayer_wallet_cash as N_0xc2d15bef167e27bc;
pub use crate::natives::client::n_0xc2d2ad9eaae265b8 as N_0xc2d2ad9eaae265b8;
#[doc(hidden)]
pub use crate::natives::client::animated_shake_script_global as N_0xc2eae3fb8cdbed31;
pub use crate::natives::client::n_0xc2ee020f5fb4db53 as N_0xc2ee020f5fb4db53;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_transfer_wallet_to_bank as N_0xc2f7fe5309181c7d;
pub use crate::natives::client::n_0xc30bdaee47256c13 as N_0xc30bdaee47256c13;
pub use crate::natives::client::n_0xc32ea7a2f6ca7557 as N_0xc32ea7a2f6ca7557;
pub use crate::natives::client::n_0xc3376f42b1faccc6 as N_0xc3376f42b1faccc6;
pub use crate::natives::client::n_0xc34bc448da29f5e9 as N_0xc34bc448da29f5e9;
pub use crate::natives::client::n_0xc35a6d07c93802b2 as N_0xc35a6d07c93802b2;
pub use crate::natives::client::n_0xc361aa040d6637a8 as N_0xc361aa040d6637a8;
#[doc(hidden)]
pub use crate::natives::client::set_cam_dof_max_near_in_focus_distance as N_0xc3654a441402562d;
#[doc(hidden)]
pub use crate::natives::client::set_player_health_recharge_limit as N_0xc388a0f065f5bc34;
#[doc(hidden)]
pub use crate::natives::client::leaderboards2_read_rank_prediction as N_0xc38dc1e90d22547c;
#[doc(hidden)]
pub use crate::natives::client::start_recording as N_0xc3ac2fff9612ac81;
#[doc(hidden)]
pub use crate::natives::client::network_transition_track as N_0xc3bfed92026a2aad;
#[doc(hidden)]
pub use crate::natives::client::water_override_fade_out as N_0xc3c221addde31a11;
#[doc(hidden)]
pub use crate::natives::client::network_send_invite_via_presence as N_0xc3c7a6afdb244624;
#[doc(hidden)]
pub use crate::natives::client::water_override_set_shorewaveminamplitude as N_0xc3ead29ab273ece8;
#[doc(hidden)]
pub use crate::natives::client::is_social_club_active as N_0xc406be343fc4b9af;
#[doc(hidden)]
pub use crate::natives::client::set_blip_display_indicator_on_blip as N_0xc4278f70131baa6d;
pub use crate::natives::client::n_0xc42dd763159f3461 as N_0xc42dd763159f3461;
pub use crate::natives::client::n_0xc434133d9ba52777 as N_0xc434133d9ba52777;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_use_player_light_settings as N_0xc45c27ef50f36adc;
pub use crate::natives::client::n_0xc4637a6d03c24cc3 as N_0xc4637a6d03c24cc3;
#[doc(hidden)]
pub use crate::natives::client::door_system_set_spring_removed as N_0xc485e07e4f0b7958;
pub use crate::natives::client::n_0xc4b3347bd68bd609 as N_0xc4b3347bd68bd609;
#[doc(hidden)]
pub use crate::natives::client::get_packed_tu_bool_stat_key as N_0xc4bb08ee7907471e;
#[doc(hidden)]
pub use crate::natives::client::sc_presence_attr_set_float as N_0xc4c4575f62534a24;
#[doc(hidden)]
pub use crate::natives::client::network_disable_leave_remote_ped_behind as N_0xc505036a35afd01b;
pub use crate::natives::client::n_0xc50ce861b55eab8b as N_0xc50ce861b55eab8b;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_fmbb_phonecall_mission as N_0xc5156361f26e2212;
#[doc(hidden)]
pub use crate::natives::client::water_override_set_strength as N_0xc54a08c85ae4d410;
#[doc(hidden)]
pub use crate::natives::client::datafile_flush_mission_header as N_0xc55854c7d7274882;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_create_content_id as N_0xc55a0b40ffb1ed23;
pub use crate::natives::client::n_0xc56fbf2f228e1dac as N_0xc56fbf2f228e1dac;
pub use crate::natives::client::n_0xc571d0e77d8bbc29 as N_0xc571d0e77d8bbc29;
pub use crate::natives::client::n_0xc594b315edf2d4af as N_0xc594b315edf2d4af;
pub use crate::natives::client::n_0xc5a35c73b68f3c49 as N_0xc5a35c73b68f3c49;
#[doc(hidden)]
pub use crate::natives::client::playstats_leave_job_chain as N_0xc5be134ec7ba96a0;
pub use crate::natives::client::n_0xc5c8f970d4edff71 as N_0xc5c8f970d4edff71;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_turret_unk as N_0xc60060eb0d8ac7b1;
pub use crate::natives::client::n_0xc6033d32241f6fb5 as N_0xc6033d32241f6fb5;
pub use crate::natives::client::n_0xc61b86c9f61eb404 as N_0xc61b86c9f61eb404;
#[doc(hidden)]
pub use crate::natives::client::set_script_gfx_draw_behind_pausemenu as N_0xc6372ecd45d73bcd;
#[doc(hidden)]
pub use crate::natives::client::get_next_audible_beat as N_0xc64a06d939f826f5;
#[doc(hidden)]
pub use crate::natives::client::cloud_delete_member_file as N_0xc64ded7ef0d2fe37;
#[doc(hidden)]
pub use crate::natives::client::preload_busyspinner as N_0xc65ab383cd91df98;
#[doc(hidden)]
pub use crate::natives::client::set_cam_dof_focus_distance_bias as N_0xc669eea5d031b7de;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_autoshop_income as N_0xc66d1cf99ed7fe25;
#[doc(hidden)]
pub use crate::natives::client::force_submarine_neurtal_buoyancy as N_0xc67db108a9ade3be;
pub use crate::natives::client::n_0xc67e2da1cbe759e2 as N_0xc67e2da1cbe759e2;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_being_halted as N_0xc69bb1d832a710ef;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_model_max_knots as N_0xc6ad107ddc9054cc;
#[doc(hidden)]
pub use crate::natives::client::loadingscreen_is_loading_freemode as N_0xc6dc823253fbb366;
pub use crate::natives::client::n_0xc6e0e2616a7576bb as N_0xc6e0e2616a7576bb;
pub use crate::natives::client::n_0xc6e74cf8c884c880 as N_0xc6e74cf8c884c880;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_messagetext_gxt_entry as N_0xc6f580e4c94926ac;
#[doc(hidden)]
pub use crate::natives::client::stat_save_migration_status_start as N_0xc70ddce56d0d3a99;
#[doc(hidden)]
pub use crate::natives::client::playstats_sell_contraband as N_0xc729991a9065376e;
#[doc(hidden)]
pub use crate::natives::client::ugc_query_by_content_ids as N_0xc7397a83f7a2a462;
#[doc(hidden)]
pub use crate::natives::client::network_try_access_tunable_bool_hash as N_0xc7420099936ce286;
#[doc(hidden)]
pub use crate::natives::client::network_get_entity_is_networked as N_0xc7827959479dcc78;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_set_busy_spinner as N_0xc78e239ac5b2ddb9;
#[doc(hidden)]
pub use crate::natives::client::clear_ped_cover_clipset_override as N_0xc79196dcb36f6121;
#[doc(hidden)]
pub use crate::natives::client::cleanup_async_install as N_0xc79ae21974b01fb2;
#[doc(hidden)]
pub use crate::natives::client::cloud_is_checking_availability as N_0xc7abac5de675ee3b;
#[doc(hidden)]
pub use crate::natives::client::get_max_num_network_objects as N_0xc7be335216b5ec7c;
#[doc(hidden)]
pub use crate::natives::client::stop_benchmark_recording as N_0xc7db36c24634f52b;
#[doc(hidden)]
pub use crate::natives::client::loadingscreen_set_is_loading_freemode as N_0xc7e7181c09f33b69;
pub use crate::natives::client::n_0xc7f29ca00f46350e as N_0xc7f29ca00f46350e;
#[doc(hidden)]
pub use crate::natives::client::stop_rendering_script_cams_using_catch_up as N_0xc819f3cbb62bf692;
pub use crate::natives::client::n_0xc830417d630a50f9 as N_0xc830417d630a50f9;
pub use crate::natives::client::n_0xc8391c309684595a as N_0xc8391c309684595a;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_premium_job as N_0xc8407624cef2354b;
#[doc(hidden)]
pub use crate::natives::client::ugc_create_content as N_0xc84527e235fca219;
pub use crate::natives::client::n_0xc847b43f369ac0b5 as N_0xc847b43f369ac0b5;
#[doc(hidden)]
pub use crate::natives::client::sc_gamerdata_get_int as N_0xc85a7127e7ad02aa;
pub use crate::natives::client::n_0xc87e740d9f3872cc as N_0xc87e740d9f3872cc;
#[doc(hidden)]
pub use crate::natives::client::network_action_follow_invite as N_0xc88156ebb786f8d5;
#[doc(hidden)]
pub use crate::natives::client::is_mobile_interference_active as N_0xc8b1b2425604cdd0;
pub use crate::natives::client::n_0xc8b5c4a79cc18b94 as N_0xc8b5c4a79cc18b94;
pub use crate::natives::client::n_0xc8e1071177a23be5 as N_0xc8e1071177a23be5;
#[doc(hidden)]
pub use crate::natives::client::init_synch_scene_audio_with_position as N_0xc8ede9bdbccba6d4;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_unlock_tu as N_0xc8f3aaf93d0600bf;
#[doc(hidden)]
pub use crate::natives::client::is_script_global_shaking as N_0xc912af078af19212;
#[doc(hidden)]
pub use crate::natives::client::set_fly_cam_coord_and_constrain as N_0xc91c6c55199308ca;
#[doc(hidden)]
pub use crate::natives::client::set_gameplay_hint_anim_offsety as N_0xc92717ef615b6704;
#[doc(hidden)]
pub use crate::natives::client::set_tyre_traction_loss_multiplier as N_0xc970d0e0fc31d768;
#[doc(hidden)]
pub use crate::natives::client::leaderboards2_write_data_for_event_type as N_0xc980e62e33df1d5c;
#[doc(hidden)]
pub use crate::natives::client::special_ability_charge_on_mission_failed as N_0xc9a763d8fe87436a;
#[doc(hidden)]
pub use crate::natives::client::fade_up_ped_light as N_0xc9b18b4619f48f7b;
#[doc(hidden)]
pub use crate::natives::client::network_force_local_use_of_synced_scene_camera as N_0xc9b43a33d09cada7;
pub use crate::natives::client::n_0xca465d9cc0d231ba as N_0xca465d9cc0d231ba;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_individual_door_lock_status as N_0xca4ac3eaae46ec7b;
pub use crate::natives::client::n_0xca4ae345a153d573 as N_0xca4ae345a153d573;
#[doc(hidden)]
pub use crate::natives::client::preload_vehicle_audio_bank as N_0xca4cea6ae0000a7e;
pub use crate::natives::client::n_0xca575c391fea25cc as N_0xca575c391fea25cc;
pub use crate::natives::client::n_0xca59ccae5d01e4ce as N_0xca59ccae5d01e4ce;
pub use crate::natives::client::n_0xca6b2f7ce32ab653 as N_0xca6b2f7ce32ab653;
#[doc(hidden)]
pub use crate::natives::client::display_onscreen_keyboard_with_longer_initial_string as N_0xca78cfa0366592fe;
#[doc(hidden)]
pub use crate::natives::client::get_commerce_product_price as N_0xca94551b50b4932c;
#[doc(hidden)]
pub use crate::natives::client::is_cinematic_idle_cam_rendering as N_0xca9d2aa3e326d720;
pub use crate::natives::client::n_0xcac57395b151135f as N_0xcac57395b151135f;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_uses_large_rear_ramp as N_0xcac66558b944da67;
#[doc(hidden)]
pub use crate::natives::client::play_deferred_sound_frontend as N_0xcada5a0d0702381e;
#[doc(hidden)]
pub use crate::natives::client::network_session_add_active_matchmaking_group as N_0xcae55f48d3d7875c;
#[doc(hidden)]
pub use crate::natives::client::playstats_hold_up_mission_done as N_0xcb00196b31c39eb1;
pub use crate::natives::client::n_0xcb0360efefb2580d as N_0xcb0360efefb2580d;
#[doc(hidden)]
pub use crate::natives::client::get_num_created_mission_peds as N_0xcb215c4b56a7fae7;
pub use crate::natives::client::n_0xcb645e85e97ea48b as N_0xcb645e85e97ea48b;
pub use crate::natives::client::n_0xcb82a0bf0e3e3265 as N_0xcb82a0bf0e3e3265;
#[doc(hidden)]
pub use crate::natives::client::set_force_step_type as N_0xcb968b53fc7f916d;
#[doc(hidden)]
pub use crate::natives::client::get_cargobob_hook_position as N_0xcbdb9b923cacc92d;
pub use crate::natives::client::n_0xcc25a4553dfbf9ea as N_0xcc25a4553dfbf9ea;
#[doc(hidden)]
pub use crate::natives::client::allow_pause_menu_when_dead_this_frame as N_0xcc3fdded67bcfc63;
#[doc(hidden)]
pub use crate::natives::client::does_relationship_group_exist as N_0xcc6e3b6bb69501f1;
pub use crate::natives::client::n_0xcc6e963682533882 as N_0xcc6e963682533882;
#[doc(hidden)]
pub use crate::natives::client::set_head_blend_palette_color as N_0xcc9682b8951c5229;
#[doc(hidden)]
pub use crate::natives::client::network_has_view_gamer_user_content_result as N_0xcca4318e1ab03f1f;
pub use crate::natives::client::n_0xccd078c2665d2973 as N_0xccd078c2665d2973;
#[doc(hidden)]
pub use crate::natives::client::shutdown_creator_budget as N_0xcce26000e9a6fad7;
#[doc(hidden)]
pub use crate::natives::client::get_entity_collision_disabled as N_0xccf1e97befdae480;
pub use crate::natives::client::n_0xcd018c591f94cb43 as N_0xcd018c591f94cb43;
pub use crate::natives::client::n_0xcd0f5b5d932ae473 as N_0xcd0f5b5d932ae473;
pub use crate::natives::client::n_0xcd4d66b43b1dd28d as N_0xcd4d66b43b1dd28d;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_user_id as N_0xcd67ad041a394c9c;
#[doc(hidden)]
pub use crate::natives::client::network_use_logarithmic_blending_this_frame as N_0xcd71a4ecab22709e;
pub use crate::natives::client::n_0xcd74233600c4ea6b as N_0xcd74233600c4ea6b;
#[doc(hidden)]
pub use crate::natives::client::does_air_defense_zone_exist as N_0xcd79a550999d7d4f;
#[doc(hidden)]
pub use crate::natives::client::take_ownership_of_synchronized_scene as N_0xcd9cc7e200a52a6f;
#[doc(hidden)]
pub use crate::natives::client::network_earn_goon as N_0xcda1c62be2777802;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_horn_variation as N_0xcda42c4bb9bde779;
#[doc(hidden)]
pub use crate::natives::client::pause_menuception_the_kick as N_0xcdca26e80faecb8f;
#[doc(hidden)]
pub use crate::natives::client::stat_get_save_migration_consume_content_unlock_status as N_0xce5aa445aba8dee0;
#[doc(hidden)]
pub use crate::natives::client::add_blip_for_area as N_0xce5d0e5e315db238;
#[doc(hidden)]
pub use crate::natives::client::get_entity_bone_rotation as N_0xce6294a232d03786;
#[doc(hidden)]
pub use crate::natives::client::ordered_boss_vehicle as N_0xcea553e35c2246e1;
pub use crate::natives::client::n_0xcea7c8e1b48ff68c as N_0xcea7c8e1b48ff68c;
pub use crate::natives::client::n_0xced08cbe8ebb97c7 as N_0xced08cbe8ebb97c7;
pub use crate::natives::client::n_0xceda60a74219d064 as N_0xceda60a74219d064;
#[doc(hidden)]
pub use crate::natives::client::flag_player_context_in_tournament as N_0xcef214315d276fd1;
#[doc(hidden)]
pub use crate::natives::client::network_session_is_private as N_0xcef70aa5b3f89ba1;
#[doc(hidden)]
pub use crate::natives::client::network_get_num_presence_invites as N_0xcefa968912d0f78d;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_pickup_rope_damping_multiplier as N_0xcf1182f682f65307;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_wanted_level as N_0xcf228e2aa03099c3;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_get_catalog_state as N_0xcf38dafbb49ede5e;
#[doc(hidden)]
pub use crate::natives::client::network_get_total_num_players as N_0xcf61d4b4702ee9eb;
#[doc(hidden)]
pub use crate::natives::client::network_add_synchronised_scene_camera as N_0xcf8bd3b0bd6d42d7;
pub use crate::natives::client::n_0xcf9159024555488c as N_0xcf9159024555488c;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_updated_date as N_0xcfd115b373c0df63;
pub use crate::natives::client::n_0xcfd16f0db5a3535c as N_0xcfd16f0db5a3535c;
pub use crate::natives::client::n_0xcfd778e7904c255e as N_0xcfd778e7904c255e;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_objective as N_0xcfdbdf5ae59ba0f4;
pub use crate::natives::client::n_0xcfeb46dcd7d8d5eb as N_0xcfeb46dcd7d8d5eb;
#[doc(hidden)]
pub use crate::natives::client::network_block_join_queue_invites as N_0xcfeb8af24fc1d0bb;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_cam_near_clip as N_0xd0082607100d7193;
#[doc(hidden)]
pub use crate::natives::client::remove_cut_file as N_0xd00d76a7dfc9d852;
#[doc(hidden)]
pub use crate::natives::client::activate_audio_slowmo_mode as N_0xd01005d2ba2eb778;
#[doc(hidden)]
pub use crate::natives::client::request_task_move_network_state_transition as N_0xd01015c7316ae176;
pub use crate::natives::client::n_0xd05a3241b9a86f19 as N_0xd05a3241b9a86f19;
#[doc(hidden)]
pub use crate::natives::client::ugc_set_deleted as N_0xd05d1a6c74da3498;
#[doc(hidden)]
pub use crate::natives::client::are_bomb_bay_doors_open as N_0xd0917a423314bba8;
#[doc(hidden)]
pub use crate::natives::client::network_is_transition_visibility_locked as N_0xd0a484cb2f829fbe;
#[doc(hidden)]
pub use crate::natives::client::set_gps_disabled_zone_at_index as N_0xd0bc1c6fb18ee154;
#[doc(hidden)]
pub use crate::natives::client::sc_licenseplate_set_plate_data as N_0xd0ee05fe193646ea;
pub use crate::natives::client::n_0xd10282b6e3751ba0 as N_0xd10282b6e3751ba0;
#[doc(hidden)]
pub use crate::natives::client::playstats_set_join_type as N_0xd1032e482629049e;
#[doc(hidden)]
pub use crate::natives::client::set_dispatch_spawn_location as N_0xd10f442036302d50;
#[doc(hidden)]
pub use crate::natives::client::network_is_this_script_marked as N_0xd1110739eeadb592;
#[doc(hidden)]
pub use crate::natives::client::clear_all_blip_routes as N_0xd12882d3ff82bf11;
#[doc(hidden)]
pub use crate::natives::client::get_packed_tu_int_stat_key as N_0xd16c2ad6b8e32854;
#[doc(hidden)]
pub use crate::natives::client::is_ped_running_melee_task as N_0xd1871251f3b5acd7;
pub use crate::natives::client::n_0xd1942374085c8469 as N_0xd1942374085c8469;
pub use crate::natives::client::n_0xd1a1ee3b4fa8e760 as N_0xd1a1ee3b4fa8e760;
#[doc(hidden)]
pub use crate::natives::client::set_cam_spline_smoothing_style as N_0xd1b0f412f109ea5d;
pub use crate::natives::client::n_0xd1c55b110e4df534 as N_0xd1c55b110e4df534;
#[doc(hidden)]
pub use crate::natives::client::pass_keyboard_input_to_scaleform as N_0xd1c7cb175e012964;
pub use crate::natives::client::n_0xd1c9b92bdd3f151d as N_0xd1c9b92bdd3f151d;
#[doc(hidden)]
pub use crate::natives::client::network_spent_carclub_takeover as N_0xd1e46824e6fb92b5;
#[doc(hidden)]
pub use crate::natives::client::get_num_makeup_colors as N_0xd1f7ca1535d22818;
#[doc(hidden)]
pub use crate::natives::client::set_gameplay_hint_base_orbit_pitch_offset as N_0xd1f8363dfad03848;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_replay_icon as N_0xd202b92cbf1d816f;
pub use crate::natives::client::n_0xd2049635deb9c375 as N_0xd2049635deb9c375;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_criminal_mastermind_bonus as N_0xd20d79671a598594;
#[doc(hidden)]
pub use crate::natives::client::animpostfx_stop_and_do_unk as N_0xd2209be128b5418c;
#[doc(hidden)]
pub use crate::natives::client::remove_vehicle_crew_emblem as N_0xd2300034310557e4;
#[doc(hidden)]
pub use crate::natives::client::set_incident_unk as N_0xd261ba3e7e998072;
pub use crate::natives::client::n_0xd29334ed1a256dbf as N_0xd29334ed1a256dbf;
#[doc(hidden)]
pub use crate::natives::client::cascade_shadows_set_cascade_bounds as N_0xd2936cab8b58fcbd;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_disable_player_health_sync as N_0xd29ec58c2f6b5014;
#[doc(hidden)]
pub use crate::natives::client::set_auto_give_scuba_gear_when_exit_vehicle as N_0xd2b315b6689d537d;
#[doc(hidden)]
pub use crate::natives::client::close_social_club_menu as N_0xd2b32be3fc1626c6;
#[doc(hidden)]
pub use crate::natives::client::override_player_ground_material as N_0xd2cc78cd3d0b50f9;
#[doc(hidden)]
pub use crate::natives::client::reset_vehicle_startup_rev_sound as N_0xd2dccd8e16e20997;
#[doc(hidden)]
pub use crate::natives::client::sc_licenseplate_get_isvalid_is_pending as N_0xd302e99edf0449cf;
#[doc(hidden)]
pub use crate::natives::client::set_ped_has_ai_blip as N_0xd30c50df888d58b5;
pub use crate::natives::client::n_0xd313de83394af134 as N_0xd313de83394af134;
pub use crate::natives::client::n_0xd3301660a57c9272 as N_0xd3301660a57c9272;
pub use crate::natives::client::n_0xd33daa36272177c4 as N_0xd33daa36272177c4;
#[doc(hidden)]
pub use crate::natives::client::network_get_num_body_trackers as N_0xd38c4a6d047c019d;
#[doc(hidden)]
pub use crate::natives::client::network_get_presence_invite_playlist_length as N_0xd39b3fff8ffdd5bf;
#[doc(hidden)]
pub use crate::natives::client::cascade_shadows_set_dynamic_depth_mode as N_0xd39d13c9febf0511;
#[doc(hidden)]
pub use crate::natives::client::ui3dscene_is_available as N_0xd3a10fc7fd8d98cd;
#[doc(hidden)]
pub use crate::natives::client::get_next_gps_disabled_zone_index as N_0xd3a6a0ef48823a8c;
#[doc(hidden)]
pub use crate::natives::client::should_use_metric_measurements as N_0xd3d15555431ab793;
pub use crate::natives::client::n_0xd3e51c0ab8c26eee as N_0xd3e51c0ab8c26eee;
#[doc(hidden)]
pub use crate::natives::client::get_shop_ped_apparel_variant_prop_count as N_0xd40aac51e8e4c663;
#[doc(hidden)]
pub use crate::natives::client::network_get_average_latency_for_player as N_0xd414be129bb81b32;
pub use crate::natives::client::n_0xd4196117af7bb974 as N_0xd4196117af7bb974;
#[doc(hidden)]
pub use crate::natives::client::busyspinner_is_on as N_0xd422fcc5f239a915;
pub use crate::natives::client::n_0xd4367d310f079db0 as N_0xd4367d310f079db0;
#[doc(hidden)]
pub use crate::natives::client::thefeed_sps_extend_widescreen_on as N_0xd4438c0564490e63;
#[doc(hidden)]
pub use crate::natives::client::enable_switch_pause_before_descent as N_0xd4793dff3af2abcd;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_transfer_bank_to_wallet as N_0xd47a2c1ba117471d;
#[doc(hidden)]
pub use crate::natives::client::get_closest_blip_of_type as N_0xd484bf71050ca1ee;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_alpha as N_0xd48fe545cd46f857;
pub use crate::natives::client::n_0xd4a7a435b3710d05 as N_0xd4a7a435b3710d05;
#[doc(hidden)]
pub use crate::natives::client::set_disable_random_trains_this_frame as N_0xd4b8e3d1917bc86b;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_is_mercenary as N_0xd4c4642cb7f50b5d;
#[doc(hidden)]
pub use crate::natives::client::ugc_is_getting as N_0xd53acdbef24a46e8;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_horn_sound_index as N_0xd53f3a29bce2580e;
pub use crate::natives::client::n_0xd558bec0bba7e8d2 as N_0xd558bec0bba7e8d2;
pub use crate::natives::client::n_0xd565f438137f0e10 as N_0xd565f438137f0e10;
#[doc(hidden)]
pub use crate::natives::client::freeze_microphone as N_0xd57aaae0e2214d11;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_bookmarked_content as N_0xd5a4b59980401588;
#[doc(hidden)]
pub use crate::natives::client::task_move_network_advanced_by_name as N_0xd5b35bea41919acb;
#[doc(hidden)]
pub use crate::natives::client::set_task_move_network_signal_float as N_0xd5bb4025ae449a4e;
#[doc(hidden)]
pub use crate::natives::client::network_spent_no_cops as N_0xd5bb406f4e04019f;
pub use crate::natives::client::n_0xd642319c54aadeb6 as N_0xd642319c54aadeb6;
#[doc(hidden)]
pub use crate::natives::client::get_pickup_hash_from_weapon as N_0xd6429a016084f1a5;
#[doc(hidden)]
pub use crate::natives::client::network_displaynames_from_handles_start as N_0xd66c9e72b3cc4982;
#[doc(hidden)]
pub use crate::natives::client::playstats_buy_contraband as N_0xd6781e42755531f7;
#[doc(hidden)]
pub use crate::natives::client::set_script_variable_hud_colour as N_0xd68a5ff8a3a89874;
#[doc(hidden)]
pub use crate::natives::client::set_ped_enveff_color_modulator as N_0xd69411aa0cebf9e9;
#[doc(hidden)]
pub use crate::natives::client::cell_cam_set_head_pitch as N_0xd6ade981781fca09;
pub use crate::natives::client::n_0xd6ca58b3b53a0f22 as N_0xd6ca58b3b53a0f22;
pub use crate::natives::client::n_0xd6d7478ca62b8d41 as N_0xd6d7478ca62b8d41;
#[doc(hidden)]
pub use crate::natives::client::preset_interior_ambient_cache as N_0xd7021272eb0a451e;
#[doc(hidden)]
pub use crate::natives::client::is_bonnet_cinematic_cam_rendering as N_0xd7360051c885628b;
#[doc(hidden)]
pub use crate::natives::client::place_object_on_ground_or_object_properly as N_0xd76eeef746057fd6;
#[doc(hidden)]
pub use crate::natives::client::set_stunt_jumps_can_trigger as N_0xd79185689f8fd5df;
pub use crate::natives::client::n_0xd7b6c73cad419bcf as N_0xd7b6c73cad419bcf;
#[doc(hidden)]
pub use crate::natives::client::set_pick_up_by_cargobob_disabled as N_0xd7b80e7c3befc396;
#[doc(hidden)]
pub use crate::natives::client::on_enter_sp as N_0xd7c10c4a637992c9;
#[doc(hidden)]
pub use crate::natives::client::network_is_clock_time_overridden as N_0xd7c95d322ff57522;
#[doc(hidden)]
pub use crate::natives::client::network_spent_ba_service as N_0xd7cccba28c4ecaf0;
#[doc(hidden)]
pub use crate::natives::client::seethrough_set_heatscale as N_0xd7d0b00177485411;
#[doc(hidden)]
pub use crate::natives::client::get_time_since_last_input as N_0xd7d22f5592aed8ba;
#[doc(hidden)]
pub use crate::natives::client::free_memory_for_high_quality_photo as N_0xd801cc02177fa3f1;
#[doc(hidden)]
pub use crate::natives::client::get_scaleform_movie_method_return_value_bool as N_0xd80a80346a45d761;
pub use crate::natives::client::n_0xd8122c407663b995 as N_0xd8122c407663b995;
#[doc(hidden)]
pub use crate::natives::client::get_variant_prop as N_0xd81b7f27bc773e66;
pub use crate::natives::client::n_0xd821056b9acf8052 as N_0xd821056b9acf8052;
#[doc(hidden)]
pub use crate::natives::client::switch_to_multi_secondpart as N_0xd8295af639fd9cb8;
#[doc(hidden)]
pub use crate::natives::client::clear_ragdoll_blocking_flags as N_0xd86d101fcfd00a4b;
#[doc(hidden)]
pub use crate::natives::client::set_pop_control_sphere_this_frame as N_0xd8c3be3ee94caf2d;
#[doc(hidden)]
pub use crate::natives::client::delete_waypoints_from_this_player as N_0xd8e694757bcea8e9;
#[doc(hidden)]
pub use crate::natives::client::set_disable_petrol_decals_igniting_this_frame as N_0xd9454b5752c857dc;
#[doc(hidden)]
pub use crate::natives::client::get_entity_can_be_damaged as N_0xd95cc5d2ab15a09f;
#[doc(hidden)]
pub use crate::natives::client::network_clear_clock_time_override as N_0xd972df67326f966e;
#[doc(hidden)]
pub use crate::natives::client::network_spent_wager as N_0xd99db210089617fe;
#[doc(hidden)]
pub use crate::natives::client::door_system_set_hold_open as N_0xd9b71952f78a2640;
#[doc(hidden)]
pub use crate::natives::client::is_player_switch_in_progress as N_0xd9d2cfff49fab35f;
pub use crate::natives::client::n_0xd9f692d349249528 as N_0xd9f692d349249528;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_message_push_gamer_to_event_recip_list as N_0xda024bdbd600f44a;
#[doc(hidden)]
pub use crate::natives::client::clear_garage_area as N_0xda05194260cdcdf9;
#[doc(hidden)]
pub use crate::natives::client::set_positioned_player_vehicle_radio_emitter_enabled as N_0xda07819e452ffe8f;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_flight_nozzle_position as N_0xda62027c8bdb326e;
#[doc(hidden)]
pub use crate::natives::client::is_any_air_defense_zone_inside_sphere as N_0xdab963831dbfd3f4;
#[doc(hidden)]
pub use crate::natives::client::set_has_content_unlocks_flags as N_0xdac073c7901f9e15;
#[doc(hidden)]
pub use crate::natives::client::script_thread_iterator_reset as N_0xdadfada5a20143a8;
pub use crate::natives::client::n_0xdaf80797fc534bec as N_0xdaf80797fc534bec;
pub use crate::natives::client::n_0xdaf87174be7454ff as N_0xdaf87174be7454ff;
pub use crate::natives::client::n_0xdb1ea9411c8911ec as N_0xdb1ea9411c8911ec;
#[doc(hidden)]
pub use crate::natives::client::start_gps_custom_route as N_0xdb34e8d56fc13b08;
pub use crate::natives::client::n_0xdb41d07a45a6d4b7 as N_0xdb41d07a45a6d4b7;
pub use crate::natives::client::n_0xdb663cc9ff3407a9 as N_0xdb663cc9ff3407a9;
#[doc(hidden)]
pub use crate::natives::client::get_rendered_character_height as N_0xdb88a37483346780;
pub use crate::natives::client::n_0xdb90c6cca48940f1 as N_0xdb90c6cca48940f1;
#[doc(hidden)]
pub use crate::natives::client::request_vehicle_dashboard_scaleform_movie as N_0xdba3c090e3d74690;
#[doc(hidden)]
pub use crate::natives::client::golf_trail_set_tessellation as N_0xdbaa5ec848ba2d46;
#[doc(hidden)]
pub use crate::natives::client::clear_vehicle_tasks as N_0xdbbc7a2432524127;
pub use crate::natives::client::n_0xdbc631f109350b8c as N_0xdbc631f109350b8c;
#[doc(hidden)]
pub use crate::natives::client::network_spent_pay_boss as N_0xdbc966a01c02bca7;
pub use crate::natives::client::n_0xdbf860cf1db8e599 as N_0xdbf860cf1db8e599;
#[doc(hidden)]
pub use crate::natives::client::enable_dispatch_service as N_0xdc0f817884cdd856;
#[doc(hidden)]
pub use crate::natives::client::network_get_vc_bank_wallet_balance_is_not_less_than as N_0xdc18531d7019a535;
#[doc(hidden)]
pub use crate::natives::client::force_render_in_game_ui as N_0xdc459cfa0cce245b;
#[doc(hidden)]
pub use crate::natives::client::facebook_set_create_character_complete as N_0xdc48473142545431;
#[doc(hidden)]
pub use crate::natives::client::get_maximum_number_of_cloud_photos as N_0xdc54a7af8b3a14ef;
#[doc(hidden)]
pub use crate::natives::client::rope_set_update_order as N_0xdc57a637a20006ed;
#[doc(hidden)]
pub use crate::natives::client::report_police_spotted_player as N_0xdc64d2c53493ed12;
#[doc(hidden)]
pub use crate::natives::client::set_wait_for_collisions_before_probe as N_0xdc6f8601faf2e893;
#[doc(hidden)]
pub use crate::natives::client::get_replay_stat_count as N_0xdc9274a7ef6b2867;
#[doc(hidden)]
pub use crate::natives::client::set_cinematic_news_channel_active_this_update as N_0xdc9da9e8789f5246;
pub use crate::natives::client::n_0xdcc07526b8ec45af as N_0xdcc07526b8ec45af;
#[doc(hidden)]
pub use crate::natives::client::is_ped_performing_melee_action as N_0xdcca191df9980fd7;
pub use crate::natives::client::n_0xdce97bdf8a0eabc8 as N_0xdce97bdf8a0eabc8;
#[doc(hidden)]
pub use crate::natives::client::show_crew_indicator_on_blip as N_0xdcfb5d4db8bf367e;
#[doc(hidden)]
pub use crate::natives::client::does_blip_have_gps_route as N_0xdd2238f57b977751;
pub use crate::natives::client::n_0xdd2620b7b9d16ff1 as N_0xdd2620b7b9d16ff1;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_activate_context as N_0xdd564bdd0472c936;
#[doc(hidden)]
pub use crate::natives::client::set_radio_retune_down as N_0xdd6bcf9e94425df9;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_replay_input as N_0xdd6cb2cce7c2735c;
pub use crate::natives::client::n_0xdd79df9f4d26e1c9 as N_0xdd79df9f4d26e1c9;
#[doc(hidden)]
pub use crate::natives::client::network_spent_upgrade_autoshop as N_0xdd829aa198fdc46c;
#[doc(hidden)]
pub use crate::natives::client::deactivate_audio_slowmo_mode as N_0xddc635d5b3262c56;
#[doc(hidden)]
pub use crate::natives::client::start_networked_particle_fx_looped_on_entity_bone as N_0xdde23f30cc5a0f03;
#[doc(hidden)]
pub use crate::natives::client::playstats_website_visited as N_0xddf24d535060f811;
#[doc(hidden)]
pub use crate::natives::client::set_anim_phase as N_0xddf3cb5a0a4c0b49;
#[doc(hidden)]
pub use crate::natives::client::network_override_receive_restrictions as N_0xddf73e2b1fec5ab4;
pub use crate::natives::client::n_0xde03620f8703a9df as N_0xde03620f8703a9df;
pub use crate::natives::client::n_0xde45d1a1ef45ee61 as N_0xde45d1a1ef45ee61;
pub use crate::natives::client::n_0xde68e30d89f97132 as N_0xde68e30d89f97132;
#[doc(hidden)]
pub use crate::natives::client::disable_screenblur_fade as N_0xde81239437e8c5a8;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_name as N_0xdea2b8283baa3944;
#[doc(hidden)]
pub use crate::natives::client::allow_mission_creator_warp as N_0xdea36202fc3382df;
pub use crate::natives::client::n_0xdeaaf77eb3687e97 as N_0xdeaaf77eb3687e97;
#[doc(hidden)]
pub use crate::natives::client::update_lights_on_entity as N_0xdeadc0dedeadc0de;
#[doc(hidden)]
pub use crate::natives::client::network_start_user_content_permissions_check as N_0xdeb2b99a1af1a2a6;
#[doc(hidden)]
pub use crate::natives::client::set_driver_racing_modifier as N_0xded5af5a0ea4b297;
pub use crate::natives::client::n_0xdf4b952f7d381b95 as N_0xdf4b952f7d381b95;
#[doc(hidden)]
pub use crate::natives::client::rockstar_message_get_string as N_0xdf649c4e9afdd788;
#[doc(hidden)]
pub use crate::natives::client::set_object_stunt_prop_duration as N_0xdf6ca0330f2e737b;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_suspension_bounds as N_0xdf7e3eeb29642c38;
#[doc(hidden)]
pub use crate::natives::client::door_system_get_is_physics_loaded as N_0xdf97cdd4fc08fd34;
#[doc(hidden)]
pub use crate::natives::client::is_switch_ready_for_descent as N_0xdfa80cb25d0a19b3;
#[doc(hidden)]
pub use crate::natives::client::get_coords_of_projectile_type_within_distance as N_0xdfb4138eefed7b81;
pub use crate::natives::client::n_0xdfbd93bf2943e29b as N_0xdfbd93bf2943e29b;
#[doc(hidden)]
pub use crate::natives::client::get_final_rendered_cam_far_clip as N_0xdfc8cbc606fdb0fc;
pub use crate::natives::client::n_0xdfcdb14317a9b361 as N_0xdfcdb14317a9b361;
pub use crate::natives::client::n_0xdfe68c4b787e1bfb as N_0xdfe68c4b787e1bfb;
#[doc(hidden)]
pub use crate::natives::client::network_get_presence_invite_id as N_0xdff09646e12ec386;
#[doc(hidden)]
pub use crate::natives::client::network_get_targeting_mode as N_0xdffa5be8381c3314;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_active_during_playback as N_0xdffcef48e511db48;
#[doc(hidden)]
pub use crate::natives::client::get_minimap_fow_discovery_ratio as N_0xe0130b41d3cf4574;
#[doc(hidden)]
pub use crate::natives::client::clear_last_driven_vehicle as N_0xe01903c47c7ac89e;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_use_cutscene_wheel_compression as N_0xe023e8ac4ef7c117;
#[doc(hidden)]
pub use crate::natives::client::network_clear_voice_channel as N_0xe036a705f989e049;
pub use crate::natives::client::n_0xe058175f8eafe79a as N_0xe058175f8eafe79a;
pub use crate::natives::client::n_0xe05dd0e9707003a3 as N_0xe05dd0e9707003a3;
pub use crate::natives::client::n_0xe05f6aeefeb0bb02 as N_0xe05f6aeefeb0bb02;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_num as N_0xe0a6138401bcb837;
#[doc(hidden)]
pub use crate::natives::client::is_ped_hair_color_valid as N_0xe0d36e5d9e99cc21;
#[doc(hidden)]
pub use crate::natives::client::stat_get_number_of_days as N_0xe0e854f5280fb769;
pub use crate::natives::client::n_0xe0f82d68c7039158 as N_0xe0f82d68c7039158;
pub use crate::natives::client::n_0xe111a7c0d200cbc5 as N_0xe111a7c0d200cbc5;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_clear_print as N_0xe124fa80a759019c;
#[doc(hidden)]
pub use crate::natives::client::set_can_auto_vault_on_entity as N_0xe12abe5e3a389a6c;
pub use crate::natives::client::n_0xe154b48b68ef72bc as N_0xe154b48b68ef72bc;
#[doc(hidden)]
pub use crate::natives::client::set_plane_resist_to_explosion as N_0xe16142b94664defd;
pub use crate::natives::client::n_0xe1615ec03b3bb4fd as N_0xe1615ec03b3bb4fd;
pub use crate::natives::client::n_0xe16aa70ce9beedc3 as N_0xe16aa70ce9beedc3;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_basket_apply_server_data as N_0xe1a0450ed46a7812;
#[doc(hidden)]
pub use crate::natives::client::reset_paused_renderphases as N_0xe1c8709406f2c41c;
#[doc(hidden)]
pub use crate::natives::client::get_forced_prop as N_0xe1ca84ebf72e691d;
#[doc(hidden)]
pub use crate::natives::client::thefeed_resume as N_0xe1cd1e48e025e661;
pub use crate::natives::client::n_0xe23adc6fcb1f29ae as N_0xe23adc6fcb1f29ae;
#[doc(hidden)]
pub use crate::natives::client::update_player_teleport as N_0xe23d5873c2394c61;
#[doc(hidden)]
pub use crate::natives::client::deposit_vc as N_0xe260e0bb9cd995ac;
#[doc(hidden)]
pub use crate::natives::client::play_tennis_swing_anim as N_0xe266ed23311f24d4;
#[doc(hidden)]
pub use crate::natives::client::refresh_player_list_stats as N_0xe26ccff8094d8c74;
pub use crate::natives::client::n_0xe2892e7e55d7073a as N_0xe2892e7e55d7073a;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_end_service as N_0xe2a99a9b524befff;
pub use crate::natives::client::n_0xe2bb399d90942091 as N_0xe2bb399d90942091;
pub use crate::natives::client::n_0xe2e244ab823b4483 as N_0xe2e244ab823b4483;
pub use crate::natives::client::n_0xe2f53f172b45ede1 as N_0xe2f53f172b45ede1;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_pickup_magnet_reduced_strength as N_0xe301bd63e9e13cf0;
#[doc(hidden)]
pub use crate::natives::client::remove_vehicle_combat_avoidance_area as N_0xe30524e1871f481d;
#[doc(hidden)]
pub use crate::natives::client::network_get_random_int_ranged as N_0xe30cf56f1efa5f43;
pub use crate::natives::client::n_0xe3261d791eb44acb as N_0xe3261d791eb44acb;
#[doc(hidden)]
pub use crate::natives::client::is_turret_seat as N_0xe33ffa906ce74880;
#[doc(hidden)]
pub use crate::natives::client::set_gameplay_hint_anim_closeup as N_0xe3433eadaaf7ee40;
#[doc(hidden)]
pub use crate::natives::client::animpostfx_get_unk as N_0xe35b38a27e8e7179;
pub use crate::natives::client::n_0xe36a98d8ab3d3c66 as N_0xe36a98d8ab3d3c66;
#[doc(hidden)]
pub use crate::natives::client::eject_jb700_roof as N_0xe38cb9d7d39fdbcc;
#[doc(hidden)]
pub use crate::natives::client::reset_script_gfx_align as N_0xe3a3db414a373dab;
#[doc(hidden)]
pub use crate::natives::client::shoot_single_bullet_between_coords_ignore_entity as N_0xe3a7742e0b7a2f8b;
#[doc(hidden)]
pub use crate::natives::client::get_global_actionscript_flag as N_0xe3b05614dce1d014;
#[doc(hidden)]
pub use crate::natives::client::clear_ped_decorations_leave_scars as N_0xe3b27e70ceab9f0c;
pub use crate::natives::client::n_0xe3d969d2785ffb5e as N_0xe3d969d2785ffb5e;
#[doc(hidden)]
pub use crate::natives::client::reset_adaptation as N_0xe3e2c1b4c59dbc77;
pub use crate::natives::client::n_0xe3e5a7c64ca2c6ed as N_0xe3e5a7c64ca2c6ed;
#[doc(hidden)]
pub use crate::natives::client::set_boat_remains_anchored_while_player_is_driver as N_0xe3ebaae484798530;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_xenon_lights_color as N_0xe41033b25d003a07;
pub use crate::natives::client::n_0xe42d626eec94e5d9 as N_0xe42d626eec94e5d9;
#[doc(hidden)]
pub use crate::natives::client::does_vehicle_have_landing_gear as N_0xe43701c36caff1a4;
#[doc(hidden)]
pub use crate::natives::client::block_ped_dead_body_shocking_events as N_0xe43a13c9e4cccbcf;
#[doc(hidden)]
pub use crate::natives::client::copy_vehicle_damages as N_0xe44a982368a4af23;
#[doc(hidden)]
pub use crate::natives::client::set_mission_name_2 as N_0xe45087d85f468bc2;
#[doc(hidden)]
pub use crate::natives::client::set_ped_defensive_sphere_attached_to_vehicle as N_0xe4723db6e736ccff;
pub use crate::natives::client::n_0xe496a53ba5f50a56 as N_0xe496a53ba5f50a56;
pub use crate::natives::client::n_0xe4c3b169876d33d7 as N_0xe4c3b169876d33d7;
pub use crate::natives::client::n_0xe4dcec7fd5b739a5 as N_0xe4dcec7fd5b739a5;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_brake as N_0xe4e2fd323574965c;
#[doc(hidden)]
pub use crate::natives::client::network_does_tunable_exist_hash as N_0xe4e53e1419d81127;
#[doc(hidden)]
pub use crate::natives::client::stop_smoke_grenade_explosion_sounds as N_0xe4e6dd5566d28c82;
pub use crate::natives::client::n_0xe4f6e8d07a2f0f51 as N_0xe4f6e8d07a2f0f51;
#[doc(hidden)]
pub use crate::natives::client::set_ped_ai_blip_gang_id as N_0xe52b8e7f85d39a08;
#[doc(hidden)]
pub use crate::natives::client::network_find_gamers_in_crew as N_0xe532d6811b3a4d2a;
pub use crate::natives::client::n_0xe532ec1a63231b4f as N_0xe532ec1a63231b4f;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_basket_end as N_0xe547e9114277098f;
#[doc(hidden)]
pub use crate::natives::client::network_access_tunable_float as N_0xe5608ca7bc163a5f;
#[doc(hidden)]
pub use crate::natives::client::restart_game as N_0xe574a662acaefbb1;
pub use crate::natives::client::n_0xe5810ac70602f2f5 as N_0xe5810ac70602f2f5;
pub use crate::natives::client::n_0xe59343e9e96529e7 as N_0xe59343e9e96529e7;
#[doc(hidden)]
pub use crate::natives::client::get_benchmark_time as N_0xe599a503b3837e1b;
pub use crate::natives::client::n_0xe5e9746a66359f9d as N_0xe5e9746a66359f9d;
#[doc(hidden)]
pub use crate::natives::client::set_disable_turret_movement_this_frame as N_0xe615bb7a7752c76a;
#[doc(hidden)]
pub use crate::natives::client::set_pickup_ammo_amount_scaler as N_0xe620fd3512a04f18;
pub use crate::natives::client::n_0xe63d7c6eececb66b as N_0xe63d7c6eececb66b;
#[doc(hidden)]
pub use crate::natives::client::network_entity_area_does_exist as N_0xe64a3ca08dfa37a9;
pub use crate::natives::client::n_0xe66377cddada4810 as N_0xe66377cddada4810;
#[doc(hidden)]
pub use crate::natives::client::network_apply_ped_scar_data as N_0xe66c690248f11150;
pub use crate::natives::client::n_0xe6717e652b8c8d8a as N_0xe6717e652b8c8d8a;
#[doc(hidden)]
pub use crate::natives::client::allow_display_of_multiplayer_cash_text as N_0xe67c6dfd386ea5e7;
#[doc(hidden)]
pub use crate::natives::client::remove_pop_multiplier_sphere as N_0xe6869becdd8f2403;
#[doc(hidden)]
pub use crate::natives::client::set_scaleform_movie_to_use_super_large_rt as N_0xe6a9f00d4240b519;
#[doc(hidden)]
pub use crate::natives::client::start_shape_test_swept_sphere as N_0xe6ac6c45fbe83004;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_homing_lockon_state as N_0xe6b0e8cfc3633bf0;
#[doc(hidden)]
pub use crate::natives::client::set_enable_vehicle_slipstreaming as N_0xe6c0c80b8c867537;
#[doc(hidden)]
pub use crate::natives::client::clear_all_ped_vehicle_forced_seat_usage as N_0xe6ca85e7259ce16b;
pub use crate::natives::client::n_0xe6d2cedd370ff98e as N_0xe6d2cedd370ff98e;
#[doc(hidden)]
pub use crate::natives::client::clear_gps_custom_route as N_0xe6de0561d9232a64;
#[doc(hidden)]
pub use crate::natives::client::set_heli_turbulence_scalar as N_0xe6f13851780394da;
#[doc(hidden)]
pub use crate::natives::client::waypoint_playback_start_shooting_at_ped as N_0xe70ba7b90f8390dc;
#[doc(hidden)]
pub use crate::natives::client::get_is_preloaded_conversation_ready as N_0xe73364db90778ffa;
pub use crate::natives::client::n_0xe75a4a2e5e316d86 as N_0xe75a4a2e5e316d86;
pub use crate::natives::client::n_0xe791df1f73ed2c8b as N_0xe791df1f73ed2c8b;
#[doc(hidden)]
pub use crate::natives::client::get_interior_from_primary_view as N_0xe7d267ec6ca966c3;
#[doc(hidden)]
pub use crate::natives::client::network_spent_move_yacht as N_0xe7df4e0545dfb56e;
#[doc(hidden)]
pub use crate::natives::client::break_object_fragment_child as N_0xe7e4c198b0185900;
#[doc(hidden)]
pub use crate::natives::client::draw_marker_2 as N_0xe82728f0de75d13a;
#[doc(hidden)]
pub use crate::natives::client::set_fly_cam_vertical_speed_multiplier as N_0xe827b9382cfb41ba;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_player_name_string as N_0xe83a3e3557a56640;
#[doc(hidden)]
pub use crate::natives::client::set_boat_low_lod_anchor_distance as N_0xe842a9398079bd82;
#[doc(hidden)]
pub use crate::natives::client::get_object_texture_variation as N_0xe84eb93729c5f36a;
pub use crate::natives::client::n_0xe851e480b814d4ba as N_0xe851e480b814d4ba;
#[doc(hidden)]
pub use crate::natives::client::set_ped_can_lose_props_on_damage as N_0xe861d0b05c7662b8;
pub use crate::natives::client::n_0xe8718faf591fd224 as N_0xe8718faf591fd224;
pub use crate::natives::client::n_0xe8853fbce7d8d0d6 as N_0xe8853fbce7d8d0d6;
#[doc(hidden)]
pub use crate::natives::client::has_pedheadshot_img_upload_succeeded as N_0xe8a169e666cbc541;
#[doc(hidden)]
pub use crate::natives::client::set_control_normal as N_0xe8a25867fba3b05e;
#[doc(hidden)]
pub use crate::natives::client::network_spent_order_bodyguard_vehicle as N_0xe8b0b270b6e7c76e;
#[doc(hidden)]
pub use crate::natives::client::has_resumed_from_suspend as N_0xe8b9c0ec9e183f35;
pub use crate::natives::client::n_0xe906ec930f5fe7c8 as N_0xe906ec930f5fe7c8;
pub use crate::natives::client::n_0xe95b0c7d5ba3b96b as N_0xe95b0c7d5ba3b96b;
#[doc(hidden)]
pub use crate::natives::client::playstats_weapon_mode_change as N_0xe95c8a1875a02ca4;
#[doc(hidden)]
pub use crate::natives::client::ugc_cancel_query as N_0xe9b99b6853181409;
#[doc(hidden)]
pub use crate::natives::client::set_in_vehicle_cam_state_this_update as N_0xe9ea16d6e54cdca4;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_bomb_count as N_0xea12bd130d7569a1;
#[doc(hidden)]
pub use crate::natives::client::is_commerce_data_valid as N_0xea14eef5b7cd2c30;
#[doc(hidden)]
pub use crate::natives::client::network_access_tunable_bool_hash as N_0xea16b69d93d71a45;
#[doc(hidden)]
pub use crate::natives::client::ui_started_end_user_benchmark as N_0xea2f2061875eed90;
pub use crate::natives::client::n_0xea8c0ddb10e2822a as N_0xea8c0ddb10e2822a;
pub use crate::natives::client::n_0xea95c0853a27888e as N_0xea95c0853a27888e;
pub use crate::natives::client::n_0xea9960d07dadcf10 as N_0xea9960d07dadcf10;
#[doc(hidden)]
pub use crate::natives::client::is_allowed_independent_camera_modes as N_0xeaf0fa793d05c592;
#[doc(hidden)]
pub use crate::natives::client::task_rappel_down_wall as N_0xeaf66acddc794793;
pub use crate::natives::client::n_0xeb078ca2b5e82add as N_0xeb078ca2b5e82add;
pub use crate::natives::client::n_0xeb2104e905c6f2e9 as N_0xeb2104e905c6f2e9;
#[doc(hidden)]
pub use crate::natives::client::sc_profanity_check_ugc_string as N_0xeb2bf817463dfa28;
#[doc(hidden)]
pub use crate::natives::client::stop_recording_this_frame as N_0xeb2d525b57f42b40;
#[doc(hidden)]
pub use crate::natives::client::hud_force_weapon_wheel as N_0xeb354e5376bc81a7;
#[doc(hidden)]
pub use crate::natives::client::get_toggle_paused_renderphases_status as N_0xeb3dac2c86001e5e;
#[doc(hidden)]
pub use crate::natives::client::get_num_dispatched_units_for_player as N_0xeb4a0c2d56441717;
#[doc(hidden)]
pub use crate::natives::client::quit_game as N_0xeb6891f03362fb12;
pub use crate::natives::client::n_0xeb6f1a9b5510a5d2 as N_0xeb6f1a9b5510a5d2;
#[doc(hidden)]
pub use crate::natives::client::is_updating_mp_gamer_tag_name_and_crew_details as N_0xeb709a36958abe0d;
pub use crate::natives::client::n_0xeb81a3dadd503187 as N_0xeb81a3dadd503187;
#[doc(hidden)]
pub use crate::natives::client::is_pedheadshot_img_upload_available as N_0xebb376779a760aa8;
pub use crate::natives::client::n_0xebcab9e5048434f4 as N_0xebcab9e5048434f4;
#[doc(hidden)]
pub use crate::natives::client::is_ped_performing_dependent_combo_limit as N_0xebd0edba5be957cf;
pub use crate::natives::client::n_0xebd3205a207939ed as N_0xebd3205a207939ed;
#[doc(hidden)]
pub use crate::natives::client::network_apply_transition_parameter_string as N_0xebefc2e77084f599;
pub use crate::natives::client::n_0xebf8284d8cadeb53 as N_0xebf8284d8cadeb53;
pub use crate::natives::client::n_0xebfa8d50addc54c4 as N_0xebfa8d50addc54c4;
#[doc(hidden)]
pub use crate::natives::client::network_use_high_precision_vehicle_blending as N_0xec0c1d4922af9754;
pub use crate::natives::client::n_0xec4b4b3b9908052a as N_0xec4b4b3b9908052a;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_latest_brief_string as N_0xec52c631a1831c03;
#[doc(hidden)]
pub use crate::natives::client::bad_sport_player_left_detected as N_0xec5e3af5289dca81;
#[doc(hidden)]
pub use crate::natives::client::set_ped_should_play_directed_scenario_exit as N_0xec6935ebe0847b90;
#[doc(hidden)]
pub use crate::natives::client::is_vehicle_engine_on_fire as N_0xec69adf931aae0c3;
pub use crate::natives::client::n_0xec72c258667be5ea as N_0xec72c258667be5ea;
#[doc(hidden)]
pub use crate::natives::client::take_control_of_frontend as N_0xec9264727eec0f28;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_contraband as N_0xeca658ce2a4e5a72;
pub use crate::natives::client::n_0xecb41ac6ab754401 as N_0xecb41ac6ab754401;
#[doc(hidden)]
pub use crate::natives::client::set_player_air_defense_zone_flag as N_0xecdc202b25e5cf48;
#[doc(hidden)]
pub use crate::natives::client::set_pause_menu_ped_sleep_state as N_0xecf128344e9ff9f1;
#[doc(hidden)]
pub use crate::natives::client::network_session_host_closed as N_0xed34c0c02c098bb7;
pub use crate::natives::client::n_0xed3c76adfa6d07c4 as N_0xed3c76adfa6d07c4;
pub use crate::natives::client::n_0xed5ede9e676643c9 as N_0xed5ede9e676643c9;
pub use crate::natives::client::n_0xed5fd7af10f5e262 as N_0xed5fd7af10f5e262;
#[doc(hidden)]
pub use crate::natives::client::play_ambient_speech_from_position_native as N_0xed640017ed337e45;
#[doc(hidden)]
pub use crate::natives::client::is_ped_hair_color_valid_2 as N_0xed6d8e27a43b8cde;
pub use crate::natives::client::n_0xed76d195e6e3bf7f as N_0xed76d195e6e3bf7f;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_pickup_magnet_pull_strength as N_0xed8286f71a819baa;
#[doc(hidden)]
pub use crate::natives::client::set_disable_heli_explode_from_body_damage as N_0xedbc8405b3895cc9;
pub use crate::natives::client::n_0xedbf6c9b0d2c65c8 as N_0xedbf6c9b0d2c65c8;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_vehicle_export as N_0xedead9a91ec768b3;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_query_result as N_0xedf7f927136c224b;
#[doc(hidden)]
pub use crate::natives::client::play_animal_vocalization as N_0xee066c7006c49c0a;
#[doc(hidden)]
pub use crate::natives::client::force_close_reportugc_menu as N_0xee4c0e6dbc6f2c6f;
#[doc(hidden)]
pub use crate::natives::client::set_player_homing_rocket_disabled as N_0xee4ebdd2593ba844;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_visibility_all as N_0xee76ff7e6a0166b0;
#[doc(hidden)]
pub use crate::natives::client::get_cam_view_mode_for_context as N_0xee778f8c7e1142e2;
#[doc(hidden)]
pub use crate::natives::client::network_spent_in_stripclub as N_0xee99784e4467689c;
#[doc(hidden)]
pub use crate::natives::client::is_collision_marked_outside as N_0xeea5ac2eda7c33e8;
#[doc(hidden)]
pub use crate::natives::client::network_spent_buy_autoshop as N_0xeeb7e5d1feb20869;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_colours_which_can_be_set as N_0xeebfc7a7efdc35b4;
#[doc(hidden)]
pub use crate::natives::client::set_ped_should_play_flee_scenario_exit as N_0xeeed8fafec331a70;
#[doc(hidden)]
pub use crate::natives::client::network_change_transition_slots as N_0xeeeda5e6d7080987;
#[doc(hidden)]
pub use crate::natives::client::network_session_is_voice_session_busy as N_0xef0912ddf7c4cb4b;
#[doc(hidden)]
pub use crate::natives::client::apply_ped_blood_specific as N_0xef0d582cbf2d9b0f;
pub use crate::natives::client::n_0xef398beee4ef45f9 as N_0xef398beee4ef45f9;
pub use crate::natives::client::n_0xef39ee20c537e98c as N_0xef39ee20c537e98c;
#[doc(hidden)]
pub use crate::natives::client::detonate_vehicle_phone_explosive_device as N_0xef49cf0270307cbe;
#[doc(hidden)]
pub use crate::natives::client::get_menu_ped_int_stat as N_0xef4ced81cebedc6d;
#[doc(hidden)]
pub use crate::natives::client::loadingscreen_get_load_freemode as N_0xef7d17bc6c85264c;
pub use crate::natives::client::n_0xef9d388f8d377f44 as N_0xef9d388f8d377f44;
#[doc(hidden)]
pub use crate::natives::client::adjust_next_pos_size_as_normalized_16_9 as N_0xefabc7722293da7c;
#[doc(hidden)]
pub use crate::natives::client::override_interior_smoke_end as N_0xefb55e7c25d3b3be;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_ramp_launch_modifier as N_0xefc13b1ce30d755d;
#[doc(hidden)]
pub use crate::natives::client::set_player_fall_distance as N_0xefd79fa81dfba9cb;
#[doc(hidden)]
pub use crate::natives::client::disable_script_ambient_effects as N_0xefd97ff47b745b8d;
#[doc(hidden)]
pub use crate::natives::client::set_can_ped_equip_all_weapons as N_0xeff296097ff1e509;
#[doc(hidden)]
pub use crate::natives::client::network_is_cable_connected as N_0xeffb25453d8600f9;
#[doc(hidden)]
pub use crate::natives::client::network_remove_presence_invite as N_0xf0210268db0974b1;
pub use crate::natives::client::n_0xf033419d1b81fae8 as N_0xf033419d1b81fae8;
#[doc(hidden)]
pub use crate::natives::client::network_clear_voice_proximity_override as N_0xf03755696450470c;
pub use crate::natives::client::n_0xf051d9bfb6ba39c0 as N_0xf051d9bfb6ba39c0;
#[doc(hidden)]
pub use crate::natives::client::set_use_higher_vehicle_jump_force as N_0xf06a16ca55d138d8;
pub use crate::natives::client::n_0xf06a6f41cb445443 as N_0xf06a6f41cb445443;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_set_warn_on_tab_change as N_0xf06ebb91a81e09e3;
pub use crate::natives::client::n_0xf083835b70ba9bfe as N_0xf083835b70ba9bfe;
#[doc(hidden)]
pub use crate::natives::client::remove_model_from_creator_budget as N_0xf086ad9354fac3a3;
#[doc(hidden)]
pub use crate::natives::client::get_ped_weapon_livery_color as N_0xf0a60040be558f2d;
#[doc(hidden)]
pub use crate::natives::client::network_ped_force_game_state_update as N_0xf0bc9bcd24a511d5;
#[doc(hidden)]
pub use crate::natives::client::request_pedheadshot_img_upload as N_0xf0daef2f545bee25;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_shadow_effect as N_0xf0e4ba16d1db546c;
#[doc(hidden)]
pub use crate::natives::client::is_object_partially_inside_garage as N_0xf0eed5a6bc7b237a;
#[doc(hidden)]
pub use crate::natives::client::get_rotation_of_vehicle_recording_id_at_time as N_0xf0f2103efaf8cba7;
#[doc(hidden)]
pub use crate::natives::client::get_interior_at_coords_with_typehash as N_0xf0f77adb9f67e79d;
#[doc(hidden)]
pub use crate::natives::client::is_player_driving_dangerously as N_0xf10b44fd479d69f3;
pub use crate::natives::client::n_0xf11f01d98113536a as N_0xf11f01d98113536a;
#[doc(hidden)]
pub use crate::natives::client::set_special_flight_mode_allowed as N_0xf1211889df15a763;
#[doc(hidden)]
pub use crate::natives::client::set_texture_variation_of_closest_object_of_type as N_0xf12e33034d887f66;
#[doc(hidden)]
pub use crate::natives::client::get_cloud_time_as_string as N_0xf12e6cd06c73d69e;
pub use crate::natives::client::n_0xf13fe2a80c05c561 as N_0xf13fe2a80c05c561;
#[doc(hidden)]
pub use crate::natives::client::block_death_jingle as N_0xf154b8d1775b2dec;
pub use crate::natives::client::n_0xf1a1803d3476f215 as N_0xf1a1803d3476f215;
#[doc(hidden)]
pub use crate::natives::client::show_start_mission_instructional_button as N_0xf1a6c18b35bcade6;
#[doc(hidden)]
pub use crate::natives::client::leaderboards2_read_by_platform as N_0xf1ae5dcdbfca2721;
#[doc(hidden)]
pub use crate::natives::client::network_seed_random_number_generator as N_0xf1b84178f8674195;
#[doc(hidden)]
pub use crate::natives::client::set_ped_should_play_immediate_scenario_exit as N_0xf1c03a5352243a30;
#[doc(hidden)]
pub use crate::natives::client::network_set_entity_invisible_to_network as N_0xf1ca12b18aef5298;
#[doc(hidden)]
pub use crate::natives::client::ui3dscene_push_preset as N_0xf1cea8a4198d8e9a;
#[doc(hidden)]
pub use crate::natives::client::cell_cam_set_head_roll as N_0xf1e22dc13f5eebad;
#[doc(hidden)]
pub use crate::natives::client::network_session_set_matchmaking_mental_state as N_0xf1eea2dda9ffa69d;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_startup_rev_sound as N_0xf1f8157b8c3f171c;
pub use crate::natives::client::n_0xf22ca0fd74b80e7a as N_0xf22ca0fd74b80e7a;
pub use crate::natives::client::n_0xf2385935bffd4d92 as N_0xf2385935bffd4d92;
pub use crate::natives::client::n_0xf239400e16c23e08 as N_0xf239400e16c23e08;
pub use crate::natives::client::n_0xf25e02cb9c5818f8 as N_0xf25e02cb9c5818f8;
pub use crate::natives::client::n_0xf284ac67940c6812 as N_0xf284ac67940c6812;
pub use crate::natives::client::n_0xf287f506767cc8a9 as N_0xf287f506767cc8a9;
pub use crate::natives::client::n_0xf2bebcdfafdaa19e as N_0xf2bebcdfafdaa19e;
pub use crate::natives::client::n_0xf2ca003f167e21d2 as N_0xf2ca003f167e21d2;
#[doc(hidden)]
pub use crate::natives::client::stat_get_number_of_hours as N_0xf2d4b2fe415aafc3;
pub use crate::natives::client::n_0xf2e07819ef1a5289 as N_0xf2e07819ef1a5289;
#[doc(hidden)]
pub use crate::natives::client::enable_saving_in_garage as N_0xf2e1a7133dd356a6;
#[doc(hidden)]
pub use crate::natives::client::get_num_commerce_items as N_0xf2eac213d5ea0623;
#[doc(hidden)]
pub use crate::natives::client::slerp_near_quaternion as N_0xf2f6a2fa49278625;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_basket_add_item as N_0xf30980718c8ed876;
#[doc(hidden)]
pub use crate::natives::client::replace_hud_colour_with_rgba as N_0xf314cf4f0211894e;
#[doc(hidden)]
pub use crate::natives::client::get_pos_along_gps_type_route as N_0xf3162836c28f9da5;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_missile_warning_enabled as N_0xf3365489e0dd50f9;
#[doc(hidden)]
pub use crate::natives::client::set_clouds_alpha as N_0xf36199225d6d8c86;
#[doc(hidden)]
pub use crate::natives::client::network_session_is_solo as N_0xf3929c2379b60cce;
pub use crate::natives::client::n_0xf3b0e0aed097a3f5 as N_0xf3b0e0aed097a3f5;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_message_get_string as N_0xf3e31d16cbdcb304;
pub use crate::natives::client::n_0xf3f776ada161e47d as N_0xf3f776ada161e47d;
#[doc(hidden)]
pub use crate::natives::client::setup_shop_ped_outfit_query as N_0xf3fbe2d50a6a8c28;
#[doc(hidden)]
pub use crate::natives::client::is_ped_blush_color_valid_2 as N_0xf41b5d290c99a3d6;
#[doc(hidden)]
pub use crate::natives::client::stat_set_block_saves as N_0xf434a10ba01c37d0;
#[doc(hidden)]
pub use crate::natives::client::spawnpoints_is_search_failed as N_0xf445de8da80a1792;
#[doc(hidden)]
pub use crate::natives::client::remove_scaleform_script_hud_movie as N_0xf44a5456ac3f4f97;
#[doc(hidden)]
pub use crate::natives::client::network_clan_get_ui_formatted_tag as N_0xf45352426ff3a4f0;
#[doc(hidden)]
pub use crate::natives::client::network_set_no_spectator_chat as N_0xf46a1e03e8755980;
#[doc(hidden)]
pub use crate::natives::client::override_multiplayer_chat_colour as N_0xf47e567b3630dd12;
#[doc(hidden)]
pub use crate::natives::client::set_boat_boom_position_ratio as N_0xf488c566413b4232;
pub use crate::natives::client::n_0xf49abc20d8552257 as N_0xf49abc20d8552257;
pub use crate::natives::client::n_0xf4a0dadb70f57fa6 as N_0xf4a0dadb70f57fa6;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_bomb_count as N_0xf4b2ed59deb5d774;
#[doc(hidden)]
pub use crate::natives::client::shake_script_global as N_0xf4c8cf9e353afeca;
#[doc(hidden)]
pub use crate::natives::client::stat_get_packed_bool_mask as N_0xf4d8e7ac2a27758c;
#[doc(hidden)]
pub use crate::natives::client::invalidate_idle_cam as N_0xf4f2c0d4ee209e20;
#[doc(hidden)]
pub use crate::natives::client::playstats_heist_save_cheat as N_0xf4ff020a08bc8863;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_armour_truck as N_0xf514621e8ea463d0;
pub use crate::natives::client::n_0xf51d36185993515d as N_0xf51d36185993515d;
pub use crate::natives::client::n_0xf534d94dfa2ead26 as N_0xf534d94dfa2ead26;
#[doc(hidden)]
pub use crate::natives::client::ugc_is_language_supported as N_0xf53e48461b71eecb;
pub use crate::natives::client::n_0xf55e4046f6f831dc as N_0xf55e4046f6f831dc;
#[doc(hidden)]
pub use crate::natives::client::get_line_plane_intersection as N_0xf56dfb7b61be7276;
#[doc(hidden)]
pub use crate::natives::client::set_ped_can_torso_react_ik as N_0xf5846edb26a98a24;
#[doc(hidden)]
pub use crate::natives::client::set_siren_keep_on as N_0xf584cf8529b51434;
#[doc(hidden)]
pub use crate::natives::client::set_script_gfx_align_params as N_0xf5a2c681787e579d;
#[doc(hidden)]
pub use crate::natives::client::playstats_job_bend as N_0xf5bb8dac426a52c0;
#[doc(hidden)]
pub use crate::natives::client::get_status_of_sorted_list_operation as N_0xf5bed327cea362b1;
#[doc(hidden)]
pub use crate::natives::client::is_cinematic_cam_input_active as N_0xf5f1e89a970b7796;
#[doc(hidden)]
pub use crate::natives::client::get_ped_current_movement_speed as N_0xf60165e1d2c5370b;
#[doc(hidden)]
pub use crate::natives::client::set_save_migration_transaction_id as N_0xf6792800ac95350d;
#[doc(hidden)]
pub use crate::natives::client::network_earn_bounty_hunter_reward as N_0xf6b170f9a02e9e87;
pub use crate::natives::client::n_0xf6baaaf762e1bf40 as N_0xf6baaaf762e1bf40;
pub use crate::natives::client::n_0xf6f4383b7c92f11a as N_0xf6f4383b7c92f11a;
#[doc(hidden)]
pub use crate::natives::client::withdraw_vc as N_0xf70efa14fe091429;
#[doc(hidden)]
pub use crate::natives::client::water_override_set_oceanwaveminamplitude as N_0xf751b16fb32abc1d;
pub use crate::natives::client::n_0xf78b803082d4386f as N_0xf78b803082d4386f;
#[doc(hidden)]
pub use crate::natives::client::are_plane_control_panels_intact as N_0xf78f94d60248c737;
#[doc(hidden)]
pub use crate::natives::client::set_distant_cars_enabled as N_0xf796359a959df65d;
#[doc(hidden)]
pub use crate::natives::client::release_ped_preload_prop_data as N_0xf79f9def0aade61a;
#[doc(hidden)]
pub use crate::natives::client::network_find_matched_gamers as N_0xf7b2cfde5c9f700d;
#[doc(hidden)]
pub use crate::natives::client::set_tv_channel_playlist as N_0xf7b38b8305f1fe8b;
#[doc(hidden)]
pub use crate::natives::client::are_nodes_loaded_for_area as N_0xf7b79a50b905a30d;
#[doc(hidden)]
pub use crate::natives::client::is_seat_warp_only as N_0xf7f203e31f96f6a1;
pub use crate::natives::client::n_0xf814fec6a19fd6e0 as N_0xf814fec6a19fd6e0;
pub use crate::natives::client::n_0xf8155a7f03ddfc8e as N_0xf8155a7f03ddfc8e;
pub use crate::natives::client::n_0xf83d0febe75e62c9 as N_0xf83d0febe75e62c9;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_countermeasure_count as N_0xf846aa63df56b804;
pub use crate::natives::client::n_0xf854439efbb3b583 as N_0xf854439efbb3b583;
#[doc(hidden)]
pub use crate::natives::client::does_script_with_name_hash_exist as N_0xf86aa3c56ba31381;
#[doc(hidden)]
pub use crate::natives::client::remove_vehicle_shadow_effect as N_0xf87d9f2301f7d206;
#[doc(hidden)]
pub use crate::natives::client::block_all_speech_from_ped as N_0xf8ad2eed7c47e8fe;
pub use crate::natives::client::n_0xf8b49f5ba7f850e7 as N_0xf8b49f5ba7f850e7;
#[doc(hidden)]
pub use crate::natives::client::set_gameplay_hint_follow_distance_scalar as N_0xf8bdbf3d573049a1;
pub use crate::natives::client::n_0xf8c54a461c3e11dc as N_0xf8c54a461c3e11dc;
#[doc(hidden)]
pub use crate::natives::client::datafile_has_valid_file_data as N_0xf8cc1ebe0b62e29f;
#[doc(hidden)]
pub use crate::natives::client::set_minimap_hide_fow as N_0xf8dee0a5600cbb93;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_bulldozer_arm_position as N_0xf8ebccc96adb9fb7;
pub use crate::natives::client::n_0xf9096193df1f99d4 as N_0xf9096193df1f99d4;
pub use crate::natives::client::n_0xf92099527db8e2a7 as N_0xf92099527db8e2a7;
#[doc(hidden)]
pub use crate::natives::client::ugc_set_query_data_from_offline as N_0xf98dde0a8ed09323;
#[doc(hidden)]
pub use crate::natives::client::set_radar_zoom_to_blip as N_0xf98e4b3e56afc7b1;
#[doc(hidden)]
pub use crate::natives::client::get_hud_screen_position_from_world_position as N_0xf9904d11f1acbec3;
#[doc(hidden)]
pub use crate::natives::client::special_function_do_not_use as N_0xf9acf4a08098ea25;
#[doc(hidden)]
pub use crate::natives::client::network_did_find_gamers_succeed as N_0xf9b83b77929d8863;
#[doc(hidden)]
pub use crate::natives::client::set_ped_defensive_sphere_attached_to_ped as N_0xf9b8f91aad3b953e;
#[doc(hidden)]
pub use crate::natives::client::fix_object_fragment as N_0xf9c1681347c8bd15;
#[doc(hidden)]
pub use crate::natives::client::network_refund_cash as N_0xf9c812cd7c46e817;
#[doc(hidden)]
pub use crate::natives::client::set_fly_cam_max_height as N_0xf9d02130ecdd1d77;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_friend_content as N_0xf9e1ccae8ba4c281;
pub use crate::natives::client::n_0xf9f2922717b819ec as N_0xf9f2922717b819ec;
pub use crate::natives::client::n_0xfa07759e6fddd7cf as N_0xfa07759e6fddd7cf;
pub use crate::natives::client::n_0xfa1e0e893d915215 as N_0xfa1e0e893d915215;
pub use crate::natives::client::n_0xfa2888e3833c8e96 as N_0xfa2888e3833c8e96;
pub use crate::natives::client::n_0xfa3ffb0eebc288a3 as N_0xfa3ffb0eebc288a3;
#[doc(hidden)]
pub use crate::natives::client::playstats_extra_event as N_0xfa5b74bab8a7ef99;
pub use crate::natives::client::n_0xfa83ca6776038f64 as N_0xfa83ca6776038f64;
pub use crate::natives::client::n_0xfaa457ef263e8763 as N_0xfaa457ef263e8763;
pub use crate::natives::client::n_0xfab944d4d481accb as N_0xfab944d4d481accb;
pub use crate::natives::client::n_0xfac18e7356bd3210 as N_0xfac18e7356bd3210;
pub use crate::natives::client::n_0xfac75988a7d078d3 as N_0xfac75988a7d078d3;
pub use crate::natives::client::n_0xfae628f1e9adb239 as N_0xfae628f1e9adb239;
pub use crate::natives::client::n_0xfaf2a78061fd9ef4 as N_0xfaf2a78061fd9ef4;
#[doc(hidden)]
pub use crate::natives::client::network_allocate_tunables_registration_data_map as N_0xfafc23aee23868db;
pub use crate::natives::client::n_0xfb00ca71da386228 as N_0xfb00ca71da386228;
pub use crate::natives::client::n_0xfb199266061f820a as N_0xfb199266061f820a;
pub use crate::natives::client::n_0xfb1f9381e80fa13f as N_0xfb1f9381e80fa13f;
pub use crate::natives::client::n_0xfb680d403909dc70 as N_0xfb680d403909dc70;
#[doc(hidden)]
pub use crate::natives::client::is_disabled_control_released as N_0xfb6c4072e9a32e92;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_ambient_job as N_0xfb6db092fbae29e6;
#[doc(hidden)]
pub use crate::natives::client::toggle_show_optional_stunt_jump_camera as N_0xfb80ab299d2ee1bd;
#[doc(hidden)]
pub use crate::natives::client::network_cancel_respawn_search as N_0xfb8f2a6f3df08cbe;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_create_result as N_0xfbc5e768c7a77a6a;
#[doc(hidden)]
pub use crate::natives::client::network_session_is_closed_friends as N_0xfbcfa2ea2e206890;
#[doc(hidden)]
pub use crate::natives::client::record_broken_glass as N_0xfbe20329593dec9d;
#[doc(hidden)]
pub use crate::natives::client::network_set_in_free_cam_mode as N_0xfc18db55ae19e046;
#[doc(hidden)]
pub use crate::natives::client::loadingscreen_set_load_freemode_with_event_name as N_0xfc309e94546fcdb5;
#[doc(hidden)]
pub use crate::natives::client::set_car_boot_open as N_0xfc40cbf7b90ca77c;
#[doc(hidden)]
pub use crate::natives::client::is_object_a_pickup as N_0xfc481c641ebbd27d;
#[doc(hidden)]
pub use crate::natives::client::network_spent_rename_organization as N_0xfc4ee00a7b3bfb76;
#[doc(hidden)]
pub use crate::natives::client::set_cursor_location as N_0xfc695459d4d0e219;
#[doc(hidden)]
pub use crate::natives::client::get_allow_movement_while_zoomed as N_0xfc859e2374407556;
pub use crate::natives::client::n_0xfcc228e07217fcac as N_0xfcc228e07217fcac;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_clear_print as N_0xfcc75460aba29378;
#[doc(hidden)]
pub use crate::natives::client::datafile_is_valid_request_id as N_0xfccae5b92a830878;
#[doc(hidden)]
pub use crate::natives::client::is_ped_heading_towards_position as N_0xfcf37a457cb96dc0;
pub use crate::natives::client::n_0xfcf6788fc4860cd4 as N_0xfcf6788fc4860cd4;
#[doc(hidden)]
pub use crate::natives::client::set_ped_ai_blip_sprite as N_0xfcfacd0db9d7a57d;
#[doc(hidden)]
pub use crate::natives::client::attach_entity_bone_to_entity_bone_physically as N_0xfd1695c5d3b05439;
pub use crate::natives::client::n_0xfd3151cd37ea2245 as N_0xfd3151cd37ea2245;
pub use crate::natives::client::n_0xfd325494792302d7 as N_0xfd325494792302d7;
pub use crate::natives::client::n_0xfd75dabc0957bf33 as N_0xfd75dabc0957bf33;
#[doc(hidden)]
pub use crate::natives::client::network_is_in_platform_party_chat as N_0xfd8b834a8ba05048;
#[doc(hidden)]
pub use crate::natives::client::thefeed_pause as N_0xfdb423997fa30340;
#[doc(hidden)]
pub use crate::natives::client::add_extra_calming_quad as N_0xfdbf4cdbc07e1706;
pub use crate::natives::client::n_0xfdc07c58e8aab715 as N_0xfdc07c58e8aab715;
#[doc(hidden)]
pub use crate::natives::client::thefeed_reset_all_parameters as N_0xfdd85225b2dea55e;
#[doc(hidden)]
pub use crate::natives::client::remove_ped_preferred_cover_set as N_0xfddb234cf74073d9;
#[doc(hidden)]
pub use crate::natives::client::thefeed_freeze_next_post as N_0xfdec055ab549e328;
#[doc(hidden)]
pub use crate::natives::client::set_ped_panic_exit_scenario as N_0xfe07ff6495d52e2a;
#[doc(hidden)]
pub use crate::natives::client::set_heli_tail_rotor_health as N_0xfe205f38aaa58e5b;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_crew_emblem_request_state as N_0xfe26117a5841b2ff;
#[doc(hidden)]
pub use crate::natives::client::start_shape_test_box as N_0xfe466162c4401d18;
pub use crate::natives::client::n_0xfe4c1d0d3b9cc17e as N_0xfe4c1d0d3b9cc17e;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_vehicle_autoshop_bonus as N_0xfe65afe7308e32b2;
#[doc(hidden)]
pub use crate::natives::client::seethrough_set_noise_amount_max as N_0xfebfbfdfb66039de;
pub use crate::natives::client::n_0xfec9a3b1820f3331 as N_0xfec9a3b1820f3331;
#[doc(hidden)]
pub use crate::natives::client::spawnpoints_cancel_search as N_0xfee4a5459472a9f8;
#[doc(hidden)]
pub use crate::natives::client::playstats_carclub_points as N_0xff14d6feec507bbe;
#[doc(hidden)]
pub use crate::natives::client::set_radio_retune_up as N_0xff266d1d0eb1195d;
#[doc(hidden)]
pub use crate::natives::client::freeze_ped_camera_rotation as N_0xff287323b0e2c69a;
#[doc(hidden)]
pub use crate::natives::client::set_player_leave_ped_behind as N_0xff300c7649724a0b;
pub use crate::natives::client::n_0xff4803bc019852d9 as N_0xff4803bc019852d9;
#[doc(hidden)]
pub use crate::natives::client::get_tattoo_shop_dlc_item_data as N_0xff56381874f82086;
#[doc(hidden)]
pub use crate::natives::client::seethrough_set_noise_amount_min as N_0xff5992e1c9e65d05;
#[doc(hidden)]
pub use crate::natives::client::start_shape_test_surrounding_coords as N_0xff6be494c7987f34;
pub use crate::natives::client::n_0xff8f3a92b75ed67a as N_0xff8f3a92b75ed67a;
#[doc(hidden)]
pub use crate::natives::client::network_spent_boss as N_0xffbe02cd385356bd;
#[doc(hidden)]
pub use crate::natives::client::network_join_previously_failed_transition as N_0xffe1e5b792d92b34;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_message_get_data_bool as N_0xffe5c16f402d851d;
pub use crate::natives::client::n_0xffee8fa29ab9a18e as N_0xffee8fa29ab9a18e;
#[doc(hidden)]
pub use crate::natives::client::network_earn_fmbb_wage_bonus as N_0xfffba1b1f7c0b6f4;
pub use crate::natives::client::net_gameserver_basket_add_item as NetGameserverBasketAddItem;
pub use crate::natives::client::net_gameserver_basket_apply_server_data as NetGameserverBasketApplyServerData;
pub use crate::natives::client::net_gameserver_basket_delete as NetGameserverBasketDelete;
pub use crate::natives::client::net_gameserver_basket_end as NetGameserverBasketEnd;
pub use crate::natives::client::net_gameserver_basket_is_full as NetGameserverBasketIsFull;
pub use crate::natives::client::net_gameserver_basket_start as NetGameserverBasketStart;
pub use crate::natives::client::net_gameserver_begin_service as NetGameserverBeginService;
pub use crate::natives::client::net_gameserver_catalog_is_ready as NetGameserverCatalogIsReady;
pub use crate::natives::client::net_gameserver_catalog_item_exists as NetGameserverCatalogItemExists;
pub use crate::natives::client::net_gameserver_catalog_item_exists_hash as NetGameserverCatalogItemExistsHash;
pub use crate::natives::client::net_gameserver_checkout_start as NetGameserverCheckoutStart;
pub use crate::natives::client::net_gameserver_delete_character_slot as NetGameserverDeleteCharacterSlot;
pub use crate::natives::client::net_gameserver_delete_character_slot_get_status as NetGameserverDeleteCharacterSlotGetStatus;
pub use crate::natives::client::net_gameserver_delete_set_telemetry_nonce_seed as NetGameserverDeleteSetTelemetryNonceSeed;
pub use crate::natives::client::net_gameserver_end_service as NetGameserverEndService;
pub use crate::natives::client::net_gameserver_get_balance as NetGameserverGetBalance;
pub use crate::natives::client::net_gameserver_get_catalog_state as NetGameserverGetCatalogState;
pub use crate::natives::client::net_gameserver_get_price as NetGameserverGetPrice;
pub use crate::natives::client::net_gameserver_get_transaction_manager_data as NetGameserverGetTransactionManagerData;
pub use crate::natives::client::net_gameserver_is_catalog_valid as NetGameserverIsCatalogValid;
pub use crate::natives::client::net_gameserver_is_session_refresh_pending as NetGameserverIsSessionRefreshPending;
pub use crate::natives::client::net_gameserver_is_session_valid as NetGameserverIsSessionValid;
pub use crate::natives::client::net_gameserver_session_apply_received_data as NetGameserverSessionApplyReceivedData;
pub use crate::natives::client::net_gameserver_set_telemetry_nonce_seed as NetGameserverSetTelemetryNonceSeed;
pub use crate::natives::client::net_gameserver_start_session as NetGameserverStartSession;
pub use crate::natives::client::net_gameserver_transfer_bank_to_wallet as NetGameserverTransferBankToWallet;
pub use crate::natives::client::net_gameserver_transfer_cash_get_status as NetGameserverTransferCashGetStatus;
pub use crate::natives::client::net_gameserver_transfer_cash_get_status_2 as NetGameserverTransferCashGetStatus_2;
pub use crate::natives::client::net_gameserver_transfer_cash_set_telemetry_nonce_seed as NetGameserverTransferCashSetTelemetryNonceSeed;
pub use crate::natives::client::net_gameserver_transfer_wallet_to_bank as NetGameserverTransferWalletToBank;
pub use crate::natives::client::net_gameserver_use_server_transactions as NetGameserverUseServerTransactions;
pub use crate::natives::client::net_to_ent as NetToEnt;
pub use crate::natives::client::net_to_obj as NetToObj;
pub use crate::natives::client::net_to_ped as NetToPed;
pub use crate::natives::client::net_to_veh as NetToVeh;
pub use crate::natives::client::network_accept_invite as NetworkAcceptInvite;
pub use crate::natives::client::network_accept_presence_invite as NetworkAcceptPresenceInvite;
pub use crate::natives::client::network_access_tunable_bool as NetworkAccessTunableBool;
pub use crate::natives::client::network_access_tunable_bool_hash as NetworkAccessTunableBoolHash;
#[doc(hidden)]
pub use crate::natives::client::network_try_access_tunable_bool_hash as NetworkAccessTunableBoolHashFailVal;
pub use crate::natives::client::network_access_tunable_float as NetworkAccessTunableFloat;
pub use crate::natives::client::network_access_tunable_float_hash as NetworkAccessTunableFloatHash;
pub use crate::natives::client::network_access_tunable_int as NetworkAccessTunableInt;
pub use crate::natives::client::network_access_tunable_int_hash as NetworkAccessTunableIntHash;
pub use crate::natives::client::network_action_follow_invite as NetworkActionFollowInvite;
pub use crate::natives::client::network_add_entity_angled_area as NetworkAddEntityAngledArea;
pub use crate::natives::client::network_add_entity_area as NetworkAddEntityArea;
pub use crate::natives::client::network_add_entity_displayed_boundaries as NetworkAddEntityDisplayedBoundaries;
pub use crate::natives::client::network_add_entity_to_synchronised_scene as NetworkAddEntityToSynchronisedScene;
pub use crate::natives::client::network_add_followers as NetworkAddFollowers;
pub use crate::natives::client::network_add_friend as NetworkAddFriend;
pub use crate::natives::client::network_add_map_entity_to_synchronised_scene as NetworkAddMapEntityToSynchronisedScene;
pub use crate::natives::client::network_add_ped_to_synchronised_scene as NetworkAddPedToSynchronisedScene;
pub use crate::natives::client::network_add_ped_to_synchronised_scene_with_ik as NetworkAddPedToSynchronisedSceneWithIk;
pub use crate::natives::client::network_add_synchronised_scene_camera as NetworkAddSynchronisedSceneCamera;
pub use crate::natives::client::network_allocate_tunables_registration_data_map as NetworkAllocateTunablesRegistrationDataMap;
#[doc(hidden)]
pub use crate::natives::client::network_allow_remote_attachment_modification as NetworkAllowLocalEntityAttachment;
pub use crate::natives::client::network_allow_remote_attachment_modification as NetworkAllowRemoteAttachmentModification;
pub use crate::natives::client::network_am_i_blocked_by_gamer as NetworkAmIBlockedByGamer;
pub use crate::natives::client::network_am_i_blocked_by_player as NetworkAmIBlockedByPlayer;
pub use crate::natives::client::network_am_i_muted_by_gamer as NetworkAmIMutedByGamer;
pub use crate::natives::client::network_am_i_muted_by_player as NetworkAmIMutedByPlayer;
pub use crate::natives::client::network_apply_cached_player_head_blend_data as NetworkApplyCachedPlayerHeadBlendData;
pub use crate::natives::client::network_apply_ped_scar_data as NetworkApplyPedScarData;
pub use crate::natives::client::network_apply_transition_parameter as NetworkApplyTransitionParameter;
pub use crate::natives::client::network_apply_transition_parameter_string as NetworkApplyTransitionParameterString;
pub use crate::natives::client::network_apply_voice_proximity_override as NetworkApplyVoiceProximityOverride;
pub use crate::natives::client::network_are_cutscene_entities as NetworkAreCutsceneEntities;
pub use crate::natives::client::network_are_handles_the_same as NetworkAreHandlesTheSame;
#[doc(hidden)]
pub use crate::natives::client::network_has_valid_ros_credentials as NetworkAreRosAvailable;
pub use crate::natives::client::network_are_social_club_policies_current as NetworkAreSocialClubPoliciesCurrent;
pub use crate::natives::client::network_are_transition_details_valid as NetworkAreTransitionDetailsValid;
pub use crate::natives::client::network_attach_synchronised_scene_to_entity as NetworkAttachSynchronisedSceneToEntity;
pub use crate::natives::client::network_bail as NetworkBail;
pub use crate::natives::client::network_bail_transition as NetworkBailTransition;
pub use crate::natives::client::network_bail_transition_quickmatch as NetworkBailTransitionQuickmatch;
pub use crate::natives::client::network_block_invites as NetworkBlockInvites;
#[doc(hidden)]
pub use crate::natives::client::network_block_join_queue_invites as NetworkBlockInvites_2;
pub use crate::natives::client::network_block_join_queue_invites as NetworkBlockJoinQueueInvites;
pub use crate::natives::client::network_block_kicked_players as NetworkBlockKickedPlayers;
pub use crate::natives::client::network_buy_airstrike as NetworkBuyAirstrike;
pub use crate::natives::client::network_buy_backup_gang as NetworkBuyBackupGang;
pub use crate::natives::client::network_buy_bounty as NetworkBuyBounty;
pub use crate::natives::client::network_buy_contraband as NetworkBuyContraband;
pub use crate::natives::client::network_buy_fairground_ride as NetworkBuyFairgroundRide;
pub use crate::natives::client::network_buy_healthcare as NetworkBuyHealthcare;
pub use crate::natives::client::network_buy_heli_strike as NetworkBuyHeliStrike;
pub use crate::natives::client::network_buy_item as NetworkBuyItem;
pub use crate::natives::client::network_buy_lottery_ticket as NetworkBuyLotteryTicket;
pub use crate::natives::client::network_buy_property as NetworkBuyProperty;
pub use crate::natives::client::network_buy_smokes as NetworkBuySmokes;
pub use crate::natives::client::network_cache_local_player_head_blend_data as NetworkCacheLocalPlayerHeadBlendData;
pub use crate::natives::client::network_can_access_multiplayer as NetworkCanAccessMultiplayer;
pub use crate::natives::client::network_can_bail as NetworkCanBail;
pub use crate::natives::client::network_can_bet as NetworkCanBet;
pub use crate::natives::client::network_can_buy_lottery_ticket as NetworkCanBuyLotteryTicket;
pub use crate::natives::client::network_can_communicate_with_gamer as NetworkCanCommunicateWithGamer;
pub use crate::natives::client::network_can_communicate_with_gamer_2 as NetworkCanCommunicateWithGamer_2;
pub use crate::natives::client::network_can_enter_multiplayer as NetworkCanEnterMultiplayer;
pub use crate::natives::client::network_can_gamer_play_multiplayer_with_me as NetworkCanGamerPlayMultiplayerWithMe;
#[doc(hidden)]
pub use crate::natives::client::is_network_id_owned_by_participant as NetworkCanNetworkIdBeSeen;
pub use crate::natives::client::network_can_play_multiplayer_with_gamer as NetworkCanPlayMultiplayerWithGamer;
pub use crate::natives::client::network_can_receive_player_cash as NetworkCanReceivePlayerCash;
pub use crate::natives::client::network_can_session_end as NetworkCanSessionEnd;
pub use crate::natives::client::network_can_set_waypoint as NetworkCanSetWaypoint;
pub use crate::natives::client::network_can_share_job_cash as NetworkCanShareJobCash;
pub use crate::natives::client::network_can_spend_money as NetworkCanSpendMoney;
pub use crate::natives::client::network_can_spend_money_2 as NetworkCanSpendMoney_2;
pub use crate::natives::client::network_can_view_gamer_user_content as NetworkCanViewGamerUserContent;
pub use crate::natives::client::network_cancel_respawn_search as NetworkCancelRespawnSearch;
pub use crate::natives::client::network_casino_can_gamble as NetworkCasinoCanGamble;
pub use crate::natives::client::network_casino_can_purchase_chips_with_pvc as NetworkCasinoCanPurchaseChipsWithPvc;
pub use crate::natives::client::network_casino_can_purchase_chips_with_pvc_2 as NetworkCasinoCanPurchaseChipsWithPvc_2;
pub use crate::natives::client::network_casino_can_use_gambling_type as NetworkCasinoCanUseGamblingType;
pub use crate::natives::client::network_casino_purchase_chips as NetworkCasinoPurchaseChips;
pub use crate::natives::client::network_casino_sell_chips as NetworkCasinoSellChips;
pub use crate::natives::client::network_change_transition_slots as NetworkChangeTransitionSlots;
#[doc(hidden)]
pub use crate::natives::client::network_override_send_restrictions_all as NetworkChatMute;
pub use crate::natives::client::network_check_communication_privileges as NetworkCheckCommunicationPrivileges;
#[doc(hidden)]
pub use crate::natives::client::network_set_current_data_manager_handle as NetworkCheckDataManagerForHandle;
pub use crate::natives::client::network_check_data_manager_succeeded_for_handle as NetworkCheckDataManagerSucceededForHandle;
pub use crate::natives::client::network_check_user_content_privileges as NetworkCheckUserContentPrivileges;
pub use crate::natives::client::network_clan_animation as NetworkClanAnimation;
pub use crate::natives::client::network_clan_any_download_membership_pending as NetworkClanAnyDownloadMembershipPending;
pub use crate::natives::client::network_clan_download_membership as NetworkClanDownloadMembership;
pub use crate::natives::client::network_clan_download_membership_pending as NetworkClanDownloadMembershipPending;
pub use crate::natives::client::network_clan_get_emblem_txd_name as NetworkClanGetEmblemTxdName;
pub use crate::natives::client::network_clan_get_local_memberships_count as NetworkClanGetLocalMembershipsCount;
pub use crate::natives::client::network_clan_get_membership as NetworkClanGetMembership;
pub use crate::natives::client::network_clan_get_membership_count as NetworkClanGetMembershipCount;
pub use crate::natives::client::network_clan_get_membership_desc as NetworkClanGetMembershipDesc;
pub use crate::natives::client::network_clan_get_membership_valid as NetworkClanGetMembershipValid;
#[doc(hidden)]
pub use crate::natives::client::network_clan_get_local_memberships_count as NetworkClanGetNumMembershipDesc;
pub use crate::natives::client::network_clan_get_ui_formatted_tag as NetworkClanGetUiFormattedTag;
pub use crate::natives::client::network_clan_is_emblem_ready as NetworkClanIsEmblemReady;
pub use crate::natives::client::network_clan_is_rockstar_clan as NetworkClanIsRockstarClan;
pub use crate::natives::client::network_clan_join as NetworkClanJoin;
pub use crate::natives::client::network_clan_player_get_desc as NetworkClanPlayerGetDesc;
pub use crate::natives::client::network_clan_player_is_active as NetworkClanPlayerIsActive;
pub use crate::natives::client::network_clan_release_emblem as NetworkClanReleaseEmblem;
pub use crate::natives::client::network_clan_remote_memberships_are_in_cache as NetworkClanRemoteMembershipsAreInCache;
pub use crate::natives::client::network_clan_request_emblem as NetworkClanRequestEmblem;
pub use crate::natives::client::network_clan_service_is_valid as NetworkClanServiceIsValid;
pub use crate::natives::client::network_clear_character_wallet as NetworkClearCharacterWallet;
pub use crate::natives::client::network_clear_clock_time_override as NetworkClearClockTimeOverride;
pub use crate::natives::client::network_clear_follow_invite as NetworkClearFollowInvite;
pub use crate::natives::client::network_clear_followers as NetworkClearFollowers;
pub use crate::natives::client::network_clear_found_gamers as NetworkClearFoundGamers;
pub use crate::natives::client::network_clear_get_gamer_status as NetworkClearGetGamerStatus;
pub use crate::natives::client::network_clear_group_activity as NetworkClearGroupActivity;
pub use crate::natives::client::network_clear_property_id as NetworkClearPropertyId;
pub use crate::natives::client::network_clear_transition_creator_handle as NetworkClearTransitionCreatorHandle;
pub use crate::natives::client::network_clear_voice_channel as NetworkClearVoiceChannel;
pub use crate::natives::client::network_clear_voice_proximity_override as NetworkClearVoiceProximityOverride;
pub use crate::natives::client::network_close_transition_matchmaking as NetworkCloseTransitionMatchmaking;
pub use crate::natives::client::network_conceal_entity as NetworkConcealEntity;
pub use crate::natives::client::network_conceal_player as NetworkConcealPlayer;
#[doc(hidden)]
pub use crate::natives::client::network_get_local_scene_from_network_id as NetworkConvertSynchronisedSceneToSynchronizedScene;
#[doc(hidden)]
pub use crate::natives::client::network_apply_cached_player_head_blend_data as NetworkCopyPedBlendData;
pub use crate::natives::client::network_create_synchronised_scene as NetworkCreateSynchronisedScene;
pub use crate::natives::client::network_deduct_cash as NetworkDeductCash;
pub use crate::natives::client::network_delete_character as NetworkDeleteCharacter;
pub use crate::natives::client::network_did_find_gamers_succeed as NetworkDidFindGamersSucceed;
pub use crate::natives::client::network_did_get_gamer_status_succeed as NetworkDidGetGamerStatusSucceed;
pub use crate::natives::client::network_disable_invincible_flashing as NetworkDisableInvincibleFlashing;
pub use crate::natives::client::network_disable_leave_remote_ped_behind as NetworkDisableLeaveRemotePedBehind;
pub use crate::natives::client::network_disable_proximity_migration as NetworkDisableProximityMigration;
pub use crate::natives::client::network_displaynames_from_handles_start as NetworkDisplaynamesFromHandlesStart;
pub use crate::natives::client::network_do_transition_quickmatch as NetworkDoTransitionQuickmatch;
pub use crate::natives::client::network_do_transition_quickmatch_async as NetworkDoTransitionQuickmatchAsync;
pub use crate::natives::client::network_do_transition_quickmatch_with_group as NetworkDoTransitionQuickmatchWithGroup;
pub use crate::natives::client::network_do_transition_to_freemode as NetworkDoTransitionToFreemode;
pub use crate::natives::client::network_do_transition_to_game as NetworkDoTransitionToGame;
pub use crate::natives::client::network_do_transition_to_new_freemode as NetworkDoTransitionToNewFreemode;
pub use crate::natives::client::network_do_transition_to_new_game as NetworkDoTransitionToNewGame;
pub use crate::natives::client::network_does_entity_exist_with_network_id as NetworkDoesEntityExistWithNetworkId;
pub use crate::natives::client::network_does_network_id_exist as NetworkDoesNetworkIdExist;
pub use crate::natives::client::network_does_tunable_exist as NetworkDoesTunableExist;
pub use crate::natives::client::network_does_tunable_exist_hash as NetworkDoesTunableExistHash;
pub use crate::natives::client::network_earn_boss as NetworkEarnBoss;
pub use crate::natives::client::network_earn_boss_agency as NetworkEarnBossAgency;
pub use crate::natives::client::network_earn_bounty_hunter_reward as NetworkEarnBountyHunterReward;
pub use crate::natives::client::network_earn_casino_heist as NetworkEarnCasinoHeist;
pub use crate::natives::client::network_earn_casino_heist_bonus as NetworkEarnCasinoHeistBonus;
pub use crate::natives::client::network_earn_collectable_completed_collection as NetworkEarnCollectableCompletedCollection;
pub use crate::natives::client::network_earn_fmbb_wage_bonus as NetworkEarnFmbbWageBonus;
pub use crate::natives::client::network_earn_from_ai_target_kill as NetworkEarnFromAiTargetKill;
pub use crate::natives::client::network_earn_from_ambient_job as NetworkEarnFromAmbientJob;
pub use crate::natives::client::network_earn_from_arena_career_progression as NetworkEarnFromArenaCareerProgression;
pub use crate::natives::client::network_earn_from_arena_skill_level_progression as NetworkEarnFromArenaSkillLevelProgression;
pub use crate::natives::client::network_earn_from_arena_war as NetworkEarnFromArenaWar;
pub use crate::natives::client::network_earn_from_armour_truck as NetworkEarnFromArmourTruck;
pub use crate::natives::client::network_earn_from_assassinate_target_killed as NetworkEarnFromAssassinateTargetKilled;
pub use crate::natives::client::network_earn_from_assassinate_target_killed_2 as NetworkEarnFromAssassinateTargetKilled_2;
pub use crate::natives::client::network_earn_from_autoshop_business as NetworkEarnFromAutoshopBusiness;
pub use crate::natives::client::network_earn_from_autoshop_income as NetworkEarnFromAutoshopIncome;
pub use crate::natives::client::network_earn_from_bb_event_bonus as NetworkEarnFromBbEventBonus;
pub use crate::natives::client::network_earn_from_bb_event_cargo as NetworkEarnFromBbEventCargo;
pub use crate::natives::client::network_earn_from_bend_job as NetworkEarnFromBendJob;
pub use crate::natives::client::network_earn_from_betting as NetworkEarnFromBetting;
pub use crate::natives::client::network_earn_from_bike_shop_business as NetworkEarnFromBikeShopBusiness;
pub use crate::natives::client::network_earn_from_biker_income as NetworkEarnFromBikerIncome;
pub use crate::natives::client::network_earn_from_bounty as NetworkEarnFromBounty;
pub use crate::natives::client::network_earn_from_business_battle as NetworkEarnFromBusinessBattle;
pub use crate::natives::client::network_earn_from_business_hub_sell as NetworkEarnFromBusinessHubSell;
pub use crate::natives::client::network_earn_from_business_hub_source as NetworkEarnFromBusinessHubSource;
pub use crate::natives::client::network_earn_from_business_product as NetworkEarnFromBusinessProduct;
pub use crate::natives::client::network_earn_from_carclub_membership as NetworkEarnFromCarclubMembership;
pub use crate::natives::client::network_earn_from_cashing_out as NetworkEarnFromCashingOut;
pub use crate::natives::client::network_earn_from_casino_award as NetworkEarnFromCasinoAward;
pub use crate::natives::client::network_earn_from_casino_mission_participation as NetworkEarnFromCasinoMissionParticipation;
pub use crate::natives::client::network_earn_from_casino_mission_reward as NetworkEarnFromCasinoMissionReward;
pub use crate::natives::client::network_earn_from_casino_story_mission_reward as NetworkEarnFromCasinoStoryMissionReward;
pub use crate::natives::client::network_earn_from_challenge_win as NetworkEarnFromChallengeWin;
pub use crate::natives::client::network_earn_from_club_management_participation as NetworkEarnFromClubManagementParticipation;
pub use crate::natives::client::network_earn_from_collectables_action_figures as NetworkEarnFromCollectablesActionFigures;
pub use crate::natives::client::network_earn_from_collection_item as NetworkEarnFromCollectionItem;
pub use crate::natives::client::network_earn_from_complete_collection as NetworkEarnFromCompleteCollection;
pub use crate::natives::client::network_earn_from_contraband as NetworkEarnFromContraband;
pub use crate::natives::client::network_earn_from_crate_drop as NetworkEarnFromCrateDrop;
pub use crate::natives::client::network_earn_from_criminal_mastermind_bonus as NetworkEarnFromCriminalMastermindBonus;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_daily_objectives as NetworkEarnFromDailyObjective;
pub use crate::natives::client::network_earn_from_daily_objective_event as NetworkEarnFromDailyObjectiveEvent;
pub use crate::natives::client::network_earn_from_daily_objectives as NetworkEarnFromDailyObjectives;
pub use crate::natives::client::network_earn_from_dar_challenge as NetworkEarnFromDarChallenge;
pub use crate::natives::client::network_earn_from_destroying_contraband as NetworkEarnFromDestroyingContraband;
pub use crate::natives::client::network_earn_from_doomsday_finale_bonus as NetworkEarnFromDoomsdayFinaleBonus;
pub use crate::natives::client::network_earn_from_fmbb_boss_work as NetworkEarnFromFmbbBossWork;
pub use crate::natives::client::network_earn_from_fmbb_phonecall_mission as NetworkEarnFromFmbbPhonecallMission;
pub use crate::natives::client::network_earn_from_gang_pickup as NetworkEarnFromGangPickup;
pub use crate::natives::client::network_earn_from_gangops_awards as NetworkEarnFromGangopsAwards;
pub use crate::natives::client::network_earn_from_gangops_elite as NetworkEarnFromGangopsElite;
pub use crate::natives::client::network_earn_from_gangops_jobs_finale as NetworkEarnFromGangopsJobsFinale;
pub use crate::natives::client::network_earn_from_gangops_jobs_prep_participation as NetworkEarnFromGangopsJobsPrepParticipation;
pub use crate::natives::client::network_earn_from_gangops_jobs_setup as NetworkEarnFromGangopsJobsSetup;
pub use crate::natives::client::network_earn_from_gangops_wages as NetworkEarnFromGangopsWages;
pub use crate::natives::client::network_earn_from_gangops_wages_bonus as NetworkEarnFromGangopsWagesBonus;
pub use crate::natives::client::network_earn_from_hacker_truck_mission as NetworkEarnFromHackerTruckMission;
pub use crate::natives::client::network_earn_from_holdups as NetworkEarnFromHoldups;
pub use crate::natives::client::network_earn_from_import_export as NetworkEarnFromImportExport;
pub use crate::natives::client::network_earn_from_job as NetworkEarnFromJob;
pub use crate::natives::client::network_earn_from_job_bonus as NetworkEarnFromJobBonus;
pub use crate::natives::client::network_earn_from_job_x2 as NetworkEarnFromJobX2;
#[doc(hidden)]
pub use crate::natives::client::network_earn_from_bend_job as NetworkEarnFromMissionH;
pub use crate::natives::client::network_earn_from_not_badsport as NetworkEarnFromNotBadsport;
pub use crate::natives::client::network_earn_from_personal_vehicle as NetworkEarnFromPersonalVehicle;
pub use crate::natives::client::network_earn_from_pickup as NetworkEarnFromPickup;
pub use crate::natives::client::network_earn_from_premium_job as NetworkEarnFromPremiumJob;
pub use crate::natives::client::network_earn_from_property as NetworkEarnFromProperty;
pub use crate::natives::client::network_earn_from_rc_time_trial as NetworkEarnFromRcTimeTrial;
pub use crate::natives::client::network_earn_from_rdr_bonus as NetworkEarnFromRdrBonus;
pub use crate::natives::client::network_earn_from_rockstar as NetworkEarnFromRockstar;
pub use crate::natives::client::network_earn_from_sell_base as NetworkEarnFromSellBase;
pub use crate::natives::client::network_earn_from_sell_bunker as NetworkEarnFromSellBunker;
pub use crate::natives::client::network_earn_from_selling_vehicle as NetworkEarnFromSellingVehicle;
pub use crate::natives::client::network_earn_from_sightseeing as NetworkEarnFromSightseeing;
pub use crate::natives::client::network_earn_from_smuggling as NetworkEarnFromSmuggling;
pub use crate::natives::client::network_earn_from_spin_the_wheel_cash as NetworkEarnFromSpinTheWheelCash;
pub use crate::natives::client::network_earn_from_target_refund as NetworkEarnFromTargetRefund;
pub use crate::natives::client::network_earn_from_time_trial_win as NetworkEarnFromTimeTrialWin;
pub use crate::natives::client::network_earn_from_tuner_award as NetworkEarnFromTunerAward;
pub use crate::natives::client::network_earn_from_tuner_finale as NetworkEarnFromTunerFinale;
pub use crate::natives::client::network_earn_from_upgrade_autoshop_location as NetworkEarnFromUpgradeAutoshopLocation;
pub use crate::natives::client::network_earn_from_vehicle as NetworkEarnFromVehicle;
pub use crate::natives::client::network_earn_from_vehicle_autoshop as NetworkEarnFromVehicleAutoshop;
pub use crate::natives::client::network_earn_from_vehicle_autoshop_bonus as NetworkEarnFromVehicleAutoshopBonus;
pub use crate::natives::client::network_earn_from_vehicle_export as NetworkEarnFromVehicleExport;
pub use crate::natives::client::network_earn_from_wage_payment as NetworkEarnFromWagePayment;
pub use crate::natives::client::network_earn_from_wage_payment_bonus as NetworkEarnFromWagePaymentBonus;
pub use crate::natives::client::network_earn_from_warehouse as NetworkEarnFromWarehouse;
pub use crate::natives::client::network_earn_goon as NetworkEarnGoon;
pub use crate::natives::client::network_earn_island_heist as NetworkEarnIslandHeist;
pub use crate::natives::client::network_earn_job_bonus_first_time_bonus as NetworkEarnJobBonusFirstTimeBonus;
pub use crate::natives::client::network_earn_job_bonus_heist_award as NetworkEarnJobBonusHeistAward;
#[doc(hidden)]
pub use crate::natives::client::cloud_get_availability_check_result as NetworkEnableMotionDrugged;
pub use crate::natives::client::network_end_tutorial_session as NetworkEndTutorialSession;
pub use crate::natives::client::network_entity_area_does_exist as NetworkEntityAreaDoesExist;
pub use crate::natives::client::network_entity_area_is_occupied as NetworkEntityAreaIsOccupied;
pub use crate::natives::client::network_explode_heli as NetworkExplodeHeli;
pub use crate::natives::client::network_explode_vehicle as NetworkExplodeVehicle;
pub use crate::natives::client::network_fade_in_entity as NetworkFadeInEntity;
pub use crate::natives::client::network_fade_out_entity as NetworkFadeOutEntity;
pub use crate::natives::client::network_find_gamers_in_crew as NetworkFindGamersInCrew;
pub use crate::natives::client::network_find_matched_gamers as NetworkFindMatchedGamers;
pub use crate::natives::client::network_finish_broadcasting_data as NetworkFinishBroadcastingData;
pub use crate::natives::client::network_force_local_use_of_synced_scene_camera as NetworkForceLocalUseOfSyncedSceneCamera;
pub use crate::natives::client::network_gamer_has_headset as NetworkGamerHasHeadset;
pub use crate::natives::client::network_gamertag_from_handle_pending as NetworkGamertagFromHandlePending;
pub use crate::natives::client::network_gamertag_from_handle_start as NetworkGamertagFromHandleStart;
pub use crate::natives::client::network_gamertag_from_handle_succeeded as NetworkGamertagFromHandleSucceeded;
pub use crate::natives::client::network_get_activity_player_num as NetworkGetActivityPlayerNum;
pub use crate::natives::client::network_get_age_group as NetworkGetAgeGroup;
pub use crate::natives::client::network_get_average_latency_for_player as NetworkGetAverageLatencyForPlayer;
pub use crate::natives::client::network_get_average_latency_for_player_2 as NetworkGetAverageLatencyForPlayer_2;
pub use crate::natives::client::network_get_average_packet_loss_for_player as NetworkGetAveragePacketLossForPlayer;
pub use crate::natives::client::network_get_background_loading_recipients as NetworkGetBackgroundLoadingRecipients;
#[doc(hidden)]
pub use crate::natives::client::network_has_ros_privilege_end_date as NetworkGetBanData;
#[doc(hidden)]
pub use crate::natives::client::network_get_string_bank_balance as NetworkGetBankBalanceString;
pub use crate::natives::client::network_get_content_modifier_list_id as NetworkGetContentModifierListId;
pub use crate::natives::client::network_get_currently_selected_gamer_handle_from_invite_menu as NetworkGetCurrentlySelectedGamerHandleFromInviteMenu;
#[doc(hidden)]
pub use crate::natives::client::network_get_destroyer_of_entity as NetworkGetDesroyerOfEntity;
pub use crate::natives::client::network_get_destroyer_of_entity as NetworkGetDestroyerOfEntity;
pub use crate::natives::client::network_get_destroyer_of_network_id as NetworkGetDestroyerOfNetworkId;
pub use crate::natives::client::network_get_displaynames_from_handles as NetworkGetDisplaynamesFromHandles;
pub use crate::natives::client::network_get_entity_from_network_id as NetworkGetEntityFromNetworkId;
pub use crate::natives::client::network_get_entity_is_local as NetworkGetEntityIsLocal;
pub use crate::natives::client::network_get_entity_is_networked as NetworkGetEntityIsNetworked;
pub use crate::natives::client::network_get_entity_killer_of_player as NetworkGetEntityKillerOfPlayer;
pub use crate::natives::client::network_get_entity_net_script_id as NetworkGetEntityNetScriptId;
pub use crate::natives::client::network_get_entity_owner as NetworkGetEntityOwner;
pub use crate::natives::client::network_get_evc_balance as NetworkGetEvcBalance;
pub use crate::natives::client::network_get_found_gamer as NetworkGetFoundGamer;
pub use crate::natives::client::network_get_friend_count as NetworkGetFriendCount;
pub use crate::natives::client::network_get_friend_name as NetworkGetFriendName;
pub use crate::natives::client::network_get_friend_name_from_index as NetworkGetFriendNameFromIndex;
#[doc(hidden)]
pub use crate::natives::client::network_queue_gamer_for_status as NetworkGetGamerStatus;
pub use crate::natives::client::network_get_gamer_status_from_queue as NetworkGetGamerStatusFromQueue;
pub use crate::natives::client::network_get_gamer_status_result as NetworkGetGamerStatusResult;
pub use crate::natives::client::network_get_gamertag_from_handle as NetworkGetGamertagFromHandle;
pub use crate::natives::client::network_get_global_multiplayer_clock as NetworkGetGlobalMultiplayerClock;
pub use crate::natives::client::network_get_host_of_script as NetworkGetHostOfScript;
pub use crate::natives::client::network_get_host_of_this_script as NetworkGetHostOfThisScript;
pub use crate::natives::client::network_get_instance_id_of_this_script as NetworkGetInstanceIdOfThisScript;
pub use crate::natives::client::network_get_is_high_earner as NetworkGetIsHighEarner;
pub use crate::natives::client::network_get_last_velocity_received as NetworkGetLastVelocityReceived;
pub use crate::natives::client::network_get_local_handle as NetworkGetLocalHandle;
pub use crate::natives::client::network_get_local_scene_from_network_id as NetworkGetLocalSceneFromNetworkId;
pub use crate::natives::client::network_get_max_friends as NetworkGetMaxFriends;
pub use crate::natives::client::network_get_max_num_participants as NetworkGetMaxNumParticipants;
pub use crate::natives::client::network_get_network_id_from_entity as NetworkGetNetworkIdFromEntity;
pub use crate::natives::client::network_get_num_body_trackers as NetworkGetNumBodyTrackers;
pub use crate::natives::client::network_get_num_connected_players as NetworkGetNumConnectedPlayers;
pub use crate::natives::client::network_get_num_found_gamers as NetworkGetNumFoundGamers;
pub use crate::natives::client::network_get_num_participants as NetworkGetNumParticipants;
#[doc(hidden)]
pub use crate::natives::client::network_get_max_num_participants as NetworkGetNumParticipantsHost;
pub use crate::natives::client::network_get_num_presence_invites as NetworkGetNumPresenceInvites;
pub use crate::natives::client::network_get_num_script_participants as NetworkGetNumScriptParticipants;
pub use crate::natives::client::network_get_num_unacked_for_player as NetworkGetNumUnackedForPlayer;
pub use crate::natives::client::network_get_oldest_resend_count_for_player as NetworkGetOldestResendCountForPlayer;
pub use crate::natives::client::network_get_participant_index as NetworkGetParticipantIndex;
pub use crate::natives::client::network_get_platform_party_members as NetworkGetPlatformPartyMembers;
pub use crate::natives::client::network_get_platform_party_unk as NetworkGetPlatformPartyUnk;
pub use crate::natives::client::network_get_player_coords as NetworkGetPlayerCoords;
#[doc(hidden)]
pub use crate::natives::client::network_clan_get_emblem_txd_name as NetworkGetPlayerCrewEmblemTxdName;
pub use crate::natives::client::network_get_player_from_gamer_handle as NetworkGetPlayerFromGamerHandle;
pub use crate::natives::client::network_get_player_index as NetworkGetPlayerIndex;
pub use crate::natives::client::network_get_player_index_from_ped as NetworkGetPlayerIndexFromPed;
pub use crate::natives::client::network_get_player_loudness as NetworkGetPlayerLoudness;
pub use crate::natives::client::network_get_player_owns_waypoint as NetworkGetPlayerOwnsWaypoint;
pub use crate::natives::client::network_get_player_tutorial_session_instance as NetworkGetPlayerTutorialSessionInstance;
pub use crate::natives::client::network_get_position_hash_of_this_script as NetworkGetPositionHashOfThisScript;
pub use crate::natives::client::network_get_presence_invite_content_id as NetworkGetPresenceInviteContentId;
pub use crate::natives::client::network_get_presence_invite_from_admin as NetworkGetPresenceInviteFromAdmin;
pub use crate::natives::client::network_get_presence_invite_handle as NetworkGetPresenceInviteHandle;
pub use crate::natives::client::network_get_presence_invite_id as NetworkGetPresenceInviteId;
pub use crate::natives::client::network_get_presence_invite_inviter as NetworkGetPresenceInviteInviter;
pub use crate::natives::client::network_get_presence_invite_is_tournament as NetworkGetPresenceInviteIsTournament;
pub use crate::natives::client::network_get_presence_invite_playlist_current as NetworkGetPresenceInvitePlaylistCurrent;
pub use crate::natives::client::network_get_presence_invite_playlist_length as NetworkGetPresenceInvitePlaylistLength;
pub use crate::natives::client::network_get_presence_invite_session_id as NetworkGetPresenceInviteSessionId;
pub use crate::natives::client::network_get_primary_clan_data_cancel as NetworkGetPrimaryClanDataCancel;
pub use crate::natives::client::network_get_primary_clan_data_clear as NetworkGetPrimaryClanDataClear;
pub use crate::natives::client::network_get_primary_clan_data_new as NetworkGetPrimaryClanDataNew;
pub use crate::natives::client::network_get_primary_clan_data_pending as NetworkGetPrimaryClanDataPending;
pub use crate::natives::client::network_get_primary_clan_data_start as NetworkGetPrimaryClanDataStart;
pub use crate::natives::client::network_get_primary_clan_data_success as NetworkGetPrimaryClanDataSuccess;
pub use crate::natives::client::network_get_pvc_balance as NetworkGetPvcBalance;
pub use crate::natives::client::network_get_pvc_transfer_balance as NetworkGetPvcTransferBalance;
pub use crate::natives::client::network_get_random_int as NetworkGetRandomInt;
#[doc(hidden)]
pub use crate::natives::client::network_get_random_int_ranged as NetworkGetRandomIntInRange;
pub use crate::natives::client::network_get_random_int_ranged as NetworkGetRandomIntRanged;
pub use crate::natives::client::network_get_remaining_transfer_balance as NetworkGetRemainingTransferBalance;
#[doc(hidden)]
pub use crate::natives::client::network_get_pvc_transfer_balance as NetworkGetRemainingVcDailyTransfers;
#[doc(hidden)]
pub use crate::natives::client::network_get_remaining_transfer_balance as NetworkGetRemainingVcDailyTransfers_2;
pub use crate::natives::client::network_get_respawn_result as NetworkGetRespawnResult;
pub use crate::natives::client::network_get_respawn_result_flags as NetworkGetRespawnResultFlags;
#[doc(hidden)]
pub use crate::natives::client::network_have_ros_social_club_priv as NetworkGetRosPrivilege_10;
pub use crate::natives::client::network_get_ros_privilege_24 as NetworkGetRosPrivilege_24;
pub use crate::natives::client::network_get_ros_privilege_25 as NetworkGetRosPrivilege_25;
#[doc(hidden)]
pub use crate::natives::client::network_have_ros_multiplayer_priv as NetworkGetRosPrivilege_3;
#[doc(hidden)]
pub use crate::natives::client::network_have_ros_leaderboard_write_priv as NetworkGetRosPrivilege_4;
pub use crate::natives::client::network_get_ros_privilege_9 as NetworkGetRosPrivilege_9;
pub use crate::natives::client::network_get_script_status as NetworkGetScriptStatus;
#[doc(hidden)]
pub use crate::natives::client::network_get_global_multiplayer_clock as NetworkGetServerTime;
pub use crate::natives::client::network_get_string_bank_balance as NetworkGetStringBankBalance;
pub use crate::natives::client::network_get_string_bank_wallet_balance as NetworkGetStringBankWalletBalance;
pub use crate::natives::client::network_get_string_wallet_balance as NetworkGetStringWalletBalance;
pub use crate::natives::client::network_get_talker_proximity as NetworkGetTalkerProximity;
pub use crate::natives::client::network_get_targeting_mode as NetworkGetTargetingMode;
pub use crate::natives::client::network_get_this_script_is_network_script as NetworkGetThisScriptIsNetworkScript;
pub use crate::natives::client::network_get_timeout_time as NetworkGetTimeoutTime;
pub use crate::natives::client::network_get_total_num_players as NetworkGetTotalNumPlayers;
pub use crate::natives::client::network_get_transition_host as NetworkGetTransitionHost;
pub use crate::natives::client::network_get_transition_members as NetworkGetTransitionMembers;
pub use crate::natives::client::network_get_tunable_cloud_crc as NetworkGetTunableCloudCrc;
#[doc(hidden)]
pub use crate::natives::client::network_get_tunable_cloud_crc as NetworkGetTunablesVersion;
pub use crate::natives::client::network_get_unreliable_resend_count_for_player as NetworkGetUnreliableResendCountForPlayer;
pub use crate::natives::client::network_get_vc_balance as NetworkGetVcBalance;
pub use crate::natives::client::network_get_vc_bank_balance as NetworkGetVcBankBalance;
pub use crate::natives::client::network_get_vc_bank_balance_is_not_less_than as NetworkGetVcBankBalanceIsNotLessThan;
pub use crate::natives::client::network_get_vc_bank_wallet_balance_is_not_less_than as NetworkGetVcBankWalletBalanceIsNotLessThan;
pub use crate::natives::client::network_get_vc_wallet_balance as NetworkGetVcWalletBalance;
pub use crate::natives::client::network_get_vc_wallet_balance_is_not_less_than as NetworkGetVcWalletBalanceIsNotLessThan;
pub use crate::natives::client::network_give_player_jobshare_cash as NetworkGivePlayerJobshareCash;
pub use crate::natives::client::network_handle_from_friend as NetworkHandleFromFriend;
pub use crate::natives::client::network_handle_from_member_id as NetworkHandleFromMemberId;
pub use crate::natives::client::network_handle_from_player as NetworkHandleFromPlayer;
pub use crate::natives::client::network_handle_from_user_id as NetworkHandleFromUserId;
pub use crate::natives::client::network_has_age_restricted_profile as NetworkHasAgeRestrictedProfile;
pub use crate::natives::client::network_has_cached_player_head_blend_data as NetworkHasCachedPlayerHeadBlendData;
pub use crate::natives::client::network_has_control_of_door as NetworkHasControlOfDoor;
pub use crate::natives::client::network_has_control_of_entity as NetworkHasControlOfEntity;
pub use crate::natives::client::network_has_control_of_network_id as NetworkHasControlOfNetworkId;
#[doc(hidden)]
pub use crate::natives::client::network_is_door_networked as NetworkHasControlOfPavementStats;
pub use crate::natives::client::network_has_control_of_pickup as NetworkHasControlOfPickup;
pub use crate::natives::client::network_has_entity_been_registered_with_this_thread as NetworkHasEntityBeenRegisteredWithThisThread;
pub use crate::natives::client::network_has_follow_invite as NetworkHasFollowInvite;
pub use crate::natives::client::network_has_game_been_altered as NetworkHasGameBeenAltered;
pub use crate::natives::client::network_has_headset as NetworkHasHeadset;
pub use crate::natives::client::network_has_invite_been_acked as NetworkHasInviteBeenAcked;
pub use crate::natives::client::network_has_invited_gamer as NetworkHasInvitedGamer;
pub use crate::natives::client::network_has_invited_gamer_to_transition as NetworkHasInvitedGamerToTransition;
pub use crate::natives::client::network_has_pending_invite as NetworkHasPendingInvite;
#[doc(hidden)]
pub use crate::natives::client::network_have_ros_banned_priv as NetworkHasPlayerBeenBanned;
pub use crate::natives::client::network_has_player_started_transition as NetworkHasPlayerStartedTransition;
pub use crate::natives::client::network_has_received_host_broadcast_data as NetworkHasReceivedHostBroadcastData;
pub use crate::natives::client::network_has_ros_privilege as NetworkHasRosPrivilege;
pub use crate::natives::client::network_has_ros_privilege_end_date as NetworkHasRosPrivilegeEndDate;
pub use crate::natives::client::network_has_social_club_account as NetworkHasSocialClubAccount;
pub use crate::natives::client::network_has_social_networking_sharing_priv as NetworkHasSocialNetworkingSharingPriv;
pub use crate::natives::client::network_has_transition_invite_been_acked as NetworkHasTransitionInviteBeenAcked;
pub use crate::natives::client::network_has_valid_ros_credentials as NetworkHasValidRosCredentials;
pub use crate::natives::client::network_has_view_gamer_user_content_result as NetworkHasViewGamerUserContentResult;
pub use crate::natives::client::network_hash_from_gamer_handle as NetworkHashFromGamerHandle;
pub use crate::natives::client::network_hash_from_player_handle as NetworkHashFromPlayerHandle;
pub use crate::natives::client::network_have_communication_privileges as NetworkHaveCommunicationPrivileges;
#[doc(hidden)]
pub use crate::natives::client::network_has_valid_ros_credentials as NetworkHaveJustUploadLater;
pub use crate::natives::client::network_have_online_privilege_2 as NetworkHaveOnlinePrivilege_2;
pub use crate::natives::client::network_have_online_privileges as NetworkHaveOnlinePrivileges;
pub use crate::natives::client::network_have_ros_banned_priv as NetworkHaveRosBannedPriv;
pub use crate::natives::client::network_have_ros_create_ticket_priv as NetworkHaveRosCreateTicketPriv;
pub use crate::natives::client::network_have_ros_leaderboard_write_priv as NetworkHaveRosLeaderboardWritePriv;
pub use crate::natives::client::network_have_ros_multiplayer_priv as NetworkHaveRosMultiplayerPriv;
pub use crate::natives::client::network_have_ros_social_club_priv as NetworkHaveRosSocialClubPriv;
#[doc(hidden)]
pub use crate::natives::client::network_have_ros_create_ticket_priv as NetworkHaveSocialClubPrivilege;
pub use crate::natives::client::network_have_user_content_privileges as NetworkHaveUserContentPrivileges;
pub use crate::natives::client::network_host_transition as NetworkHostTransition;
pub use crate::natives::client::network_initialize_cash as NetworkInitializeCash;
pub use crate::natives::client::network_invite_gamers as NetworkInviteGamers;
pub use crate::natives::client::network_invite_gamers_to_transition as NetworkInviteGamersToTransition;
pub use crate::natives::client::network_is_activity_session as NetworkIsActivitySession;
pub use crate::natives::client::network_is_activity_spectator as NetworkIsActivitySpectator;
pub use crate::natives::client::network_is_activity_spectator_from_handle as NetworkIsActivitySpectatorFromHandle;
pub use crate::natives::client::network_is_adding_friend as NetworkIsAddingFriend;
pub use crate::natives::client::network_is_cable_connected as NetworkIsCableConnected;
pub use crate::natives::client::network_is_chatting_in_platform_party as NetworkIsChattingInPlatformParty;
#[doc(hidden)]
pub use crate::natives::client::network_clan_any_download_membership_pending as NetworkIsClanMembershipFinishedDownloading;
pub use crate::natives::client::network_is_clock_time_overridden as NetworkIsClockTimeOverridden;
pub use crate::natives::client::network_is_cloud_available as NetworkIsCloudAvailable;
pub use crate::natives::client::network_is_cloud_background_script_request_pending as NetworkIsCloudBackgroundScriptRequestPending;
#[doc(hidden)]
pub use crate::natives::client::network_is_cloud_background_script_request_pending as NetworkIsCloudBackgroundScriptsRequestPending;
pub use crate::natives::client::network_is_connection_endpoint_relay_server as NetworkIsConnectionEndpointRelayServer;
pub use crate::natives::client::network_is_door_networked as NetworkIsDoorNetworked;
pub use crate::natives::client::network_is_entity_concealed as NetworkIsEntityConcealed;
pub use crate::natives::client::network_is_entity_fading as NetworkIsEntityFading;
pub use crate::natives::client::network_is_finding_gamers as NetworkIsFindingGamers;
pub use crate::natives::client::network_is_friend as NetworkIsFriend;
pub use crate::natives::client::network_is_friend_handle_online as NetworkIsFriendHandleOnline;
pub use crate::natives::client::network_is_friend_in_multiplayer as NetworkIsFriendInMultiplayer;
pub use crate::natives::client::network_is_friend_in_same_title as NetworkIsFriendInSameTitle;
pub use crate::natives::client::network_is_friend_index_online as NetworkIsFriendIndexOnline;
pub use crate::natives::client::network_is_friend_online as NetworkIsFriendOnline;
#[doc(hidden)]
pub use crate::natives::client::network_is_friend_handle_online as NetworkIsFriendOnline_2;
pub use crate::natives::client::network_is_game_in_progress as NetworkIsGameInProgress;
pub use crate::natives::client::network_is_gamer_blocked_by_me as NetworkIsGamerBlockedByMe;
pub use crate::natives::client::network_is_gamer_in_my_session as NetworkIsGamerInMySession;
pub use crate::natives::client::network_is_gamer_muted_by_me as NetworkIsGamerMutedByMe;
pub use crate::natives::client::network_is_gamer_talking as NetworkIsGamerTalking;
pub use crate::natives::client::network_is_getting_gamer_status as NetworkIsGettingGamerStatus;
pub use crate::natives::client::network_is_handle_valid as NetworkIsHandleValid;
pub use crate::natives::client::network_is_host as NetworkIsHost;
pub use crate::natives::client::network_is_host_of_this_script as NetworkIsHostOfThisScript;
pub use crate::natives::client::network_is_in_mp_cutscene as NetworkIsInMpCutscene;
pub use crate::natives::client::network_is_in_party as NetworkIsInParty;
pub use crate::natives::client::network_is_in_platform_party as NetworkIsInPlatformParty;
pub use crate::natives::client::network_is_in_platform_party_chat as NetworkIsInPlatformPartyChat;
pub use crate::natives::client::network_is_in_session as NetworkIsInSession;
pub use crate::natives::client::network_is_in_spectator_mode as NetworkIsInSpectatorMode;
pub use crate::natives::client::network_is_in_transition as NetworkIsInTransition;
pub use crate::natives::client::network_is_in_tutorial_session as NetworkIsInTutorialSession;
pub use crate::natives::client::network_is_inactive_profile as NetworkIsInactiveProfile;
pub use crate::natives::client::network_is_local_player_invincible as NetworkIsLocalPlayerInvincible;
pub use crate::natives::client::network_is_local_talking as NetworkIsLocalTalking;
pub use crate::natives::client::network_is_multiplayer_disabled as NetworkIsMultiplayerDisabled;
pub use crate::natives::client::network_is_network_id_a_clone as NetworkIsNetworkIdAClone;
pub use crate::natives::client::network_is_offline_invite_pending as NetworkIsOfflineInvitePending;
pub use crate::natives::client::network_is_participant_active as NetworkIsParticipantActive;
pub use crate::natives::client::network_is_party_member as NetworkIsPartyMember;
pub use crate::natives::client::network_is_pending_friend as NetworkIsPendingFriend;
pub use crate::natives::client::network_is_player_a_participant as NetworkIsPlayerAParticipant;
pub use crate::natives::client::network_is_player_a_participant_on_script as NetworkIsPlayerAParticipantOnScript;
pub use crate::natives::client::network_is_player_active as NetworkIsPlayerActive;
#[doc(hidden)]
pub use crate::natives::client::network_session_join_invite as NetworkIsPlayerAnimationDrawingSynchronized;
pub use crate::natives::client::network_is_player_blocked_by_me as NetworkIsPlayerBlockedByMe;
pub use crate::natives::client::network_is_player_concealed as NetworkIsPlayerConcealed;
pub use crate::natives::client::network_is_player_connected as NetworkIsPlayerConnected;
pub use crate::natives::client::network_is_player_equal_to_index as NetworkIsPlayerEqualToIndex;
pub use crate::natives::client::network_is_player_fading as NetworkIsPlayerFading;
pub use crate::natives::client::network_is_player_in_mp_cutscene as NetworkIsPlayerInMpCutscene;
#[doc(hidden)]
pub use crate::natives::client::trigger_script_crc_check_on_player as NetworkIsPlayerInScript;
pub use crate::natives::client::network_is_player_muted_by_me as NetworkIsPlayerMutedByMe;
pub use crate::natives::client::network_is_player_talking as NetworkIsPlayerTalking;
pub use crate::natives::client::network_is_psn_available as NetworkIsPsnAvailable;
pub use crate::natives::client::network_is_script_active as NetworkIsScriptActive;
pub use crate::natives::client::network_is_script_active_by_hash as NetworkIsScriptActiveByHash;
pub use crate::natives::client::network_is_session_active as NetworkIsSessionActive;
pub use crate::natives::client::network_is_session_busy as NetworkIsSessionBusy;
pub use crate::natives::client::network_is_session_started as NetworkIsSessionStarted;
pub use crate::natives::client::network_is_signed_in as NetworkIsSignedIn;
pub use crate::natives::client::network_is_signed_online as NetworkIsSignedOnline;
pub use crate::natives::client::network_is_text_chat_active as NetworkIsTextChatActive;
pub use crate::natives::client::network_is_this_script_marked as NetworkIsThisScriptMarked;
pub use crate::natives::client::network_is_transition_busy as NetworkIsTransitionBusy;
pub use crate::natives::client::network_is_transition_closed_crew as NetworkIsTransitionClosedCrew;
pub use crate::natives::client::network_is_transition_closed_friends as NetworkIsTransitionClosedFriends;
pub use crate::natives::client::network_is_transition_host as NetworkIsTransitionHost;
pub use crate::natives::client::network_is_transition_host_from_handle as NetworkIsTransitionHostFromHandle;
pub use crate::natives::client::network_is_transition_matchmaking as NetworkIsTransitionMatchmaking;
pub use crate::natives::client::network_is_transition_open_to_matchmaking as NetworkIsTransitionOpenToMatchmaking;
pub use crate::natives::client::network_is_transition_private as NetworkIsTransitionPrivate;
pub use crate::natives::client::network_is_transition_solo as NetworkIsTransitionSolo;
pub use crate::natives::client::network_is_transition_started as NetworkIsTransitionStarted;
pub use crate::natives::client::network_is_transition_to_game as NetworkIsTransitionToGame;
pub use crate::natives::client::network_is_transition_visibility_locked as NetworkIsTransitionVisibilityLocked;
pub use crate::natives::client::network_is_tunable_cloud_request_pending as NetworkIsTunableCloudRequestPending;
pub use crate::natives::client::network_is_tutorial_session_change_pending as NetworkIsTutorialSessionChangePending;
pub use crate::natives::client::network_join_group_activity as NetworkJoinGroupActivity;
pub use crate::natives::client::network_join_previously_failed_session as NetworkJoinPreviouslyFailedSession;
pub use crate::natives::client::network_join_previously_failed_transition as NetworkJoinPreviouslyFailedTransition;
pub use crate::natives::client::network_join_transition as NetworkJoinTransition;
pub use crate::natives::client::network_launch_transition as NetworkLaunchTransition;
pub use crate::natives::client::network_leave_transition as NetworkLeaveTransition;
pub use crate::natives::client::network_manual_delete_character as NetworkManualDeleteCharacter;
pub use crate::natives::client::network_mark_transition_gamer_as_fully_joined as NetworkMarkTransitionGamerAsFullyJoined;
pub use crate::natives::client::network_member_id_from_gamer_handle as NetworkMemberIdFromGamerHandle;
pub use crate::natives::client::network_money_can_bet as NetworkMoneyCanBet;
pub use crate::natives::client::network_open_transition_matchmaking as NetworkOpenTransitionMatchmaking;
pub use crate::natives::client::network_override_chat_restrictions as NetworkOverrideChatRestrictions;
pub use crate::natives::client::network_override_clock_milliseconds_per_game_minute as NetworkOverrideClockMillisecondsPerGameMinute;
pub use crate::natives::client::network_override_clock_time as NetworkOverrideClockTime;
pub use crate::natives::client::network_override_coords_and_heading as NetworkOverrideCoordsAndHeading;
pub use crate::natives::client::network_override_receive_restrictions as NetworkOverrideReceiveRestrictions;
pub use crate::natives::client::network_override_receive_restrictions_all as NetworkOverrideReceiveRestrictionsAll;
pub use crate::natives::client::network_override_send_restrictions as NetworkOverrideSendRestrictions;
pub use crate::natives::client::network_override_send_restrictions_all as NetworkOverrideSendRestrictionsAll;
pub use crate::natives::client::network_override_team_restrictions as NetworkOverrideTeamRestrictions;
pub use crate::natives::client::network_override_transition_chat as NetworkOverrideTransitionChat;
pub use crate::natives::client::network_pay_employee_wage as NetworkPayEmployeeWage;
pub use crate::natives::client::network_pay_match_entry_fee as NetworkPayMatchEntryFee;
pub use crate::natives::client::network_pay_utility_bill as NetworkPayUtilityBill;
pub use crate::natives::client::network_ped_force_game_state_update as NetworkPedForceGameStateUpdate;
pub use crate::natives::client::network_player_get_cheater_reason as NetworkPlayerGetCheaterReason;
pub use crate::natives::client::network_player_get_name as NetworkPlayerGetName;
#[doc(hidden)]
pub use crate::natives::client::network_player_get_userid as NetworkPlayerGetUserId;
pub use crate::natives::client::network_player_get_userid as NetworkPlayerGetUserid;
pub use crate::natives::client::network_player_has_headset as NetworkPlayerHasHeadset;
pub use crate::natives::client::network_player_id_to_int as NetworkPlayerIdToInt;
pub use crate::natives::client::network_player_index_is_cheater as NetworkPlayerIndexIsCheater;
pub use crate::natives::client::network_player_is_badsport as NetworkPlayerIsBadsport;
pub use crate::natives::client::network_player_is_cheater as NetworkPlayerIsCheater;
#[doc(hidden)]
pub use crate::natives::client::network_clan_service_is_valid as NetworkPlayerIsInClan;
pub use crate::natives::client::network_player_is_rockstar_dev as NetworkPlayerIsRockstarDev;
#[doc(hidden)]
pub use crate::natives::client::network_player_get_cheater_reason as NetworkPlayerIsUnk;
#[doc(hidden)]
pub use crate::natives::client::network_player_index_is_cheater as NetworkPlayerSomething;
pub use crate::natives::client::network_query_respawn_results as NetworkQueryRespawnResults;
pub use crate::natives::client::network_queue_gamer_for_status as NetworkQueueGamerForStatus;
pub use crate::natives::client::network_quit_mp_to_desktop as NetworkQuitMpToDesktop;
pub use crate::natives::client::network_receive_player_jobshare_cash as NetworkReceivePlayerJobshareCash;
pub use crate::natives::client::network_refund_cash as NetworkRefundCash;
pub use crate::natives::client::network_register_entity_as_networked as NetworkRegisterEntityAsNetworked;
pub use crate::natives::client::network_register_host_broadcast_variables as NetworkRegisterHostBroadcastVariables;
pub use crate::natives::client::network_register_player_broadcast_variables as NetworkRegisterPlayerBroadcastVariables;
pub use crate::natives::client::network_register_tunable_bool_hash as NetworkRegisterTunableBoolHash;
pub use crate::natives::client::network_register_tunable_float_hash as NetworkRegisterTunableFloatHash;
pub use crate::natives::client::network_register_tunable_int_hash as NetworkRegisterTunableIntHash;
pub use crate::natives::client::network_remove_all_transition_invite as NetworkRemoveAllTransitionInvite;
pub use crate::natives::client::network_remove_entity_area as NetworkRemoveEntityArea;
pub use crate::natives::client::network_remove_presence_invite as NetworkRemovePresenceInvite;
pub use crate::natives::client::network_remove_transition_invite as NetworkRemoveTransitionInvite;
pub use crate::natives::client::network_report_myself as NetworkReportMyself;
pub use crate::natives::client::network_request_cloud_background_scripts as NetworkRequestCloudBackgroundScripts;
pub use crate::natives::client::network_request_cloud_tunables as NetworkRequestCloudTunables;
pub use crate::natives::client::network_request_control_of_door as NetworkRequestControlOfDoor;
pub use crate::natives::client::network_request_control_of_entity as NetworkRequestControlOfEntity;
pub use crate::natives::client::network_request_control_of_network_id as NetworkRequestControlOfNetworkId;
pub use crate::natives::client::network_reset_body_tracker as NetworkResetBodyTracker;
pub use crate::natives::client::network_respawn_coords as NetworkRespawnCoords;
pub use crate::natives::client::network_resurrect_local_player as NetworkResurrectLocalPlayer;
pub use crate::natives::client::network_rival_delivery_completed as NetworkRivalDeliveryCompleted;
#[doc(hidden)]
pub use crate::natives::client::network_session_set_matchmaking_group as NetworkSctvSlots;
pub use crate::natives::client::network_seed_random_number_generator as NetworkSeedRandomNumberGenerator;
pub use crate::natives::client::network_send_invite_via_presence as NetworkSendInviteViaPresence;
#[doc(hidden)]
pub use crate::natives::client::network_send_invite_via_presence as NetworkSendPresenceInvite;
pub use crate::natives::client::network_send_presence_transition_invite as NetworkSendPresenceTransitionInvite;
pub use crate::natives::client::network_send_text_message as NetworkSendTextMessage;
pub use crate::natives::client::network_send_transition_gamer_instruction as NetworkSendTransitionGamerInstruction;
pub use crate::natives::client::network_session_activity_quickmatch as NetworkSessionActivityQuickmatch;
pub use crate::natives::client::network_session_add_active_matchmaking_group as NetworkSessionAddActiveMatchmakingGroup;
#[doc(hidden)]
pub use crate::natives::client::network_session_get_kick_vote as NetworkSessionArePlayersVotingToKick;
pub use crate::natives::client::network_session_block_join_requests as NetworkSessionBlockJoinRequests;
pub use crate::natives::client::network_session_cancel_invite as NetworkSessionCancelInvite;
pub use crate::natives::client::network_session_change_slots as NetworkSessionChangeSlots;
pub use crate::natives::client::network_session_crew_matchmaking as NetworkSessionCrewMatchmaking;
pub use crate::natives::client::network_session_end as NetworkSessionEnd;
pub use crate::natives::client::network_session_enter as NetworkSessionEnter;
pub use crate::natives::client::network_session_force_cancel_invite as NetworkSessionForceCancelInvite;
pub use crate::natives::client::network_session_friend_matchmaking as NetworkSessionFriendMatchmaking;
pub use crate::natives::client::network_session_get_inviter as NetworkSessionGetInviter;
pub use crate::natives::client::network_session_get_kick_vote as NetworkSessionGetKickVote;
pub use crate::natives::client::network_session_get_matchmaking_group_free as NetworkSessionGetMatchmakingGroupFree;
pub use crate::natives::client::network_session_get_private_slots as NetworkSessionGetPrivateSlots;
#[doc(hidden)]
pub use crate::natives::client::network_session_get_matchmaking_group_free as NetworkSessionGetUnk;
pub use crate::natives::client::network_session_host as NetworkSessionHost;
pub use crate::natives::client::network_session_host_closed as NetworkSessionHostClosed;
pub use crate::natives::client::network_session_host_friends_only as NetworkSessionHostFriendsOnly;
pub use crate::natives::client::network_session_host_single_player as NetworkSessionHostSinglePlayer;
#[doc(hidden)]
pub use crate::natives::client::network_session_validate_join as NetworkSessionHosted;
pub use crate::natives::client::network_session_is_closed_crew as NetworkSessionIsClosedCrew;
pub use crate::natives::client::network_session_is_closed_friends as NetworkSessionIsClosedFriends;
pub use crate::natives::client::network_session_is_in_voice_session as NetworkSessionIsInVoiceSession;
#[doc(hidden)]
pub use crate::natives::client::network_session_get_kick_vote as NetworkSessionIsPlayerVotedToKick;
pub use crate::natives::client::network_session_is_private as NetworkSessionIsPrivate;
pub use crate::natives::client::network_session_is_solo as NetworkSessionIsSolo;
pub use crate::natives::client::network_session_is_visible as NetworkSessionIsVisible;
pub use crate::natives::client::network_session_is_voice_session_busy as NetworkSessionIsVoiceSessionBusy;
pub use crate::natives::client::network_session_join_invite as NetworkSessionJoinInvite;
pub use crate::natives::client::network_session_kick_player as NetworkSessionKickPlayer;
pub use crate::natives::client::network_session_leave_single_player as NetworkSessionLeaveSinglePlayer;
pub use crate::natives::client::network_session_mark_visible as NetworkSessionMarkVisible;
pub use crate::natives::client::network_session_set_matchmaking_group as NetworkSessionSetMatchmakingGroup;
pub use crate::natives::client::network_session_set_matchmaking_group_max as NetworkSessionSetMatchmakingGroupMax;
pub use crate::natives::client::network_session_set_matchmaking_mental_state as NetworkSessionSetMatchmakingMentalState;
pub use crate::natives::client::network_session_set_matchmaking_property_id as NetworkSessionSetMatchmakingPropertyId;
#[doc(hidden)]
pub use crate::natives::client::network_session_set_matchmaking_group_max as NetworkSessionSetMaxPlayers;
pub use crate::natives::client::network_session_validate_join as NetworkSessionValidateJoin;
pub use crate::natives::client::network_session_voice_connect_to_player as NetworkSessionVoiceConnectToPlayer;
pub use crate::natives::client::network_session_voice_host as NetworkSessionVoiceHost;
pub use crate::natives::client::network_session_voice_leave as NetworkSessionVoiceLeave;
pub use crate::natives::client::network_session_voice_respond_to_request as NetworkSessionVoiceRespondToRequest;
pub use crate::natives::client::network_session_voice_set_timeout as NetworkSessionVoiceSetTimeout;
pub use crate::natives::client::network_session_was_invited as NetworkSessionWasInvited;
pub use crate::natives::client::network_set_activity_player_max as NetworkSetActivityPlayerMax;
pub use crate::natives::client::network_set_activity_spectator as NetworkSetActivitySpectator;
pub use crate::natives::client::network_set_activity_spectator_max as NetworkSetActivitySpectatorMax;
pub use crate::natives::client::network_set_choice_migrate_options as NetworkSetChoiceMigrateOptions;
pub use crate::natives::client::network_set_current_data_manager_handle as NetworkSetCurrentDataManagerHandle;
pub use crate::natives::client::network_set_current_mission_id as NetworkSetCurrentMissionId;
pub use crate::natives::client::network_set_current_spawn_setting as NetworkSetCurrentSpawnSetting;
pub use crate::natives::client::network_set_currently_selected_gamer_handle_from_invite_menu as NetworkSetCurrentlySelectedGamerHandleFromInviteMenu;
pub use crate::natives::client::network_set_entity_can_blend as NetworkSetEntityCanBlend;
pub use crate::natives::client::network_set_entity_ghosted_with_owner as NetworkSetEntityGhostedWithOwner;
pub use crate::natives::client::network_set_entity_invisible_to_network as NetworkSetEntityInvisibleToNetwork;
#[doc(hidden)]
pub use crate::natives::client::network_set_entity_invisible_to_network as NetworkSetEntityVisibleToNetwork;
pub use crate::natives::client::network_set_friendly_fire_option as NetworkSetFriendlyFireOption;
pub use crate::natives::client::network_set_gamer_invited_to_transition as NetworkSetGamerInvitedToTransition;
pub use crate::natives::client::network_set_in_free_cam_mode as NetworkSetInFreeCamMode;
pub use crate::natives::client::network_set_in_mp_cutscene as NetworkSetInMpCutscene;
pub use crate::natives::client::network_set_in_spectator_mode as NetworkSetInSpectatorMode;
pub use crate::natives::client::network_set_in_spectator_mode_extended as NetworkSetInSpectatorModeExtended;
pub use crate::natives::client::network_set_invite_on_call_for_invite_menu as NetworkSetInviteOnCallForInviteMenu;
#[doc(hidden)]
pub use crate::natives::client::network_session_voice_respond_to_request as NetworkSetKeepFocuspoint;
pub use crate::natives::client::network_set_local_player_invincible_time as NetworkSetLocalPlayerInvincibleTime;
pub use crate::natives::client::network_set_local_player_sync_look_at as NetworkSetLocalPlayerSyncLookAt;
pub use crate::natives::client::network_set_mission_finished as NetworkSetMissionFinished;
#[doc(hidden)]
pub use crate::natives::client::network_use_high_precision_blending as NetworkSetNetworkIdDynamic;
pub use crate::natives::client::network_set_no_spectator_chat as NetworkSetNoSpectatorChat;
pub use crate::natives::client::network_set_object_force_static_blend as NetworkSetObjectForceStaticBlend;
pub use crate::natives::client::network_set_override_spectator_mode as NetworkSetOverrideSpectatorMode;
pub use crate::natives::client::network_set_player_is_passive as NetworkSetPlayerIsPassive;
pub use crate::natives::client::network_set_property_id as NetworkSetPropertyId;
pub use crate::natives::client::network_set_rich_presence as NetworkSetRichPresence;
pub use crate::natives::client::network_set_rich_presence_string as NetworkSetRichPresenceString;
#[doc(hidden)]
pub use crate::natives::client::network_set_rich_presence_string as NetworkSetRichPresence_2;
pub use crate::natives::client::network_set_script_is_safe_for_network_game as NetworkSetScriptIsSafeForNetworkGame;
pub use crate::natives::client::network_set_script_ready_for_events as NetworkSetScriptReadyForEvents;
pub use crate::natives::client::network_set_talker_proximity as NetworkSetTalkerProximity;
pub use crate::natives::client::network_set_team_only_chat as NetworkSetTeamOnlyChat;
pub use crate::natives::client::network_set_this_script_is_network_script as NetworkSetThisScriptIsNetworkScript;
#[doc(hidden)]
pub use crate::natives::client::network_is_this_script_marked as NetworkSetThisScriptMarked;
pub use crate::natives::client::network_set_transition_activity_id as NetworkSetTransitionActivityId;
pub use crate::natives::client::network_set_transition_creator_handle as NetworkSetTransitionCreatorHandle;
pub use crate::natives::client::network_set_transition_visibility_lock as NetworkSetTransitionVisibilityLock;
pub use crate::natives::client::network_set_vehicle_test_drive as NetworkSetVehicleTestDrive;
pub use crate::natives::client::network_set_vehicle_wheels_destructible as NetworkSetVehicleWheelsDestructible;
pub use crate::natives::client::network_set_voice_active as NetworkSetVoiceActive;
pub use crate::natives::client::network_set_voice_channel as NetworkSetVoiceChannel;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_basket_add_item as NetworkShopBasketAddItem;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_basket_apply_server_data as NetworkShopBasketApplyServerData;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_basket_end as NetworkShopBasketEnd;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_basket_is_full as NetworkShopBasketIsFull;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_basket_start as NetworkShopBasketStart;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_begin_service as NetworkShopBeginService;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_transfer_cash_set_telemetry_nonce_seed as NetworkShopCashTransferSetTelemetryNonceSeed;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_checkout_start as NetworkShopCheckoutStart;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_delete_set_telemetry_nonce_seed as NetworkShopDeleteSetTelemetryNonceSeed;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_catalog_item_exists as NetworkShopDoesItemExist;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_catalog_item_exists_hash as NetworkShopDoesItemExistHash;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_end_service as NetworkShopEndService;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_get_price as NetworkShopGetPrice;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_is_session_refresh_pending as NetworkShopGetTransactionsDisabled;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_is_session_valid as NetworkShopGetTransactionsEnabledForCharacter;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_catalog_item_exists as NetworkShopIsItemUnlocked;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_catalog_item_exists_hash as NetworkShopIsItemUnlockedHash;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_session_apply_received_data as NetworkShopSessionApplyReceivedData;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_set_telemetry_nonce_seed as NetworkShopSetTelemetryNonceSeed;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_start_session as NetworkShopStartSession;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_end_service as NetworkShopTerminateService;
pub use crate::natives::client::network_should_show_connectivity_troubleshooting as NetworkShouldShowConnectivityTroubleshooting;
pub use crate::natives::client::network_show_profile_ui as NetworkShowProfileUi;
pub use crate::natives::client::network_spent_ammo_drop as NetworkSpentAmmoDrop;
pub use crate::natives::client::network_spent_arcade_game as NetworkSpentArcadeGame;
pub use crate::natives::client::network_spent_arcade_generic as NetworkSpentArcadeGeneric;
pub use crate::natives::client::network_spent_arena_join_spectator as NetworkSpentArenaJoinSpectator;
pub use crate::natives::client::network_spent_arena_premium as NetworkSpentArenaPremium;
pub use crate::natives::client::network_spent_arena_spectator_box as NetworkSpentArenaSpectatorBox;
pub use crate::natives::client::network_spent_arrest_bail as NetworkSpentArrestBail;
pub use crate::natives::client::network_spent_autoshop_modifications as NetworkSpentAutoshopModifications;
pub use crate::natives::client::network_spent_autoshop_property_utility_fee as NetworkSpentAutoshopPropertyUtilityFee;
pub use crate::natives::client::network_spent_ba_service as NetworkSpentBaService;
pub use crate::natives::client::network_spent_ballistic_equipment as NetworkSpentBallisticEquipment;
pub use crate::natives::client::network_spent_bank_interest as NetworkSpentBankInterest;
pub use crate::natives::client::network_spent_beach_party_generic as NetworkSpentBeachPartyGeneric;
pub use crate::natives::client::network_spent_betting as NetworkSpentBetting;
pub use crate::natives::client::network_spent_bike_shop_modify as NetworkSpentBikeShopModify;
pub use crate::natives::client::network_spent_boat_pickup as NetworkSpentBoatPickup;
pub use crate::natives::client::network_spent_boss as NetworkSpentBoss;
pub use crate::natives::client::network_spent_bounty as NetworkSpentBounty;
pub use crate::natives::client::network_spent_bounty_hunter_mission as NetworkSpentBountyHunterMission;
pub use crate::natives::client::network_spent_bull_shark as NetworkSpentBullShark;
pub use crate::natives::client::network_spent_business as NetworkSpentBusiness;
pub use crate::natives::client::network_spent_buy_arena as NetworkSpentBuyArena;
pub use crate::natives::client::network_spent_buy_autoshop as NetworkSpentBuyAutoshop;
pub use crate::natives::client::network_spent_buy_base as NetworkSpentBuyBase;
pub use crate::natives::client::network_spent_buy_bunker as NetworkSpentBuyBunker;
pub use crate::natives::client::network_spent_buy_casino as NetworkSpentBuyCasino;
pub use crate::natives::client::network_spent_buy_offtheradar as NetworkSpentBuyOfftheradar;
pub use crate::natives::client::network_spent_buy_passive_mode as NetworkSpentBuyPassiveMode;
pub use crate::natives::client::network_spent_buy_reveal_players as NetworkSpentBuyRevealPlayers;
pub use crate::natives::client::network_spent_buy_tiltrotor as NetworkSpentBuyTiltrotor;
pub use crate::natives::client::network_spent_buy_truck as NetworkSpentBuyTruck;
pub use crate::natives::client::network_spent_buy_wantedlevel as NetworkSpentBuyWantedlevel;
pub use crate::natives::client::network_spent_call_player as NetworkSpentCallPlayer;
pub use crate::natives::client::network_spent_carclub as NetworkSpentCarclub;
pub use crate::natives::client::network_spent_carclub_membership as NetworkSpentCarclubMembership;
pub use crate::natives::client::network_spent_carclub_takeover as NetworkSpentCarclubTakeover;
pub use crate::natives::client::network_spent_cargo_sourcing as NetworkSpentCargoSourcing;
pub use crate::natives::client::network_spent_carwash as NetworkSpentCarwash;
pub use crate::natives::client::network_spent_cash_drop as NetworkSpentCashDrop;
pub use crate::natives::client::network_spent_casino_club_generic as NetworkSpentCasinoClubGeneric;
pub use crate::natives::client::network_spent_casino_generic as NetworkSpentCasinoGeneric;
pub use crate::natives::client::network_spent_casino_heist as NetworkSpentCasinoHeist;
pub use crate::natives::client::network_spent_casino_heist_skip_mission as NetworkSpentCasinoHeistSkipMission;
pub use crate::natives::client::network_spent_casino_membership as NetworkSpentCasinoMembership;
pub use crate::natives::client::network_spent_cinema as NetworkSpentCinema;
pub use crate::natives::client::network_spent_employ_assassins as NetworkSpentEmployAssassins;
pub use crate::natives::client::network_spent_from_bank as NetworkSpentFromBank;
pub use crate::natives::client::network_spent_from_rockstar as NetworkSpentFromRockstar;
pub use crate::natives::client::network_spent_gangops_cannon as NetworkSpentGangopsCannon;
pub use crate::natives::client::network_spent_gangops_start_mission as NetworkSpentGangopsStartMission;
pub use crate::natives::client::network_spent_gangops_start_strand as NetworkSpentGangopsStartStrand;
pub use crate::natives::client::network_spent_gangops_trip_skip as NetworkSpentGangopsTripSkip;
pub use crate::natives::client::network_spent_gunrunning_contact_service as NetworkSpentGunrunningContactService;
pub use crate::natives::client::network_spent_hangar_staff_charges as NetworkSpentHangarStaffCharges;
pub use crate::natives::client::network_spent_hangar_utility_charges as NetworkSpentHangarUtilityCharges;
pub use crate::natives::client::network_spent_heli_pickup as NetworkSpentHeliPickup;
pub use crate::natives::client::network_spent_hire_mercenary as NetworkSpentHireMercenary;
pub use crate::natives::client::network_spent_hire_mugger as NetworkSpentHireMugger;
pub use crate::natives::client::network_spent_holdups as NetworkSpentHoldups;
pub use crate::natives::client::network_spent_im_ability as NetworkSpentImAbility;
pub use crate::natives::client::network_spent_import_export_repair as NetworkSpentImportExportRepair;
pub use crate::natives::client::network_spent_in_stripclub as NetworkSpentInStripclub;
pub use crate::natives::client::network_spent_island_heist as NetworkSpentIslandHeist;
pub use crate::natives::client::network_spent_job_skip as NetworkSpentJobSkip;
pub use crate::natives::client::network_spent_jukebox as NetworkSpentJukebox;
pub use crate::natives::client::network_spent_make_it_rain as NetworkSpentMakeItRain;
pub use crate::natives::client::network_spent_move_yacht as NetworkSpentMoveYacht;
pub use crate::natives::client::network_spent_nightclub_bar_drink as NetworkSpentNightclubBarDrink;
pub use crate::natives::client::network_spent_nightclub_entry_fee as NetworkSpentNightclubEntryFee;
pub use crate::natives::client::network_spent_no_cops as NetworkSpentNoCops;
pub use crate::natives::client::network_spent_order_bodyguard_vehicle as NetworkSpentOrderBodyguardVehicle;
pub use crate::natives::client::network_spent_order_warehouse_vehicle as NetworkSpentOrderWarehouseVehicle;
pub use crate::natives::client::network_spent_pa_service_dancer as NetworkSpentPaServiceDancer;
pub use crate::natives::client::network_spent_pa_service_heli_pickup as NetworkSpentPaServiceHeliPickup;
pub use crate::natives::client::network_spent_pay_boss as NetworkSpentPayBoss;
pub use crate::natives::client::network_spent_pay_goon as NetworkSpentPayGoon;
pub use crate::natives::client::network_spent_pay_vehicle_insurance_premium as NetworkSpentPayVehicleInsurancePremium;
pub use crate::natives::client::network_spent_player_healthcare as NetworkSpentPlayerHealthcare;
pub use crate::natives::client::network_spent_prostitutes as NetworkSpentProstitutes;
pub use crate::natives::client::network_spent_purchase_hangar as NetworkSpentPurchaseHangar;
pub use crate::natives::client::network_spent_purchase_warehouse as NetworkSpentPurchaseWarehouse;
pub use crate::natives::client::network_spent_rdrhatchet_bonus as NetworkSpentRdrhatchetBonus;
pub use crate::natives::client::network_spent_rehire_dj as NetworkSpentRehireDj;
pub use crate::natives::client::network_spent_rename_organization as NetworkSpentRenameOrganization;
pub use crate::natives::client::network_spent_request_heist as NetworkSpentRequestHeist;
pub use crate::natives::client::network_spent_request_job as NetworkSpentRequestJob;
pub use crate::natives::client::network_spent_robbed_by_mugger as NetworkSpentRobbedByMugger;
pub use crate::natives::client::network_spent_sales_display as NetworkSpentSalesDisplay;
pub use crate::natives::client::network_spent_spin_the_wheel_payment as NetworkSpentSpinTheWheelPayment;
pub use crate::natives::client::network_spent_submarine as NetworkSpentSubmarine;
pub use crate::natives::client::network_spent_taxi as NetworkSpentTaxi;
pub use crate::natives::client::network_spent_telescope as NetworkSpentTelescope;
pub use crate::natives::client::network_spent_upgrade_arena as NetworkSpentUpgradeArena;
pub use crate::natives::client::network_spent_upgrade_autoshop as NetworkSpentUpgradeAutoshop;
pub use crate::natives::client::network_spent_upgrade_base as NetworkSpentUpgradeBase;
pub use crate::natives::client::network_spent_upgrade_bunker as NetworkSpentUpgradeBunker;
pub use crate::natives::client::network_spent_upgrade_casino as NetworkSpentUpgradeCasino;
pub use crate::natives::client::network_spent_upgrade_hangar as NetworkSpentUpgradeHangar;
pub use crate::natives::client::network_spent_upgrade_sub as NetworkSpentUpgradeSub;
pub use crate::natives::client::network_spent_upgrade_tiltrotor as NetworkSpentUpgradeTiltrotor;
pub use crate::natives::client::network_spent_upgrade_truck as NetworkSpentUpgradeTruck;
pub use crate::natives::client::network_spent_vehicle_export_mods as NetworkSpentVehicleExportMods;
pub use crate::natives::client::network_spent_vehicle_requested as NetworkSpentVehicleRequested;
pub use crate::natives::client::network_spent_vip_utility_charges as NetworkSpentVipUtilityCharges;
pub use crate::natives::client::network_spent_wager as NetworkSpentWager;
pub use crate::natives::client::network_start_respawn_search_for_player as NetworkStartRespawnSearchForPlayer;
pub use crate::natives::client::network_start_respawn_search_in_angled_area_for_player as NetworkStartRespawnSearchInAngledAreaForPlayer;
pub use crate::natives::client::network_start_solo_tutorial_session as NetworkStartSoloTutorialSession;
pub use crate::natives::client::network_start_synchronised_scene as NetworkStartSynchronisedScene;
pub use crate::natives::client::network_start_user_content_permissions_check as NetworkStartUserContentPermissionsCheck;
pub use crate::natives::client::network_stop_load_scene as NetworkStopLoadScene;
pub use crate::natives::client::network_stop_synchronised_scene as NetworkStopSynchronisedScene;
pub use crate::natives::client::network_suppress_invite as NetworkSuppressInvite;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_transfer_bank_to_wallet as NetworkTransferBankToWallet;
#[doc(hidden)]
pub use crate::natives::client::net_gameserver_transfer_wallet_to_bank as NetworkTransferWalletToBank;
pub use crate::natives::client::network_transition_track as NetworkTransitionTrack;
pub use crate::natives::client::network_try_access_tunable_bool_hash as NetworkTryAccessTunableBoolHash;
pub use crate::natives::client::network_ugc_nav as NetworkUgcNav;
#[doc(hidden)]
pub use crate::natives::client::network_get_local_scene_from_network_id as NetworkUnlinkNetworkedSynchronisedScene;
pub use crate::natives::client::network_unregister_networked_entity as NetworkUnregisterNetworkedEntity;
pub use crate::natives::client::network_update_load_scene as NetworkUpdateLoadScene;
pub use crate::natives::client::network_update_player_scars as NetworkUpdatePlayerScars;
pub use crate::natives::client::network_use_high_precision_blending as NetworkUseHighPrecisionBlending;
pub use crate::natives::client::network_use_high_precision_vehicle_blending as NetworkUseHighPrecisionVehicleBlending;
pub use crate::natives::client::network_use_logarithmic_blending_this_frame as NetworkUseLogarithmicBlendingThisFrame;
#[doc(hidden)]
pub use crate::natives::client::network_session_voice_connect_to_player as NetworkVoiceConnectToPlayer;
#[doc(hidden)]
pub use crate::natives::client::network_find_gamers_in_crew as NetworkXAffectsGamers;
pub use crate::natives::client::new_load_scene_start as NewLoadSceneStart;
pub use crate::natives::client::new_load_scene_start_sphere as NewLoadSceneStartSphere;
pub use crate::natives::client::new_load_scene_stop as NewLoadSceneStop;
pub use crate::natives::client::next_onscreen_keyboard_result_will_display_using_these_fonts as NextOnscreenKeyboardResultWillDisplayUsingTheseFonts;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_crewtag as NotificationSendApartmentInvite;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_crewtag_with_game_name as NotificationSendClanInvite;
#[doc(hidden)]
pub use crate::natives::client::has_cloud_requests_finished as Nullify;
pub use crate::natives::client::obj_to_net as ObjToNet;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_deactivate_context as ObjectDecalToggle;
#[doc(hidden)]
pub use crate::natives::client::datadict_create_array as ObjectValueAddArray;
#[doc(hidden)]
pub use crate::natives::client::datadict_set_bool as ObjectValueAddBoolean;
#[doc(hidden)]
pub use crate::natives::client::datadict_set_float as ObjectValueAddFloat;
#[doc(hidden)]
pub use crate::natives::client::datadict_set_int as ObjectValueAddInteger;
#[doc(hidden)]
pub use crate::natives::client::datadict_create_dict as ObjectValueAddObject;
#[doc(hidden)]
pub use crate::natives::client::datadict_set_string as ObjectValueAddString;
#[doc(hidden)]
pub use crate::natives::client::datadict_set_vector as ObjectValueAddVector3;
#[doc(hidden)]
pub use crate::natives::client::datadict_get_array as ObjectValueGetArray;
#[doc(hidden)]
pub use crate::natives::client::datadict_get_bool as ObjectValueGetBoolean;
#[doc(hidden)]
pub use crate::natives::client::datadict_get_float as ObjectValueGetFloat;
#[doc(hidden)]
pub use crate::natives::client::datadict_get_int as ObjectValueGetInteger;
#[doc(hidden)]
pub use crate::natives::client::datadict_get_dict as ObjectValueGetObject;
#[doc(hidden)]
pub use crate::natives::client::datadict_get_string as ObjectValueGetString;
#[doc(hidden)]
pub use crate::natives::client::datadict_get_type as ObjectValueGetType;
#[doc(hidden)]
pub use crate::natives::client::datadict_get_vector as ObjectValueGetVector3;
pub use crate::natives::client::on_enter_mp as OnEnterMp;
pub use crate::natives::client::on_enter_sp as OnEnterSp;
pub use crate::natives::client::onesync_enable_remote_attachment_sanitization as OnesyncEnableRemoteAttachmentSanitization;
pub use crate::natives::client::open_bomb_bay_doors as OpenBombBayDoors;
pub use crate::natives::client::open_commerce_store as OpenCommerceStore;
pub use crate::natives::client::open_online_policies_menu as OpenOnlinePoliciesMenu;
pub use crate::natives::client::open_patrol_route as OpenPatrolRoute;
pub use crate::natives::client::open_reportugc_menu as OpenReportugcMenu;
pub use crate::natives::client::open_sequence_task as OpenSequenceTask;
pub use crate::natives::client::open_social_club_menu as OpenSocialClubMenu;
#[doc(hidden)]
pub use crate::natives::client::open_bomb_bay_doors as OpenVehicleBombBay;
pub use crate::natives::client::ordered_boss_vehicle as OrderedBossVehicle;
pub use crate::natives::client::override_cam_spline_motion_blur as OverrideCamSplineMotionBlur;
pub use crate::natives::client::override_cam_spline_velocity as OverrideCamSplineVelocity;
#[doc(hidden)]
pub use crate::natives::client::patch_decal_diffuse_map as OverrideDecalTexture;
pub use crate::natives::client::override_interior_smoke_end as OverrideInteriorSmokeEnd;
pub use crate::natives::client::override_interior_smoke_level as OverrideInteriorSmokeLevel;
pub use crate::natives::client::override_interior_smoke_name as OverrideInteriorSmokeName;
pub use crate::natives::client::override_lodscale_this_frame as OverrideLodscaleThisFrame;
pub use crate::natives::client::override_microphone_settings as OverrideMicrophoneSettings;
pub use crate::natives::client::override_multiplayer_chat_colour as OverrideMultiplayerChatColour;
pub use crate::natives::client::override_multiplayer_chat_prefix as OverrideMultiplayerChatPrefix;
pub use crate::natives::client::override_ped_badge_texture as OverridePedBadgeTexture;
pub use crate::natives::client::override_peds_can_stand_on_top_flag as OverridePedsCanStandOnTopFlag;
pub use crate::natives::client::override_peds_use_default_drive_by_clipset as OverridePedsUseDefaultDriveByClipset;
pub use crate::natives::client::override_player_ground_material as OverridePlayerGroundMaterial;
pub use crate::natives::client::override_pop_groups as OverridePopGroups;
pub use crate::natives::client::override_popschedule_vehicle_model as OverridePopscheduleVehicleModel;
pub use crate::natives::client::override_reaction_to_vehicle_siren as OverrideReactionToVehicleSiren;
pub use crate::natives::client::override_save_house as OverrideSaveHouse;
pub use crate::natives::client::override_trevor_rage as OverrideTrevorRage;
pub use crate::natives::client::override_underwater_stream as OverrideUnderwaterStream;
pub use crate::natives::client::override_veh_horn as OverrideVehHorn;
pub use crate::natives::client::override_vehicle_peds_can_stand_on_top_flag as OverrideVehiclePedsCanStandOnTopFlag;
pub use crate::natives::client::participant_id as ParticipantId;
pub use crate::natives::client::participant_id_to_int as ParticipantIdToInt;
pub use crate::natives::client::pass_keyboard_input_to_scaleform as PassKeyboardInputToScaleform;
pub use crate::natives::client::patch_decal_diffuse_map as PatchDecalDiffuseMap;
pub use crate::natives::client::pause_clock as PauseClock;
pub use crate::natives::client::pause_death_arrest_restart as PauseDeathArrestRestart;
pub use crate::natives::client::pause_menu_activate_context as PauseMenuActivateContext;
pub use crate::natives::client::pause_menu_deactivate_context as PauseMenuDeactivateContext;
pub use crate::natives::client::pause_menu_disable_busyspinner as PauseMenuDisableBusyspinner;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_get_mouse_hover_index as PauseMenuGetIndexOfMouseHoveredSlot;
pub use crate::natives::client::pause_menu_get_mouse_hover_index as PauseMenuGetMouseHoverIndex;
pub use crate::natives::client::pause_menu_get_mouse_hover_unique_id as PauseMenuGetMouseHoverUniqueId;
#[doc(hidden)]
pub use crate::natives::client::pause_menu_get_mouse_hover_unique_id as PauseMenuGetUniqueIdOfMouseHoveredSlot;
pub use crate::natives::client::pause_menu_is_context_active as PauseMenuIsContextActive;
pub use crate::natives::client::pause_menu_is_context_menu_active as PauseMenuIsContextMenuActive;
pub use crate::natives::client::pause_menu_redraw_instructional_buttons as PauseMenuRedrawInstructionalButtons;
pub use crate::natives::client::pause_menu_set_busy_spinner as PauseMenuSetBusySpinner;
pub use crate::natives::client::pause_menu_set_warn_on_tab_change as PauseMenuSetWarnOnTabChange;
pub use crate::natives::client::pause_menuception_go_deeper as PauseMenuceptionGoDeeper;
pub use crate::natives::client::pause_menuception_the_kick as PauseMenuceptionTheKick;
pub use crate::natives::client::pause_playback_recorded_vehicle as PausePlaybackRecordedVehicle;
pub use crate::natives::client::pause_scripted_conversation as PauseScriptedConversation;
pub use crate::natives::client::pause_toggle_fullscreen_map as PauseToggleFullscreenMap;
#[doc(hidden)]
pub use crate::natives::client::disable_screenblur_fade as PausedScreenblurLoaded;
pub use crate::natives::client::ped_has_use_scenario_task as PedHasUseScenarioTask;
#[doc(hidden)]
pub use crate::natives::client::refill_ammo_instantly as PedSkipNextReloading;
pub use crate::natives::client::ped_to_net as PedToNet;
pub use crate::natives::client::pin_interior_in_memory as PinInteriorInMemory;
pub use crate::natives::client::pin_rope_vertex as PinRopeVertex;
pub use crate::natives::client::place_object_on_ground_or_object_properly as PlaceObjectOnGroundOrObjectProperly;
pub use crate::natives::client::place_object_on_ground_properly as PlaceObjectOnGroundProperly;
#[doc(hidden)]
pub use crate::natives::client::place_object_on_ground_or_object_properly as PlaceObjectOnGroundProperly_2;
#[doc(hidden)]
pub use crate::natives::client::play_ped_ambient_speech_native as PlayAmbientSpeech1;
#[doc(hidden)]
pub use crate::natives::client::play_ped_ambient_speech_and_clone_native as PlayAmbientSpeech2;
#[doc(hidden)]
pub use crate::natives::client::play_ambient_speech_from_position_native as PlayAmbientSpeechAtCoords;
pub use crate::natives::client::play_ambient_speech_from_position_native as PlayAmbientSpeechFromPositionNative;
#[doc(hidden)]
pub use crate::natives::client::play_ped_ambient_speech_with_voice_native as PlayAmbientSpeechWithVoice;
pub use crate::natives::client::play_anim_on_running_scenario as PlayAnimOnRunningScenario;
pub use crate::natives::client::play_animal_vocalization as PlayAnimalVocalization;
pub use crate::natives::client::play_bink_movie as PlayBinkMovie;
pub use crate::natives::client::play_cam_anim as PlayCamAnim;
pub use crate::natives::client::play_deferred_sound_frontend as PlayDeferredSoundFrontend;
pub use crate::natives::client::play_end_credits_music as PlayEndCreditsMusic;
pub use crate::natives::client::play_entity_anim as PlayEntityAnim;
pub use crate::natives::client::play_entity_scripted_anim as PlayEntityScriptedAnim;
pub use crate::natives::client::play_facial_anim as PlayFacialAnim;
pub use crate::natives::client::play_mission_complete_audio as PlayMissionCompleteAudio;
pub use crate::natives::client::play_pain as PlayPain;
pub use crate::natives::client::play_ped_ambient_speech_and_clone_native as PlayPedAmbientSpeechAndCloneNative;
pub use crate::natives::client::play_ped_ambient_speech_native as PlayPedAmbientSpeechNative;
pub use crate::natives::client::play_ped_ambient_speech_with_voice_native as PlayPedAmbientSpeechWithVoiceNative;
pub use crate::natives::client::play_ped_ringtone as PlayPedRingtone;
pub use crate::natives::client::play_police_report as PlayPoliceReport;
pub use crate::natives::client::play_sound as PlaySound;
pub use crate::natives::client::play_sound_from_coord as PlaySoundFromCoord;
pub use crate::natives::client::play_sound_from_entity as PlaySoundFromEntity;
pub use crate::natives::client::play_sound_frontend as PlaySoundFrontend;
pub use crate::natives::client::play_stream_from_object as PlayStreamFromObject;
pub use crate::natives::client::play_stream_from_ped as PlayStreamFromPed;
pub use crate::natives::client::play_stream_from_position as PlayStreamFromPosition;
pub use crate::natives::client::play_stream_from_vehicle as PlayStreamFromVehicle;
pub use crate::natives::client::play_stream_frontend as PlayStreamFrontend;
pub use crate::natives::client::play_synchronized_audio_event as PlaySynchronizedAudioEvent;
pub use crate::natives::client::play_synchronized_cam_anim as PlaySynchronizedCamAnim;
pub use crate::natives::client::play_synchronized_entity_anim as PlaySynchronizedEntityAnim;
pub use crate::natives::client::play_synchronized_map_entity_anim as PlaySynchronizedMapEntityAnim;
pub use crate::natives::client::play_tennis_dive_anim as PlayTennisDiveAnim;
pub use crate::natives::client::play_tennis_swing_anim as PlayTennisSwingAnim;
pub use crate::natives::client::play_vehicle_door_close_sound as PlayVehicleDoorCloseSound;
pub use crate::natives::client::play_vehicle_door_open_sound as PlayVehicleDoorOpenSound;
pub use crate::natives::client::player_attach_virtual_bound as PlayerAttachVirtualBound;
pub use crate::natives::client::player_detach_virtual_bound as PlayerDetachVirtualBound;
pub use crate::natives::client::player_id as PlayerId;
pub use crate::natives::client::player_ped_id as PlayerPedId;
pub use crate::natives::client::playstats_acquired_hidden_package as PlaystatsAcquiredHiddenPackage;
pub use crate::natives::client::playstats_activity_done as PlaystatsActivityDone;
#[doc(hidden)]
pub use crate::natives::client::playstats_crate_created as PlaystatsAmbientMissionCrateCreated;
pub use crate::natives::client::playstats_arcadegame as PlaystatsArcadegame;
pub use crate::natives::client::playstats_arena_war_spectator as PlaystatsArenaWarSpectator;
pub use crate::natives::client::playstats_arena_wars_ended as PlaystatsArenaWarsEnded;
pub use crate::natives::client::playstats_award_badsport as PlaystatsAwardBadsport;
pub use crate::natives::client::playstats_award_xp as PlaystatsAwardXp;
pub use crate::natives::client::playstats_background_script_action as PlaystatsBackgroundScriptAction;
pub use crate::natives::client::playstats_ban_alert as PlaystatsBanAlert;
pub use crate::natives::client::playstats_buy_contraband as PlaystatsBuyContraband;
pub use crate::natives::client::playstats_carclub_challenge as PlaystatsCarclubChallenge;
pub use crate::natives::client::playstats_carclub_points as PlaystatsCarclubPoints;
pub use crate::natives::client::playstats_carclub_prize as PlaystatsCarclubPrize;
pub use crate::natives::client::playstats_casino_blackjack as PlaystatsCasinoBlackjack;
pub use crate::natives::client::playstats_casino_blackjack_light as PlaystatsCasinoBlackjackLight;
pub use crate::natives::client::playstats_casino_chip as PlaystatsCasinoChip;
pub use crate::natives::client::playstats_casino_insidetrack as PlaystatsCasinoInsidetrack;
pub use crate::natives::client::playstats_casino_insidetrack_light as PlaystatsCasinoInsidetrackLight;
pub use crate::natives::client::playstats_casino_luckyseven as PlaystatsCasinoLuckyseven;
pub use crate::natives::client::playstats_casino_mission_ended as PlaystatsCasinoMissionEnded;
pub use crate::natives::client::playstats_casino_roulette as PlaystatsCasinoRoulette;
pub use crate::natives::client::playstats_casino_roulette_light as PlaystatsCasinoRouletteLight;
pub use crate::natives::client::playstats_casino_slotmachine as PlaystatsCasinoSlotmachine;
pub use crate::natives::client::playstats_casino_slotmachine_light as PlaystatsCasinoSlotmachineLight;
pub use crate::natives::client::playstats_casino_story_mission_ended as PlaystatsCasinoStoryMissionEnded;
pub use crate::natives::client::playstats_casino_threecardpoker as PlaystatsCasinoThreecardpoker;
pub use crate::natives::client::playstats_casino_threecardpoker_light as PlaystatsCasinoThreecardpokerLight;
pub use crate::natives::client::playstats_change_mc_emblem as PlaystatsChangeMcEmblem;
pub use crate::natives::client::playstats_cheat_applied as PlaystatsCheatApplied;
pub use crate::natives::client::playstats_cloth_change as PlaystatsClothChange;
pub use crate::natives::client::playstats_collectible as PlaystatsCollectible;
pub use crate::natives::client::playstats_copy_rank_into_new_slot as PlaystatsCopyRankIntoNewSlot;
pub use crate::natives::client::playstats_crate_created as PlaystatsCrateCreated;
#[doc(hidden)]
pub use crate::natives::client::playstats_crate_created as PlaystatsCrateCreatedMissionDone;
#[doc(hidden)]
pub use crate::natives::client::playstats_crate_drop_mission_done as PlaystatsCrateDrop;
pub use crate::natives::client::playstats_crate_drop_mission_done as PlaystatsCrateDropMissionDone;
pub use crate::natives::client::playstats_dar_mission_end as PlaystatsDarMissionEnd;
pub use crate::natives::client::playstats_defend_contraband as PlaystatsDefendContraband;
pub use crate::natives::client::playstats_director_mode as PlaystatsDirectorMode;
pub use crate::natives::client::playstats_drone_usage as PlaystatsDroneUsage;
pub use crate::natives::client::playstats_dupe_detection as PlaystatsDupeDetection;
pub use crate::natives::client::playstats_earned_mc_points as PlaystatsEarnedMcPoints;
pub use crate::natives::client::playstats_enter_session_pack as PlaystatsEnterSessionPack;
pub use crate::natives::client::playstats_extra_event as PlaystatsExtraEvent;
pub use crate::natives::client::playstats_friend_activity as PlaystatsFriendActivity;
pub use crate::natives::client::playstats_gunrun_mission_ended as PlaystatsGunrunMissionEnded;
pub use crate::natives::client::playstats_h2_fmprep_end as PlaystatsH2FmprepEnd;
pub use crate::natives::client::playstats_h2_instance_end as PlaystatsH2InstanceEnd;
pub use crate::natives::client::playstats_heist_save_cheat as PlaystatsHeistSaveCheat;
#[doc(hidden)]
pub use crate::natives::client::playstats_hold_up_mission_done as PlaystatsHoldUp;
pub use crate::natives::client::playstats_hold_up_mission_done as PlaystatsHoldUpMissionDone;
pub use crate::natives::client::playstats_idle_kick as PlaystatsIdleKick;
#[doc(hidden)]
pub use crate::natives::client::playstats_import_export_mission_done as PlaystatsImpExp;
pub use crate::natives::client::playstats_import_export_mission_done as PlaystatsImportExportMissionDone;
pub use crate::natives::client::playstats_inventory as PlaystatsInventory;
pub use crate::natives::client::playstats_job_bend as PlaystatsJobBend;
pub use crate::natives::client::playstats_leave_job_chain as PlaystatsLeaveJobChain;
pub use crate::natives::client::playstats_match_started as PlaystatsMatchStarted;
pub use crate::natives::client::playstats_mission_checkpoint as PlaystatsMissionCheckpoint;
pub use crate::natives::client::playstats_mission_over as PlaystatsMissionOver;
pub use crate::natives::client::playstats_mission_started as PlaystatsMissionStarted;
pub use crate::natives::client::playstats_npc_invite as PlaystatsNpcInvite;
pub use crate::natives::client::playstats_oddjob_done as PlaystatsOddjobDone;
pub use crate::natives::client::playstats_passive_mode as PlaystatsPassiveMode;
pub use crate::natives::client::playstats_pegasaircraft as PlaystatsPegasaircraft;
pub use crate::natives::client::playstats_pi_menu_hide_settings as PlaystatsPiMenuHideSettings;
pub use crate::natives::client::playstats_prop_change as PlaystatsPropChange;
pub use crate::natives::client::playstats_quickfix_tool as PlaystatsQuickfixTool;
pub use crate::natives::client::playstats_race_checkpoint as PlaystatsRaceCheckpoint;
#[doc(hidden)]
pub use crate::natives::client::playstats_race_to_point_mission_done as PlaystatsRaceToPoint;
pub use crate::natives::client::playstats_race_to_point_mission_done as PlaystatsRaceToPointMissionDone;
pub use crate::natives::client::playstats_random_mission_done as PlaystatsRandomMissionDone;
pub use crate::natives::client::playstats_rank_up as PlaystatsRankUp;
pub use crate::natives::client::playstats_recover_contraband as PlaystatsRecoverContraband;
pub use crate::natives::client::playstats_robbery_finale as PlaystatsRobberyFinale;
pub use crate::natives::client::playstats_robbery_prep as PlaystatsRobberyPrep;
pub use crate::natives::client::playstats_ros_bet as PlaystatsRosBet;
pub use crate::natives::client::playstats_sell_contraband as PlaystatsSellContraband;
pub use crate::natives::client::playstats_set_join_type as PlaystatsSetJoinType;
pub use crate::natives::client::playstats_shop_item as PlaystatsShopItem;
pub use crate::natives::client::playstats_smug_mission_ended as PlaystatsSmugMissionEnded;
pub use crate::natives::client::playstats_spectator_wheel_spin as PlaystatsSpectatorWheelSpin;
pub use crate::natives::client::playstats_spent_pi_custom_loadout as PlaystatsSpentPiCustomLoadout;
pub use crate::natives::client::playstats_start_offline_mode as PlaystatsStartOfflineMode;
pub use crate::natives::client::playstats_start_tracking_stunts as PlaystatsStartTrackingStunts;
pub use crate::natives::client::playstats_stone_hatchet_end as PlaystatsStoneHatchetEnd;
pub use crate::natives::client::playstats_stop_tracking_stunts as PlaystatsStopTrackingStunts;
#[doc(hidden)]
pub use crate::natives::client::playstats_start_tracking_stunts as PlaystatsStuntPerformedEventAllowTrigger;
#[doc(hidden)]
pub use crate::natives::client::playstats_stop_tracking_stunts as PlaystatsStuntPerformedEventDisallowTrigger;
pub use crate::natives::client::playstats_weapon_mode_change as PlaystatsWeaponModeChange;
pub use crate::natives::client::playstats_website_visited as PlaystatsWebsiteVisited;
pub use crate::natives::client::point_cam_at_coord as PointCamAtCoord;
pub use crate::natives::client::point_cam_at_entity as PointCamAtEntity;
pub use crate::natives::client::point_cam_at_ped_bone as PointCamAtPedBone;
pub use crate::natives::client::pop_out_vehicle_windscreen as PopOutVehicleWindscreen;
#[doc(hidden)]
pub use crate::natives::client::end_scaleform_movie_method_return_value as PopScaleformMovieFunction;
#[doc(hidden)]
pub use crate::natives::client::end_scaleform_movie_method as PopScaleformMovieFunctionVoid;
pub use crate::natives::client::pop_timecycle_modifier as PopTimecycleModifier;
pub use crate::natives::client::populate_now as PopulateNow;
pub use crate::natives::client::pow as Pow;
pub use crate::natives::client::prefetch_srl as PrefetchSrl;
pub use crate::natives::client::preload_busyspinner as PreloadBusyspinner;
pub use crate::natives::client::preload_cloud_hat as PreloadCloudHat;
pub use crate::natives::client::preload_script_conversation as PreloadScriptConversation;
pub use crate::natives::client::preload_script_phone_conversation as PreloadScriptPhoneConversation;
#[doc(hidden)]
pub use crate::natives::client::preload_vehicle_audio_bank as PreloadVehicleAudio;
pub use crate::natives::client::preload_vehicle_audio_bank as PreloadVehicleAudioBank;
pub use crate::natives::client::preload_vehicle_mod as PreloadVehicleMod;
pub use crate::natives::client::prepare_alarm as PrepareAlarm;
pub use crate::natives::client::prepare_light as PrepareLight;
pub use crate::natives::client::prepare_music_event as PrepareMusicEvent;
pub use crate::natives::client::prepare_synchronized_audio_event as PrepareSynchronizedAudioEvent;
pub use crate::natives::client::prepare_synchronized_audio_event_for_scene as PrepareSynchronizedAudioEventForScene;
pub use crate::natives::client::presence_event_updatestat_float as PresenceEventUpdatestatFloat;
pub use crate::natives::client::presence_event_updatestat_int as PresenceEventUpdatestatInt;
pub use crate::natives::client::preset_interior_ambient_cache as PresetInteriorAmbientCache;
pub use crate::natives::client::prevent_collection_of_portable_pickup as PreventCollectionOfPortablePickup;
pub use crate::natives::client::process_cash_gift as ProcessCashGift;
pub use crate::natives::client::process_entity_attachments as ProcessEntityAttachments;
pub use crate::natives::client::profiler_enter_scope as ProfilerEnterScope;
pub use crate::natives::client::profiler_exit_scope as ProfilerExitScope;
pub use crate::natives::client::profiler_is_recording as ProfilerIsRecording;
pub use crate::natives::client::pulse_blip as PulseBlip;
#[doc(hidden)]
pub use crate::natives::client::begin_scaleform_movie_method as PushScaleformMovieFunction;
#[doc(hidden)]
pub use crate::natives::client::begin_scaleform_script_hud_movie_method as PushScaleformMovieFunctionFromHudComponent;
#[doc(hidden)]
pub use crate::natives::client::begin_scaleform_movie_method_on_frontend as PushScaleformMovieFunctionN;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_bool as PushScaleformMovieFunctionParameterBool;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_float as PushScaleformMovieFunctionParameterFloat;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_int as PushScaleformMovieFunctionParameterInt;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_texture_name_string as PushScaleformMovieFunctionParameterString;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_bool as PushScaleformMovieMethodParameterBool;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_player_name_string as PushScaleformMovieMethodParameterButtonName;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_float as PushScaleformMovieMethodParameterFloat;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_int as PushScaleformMovieMethodParameterInt;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_texture_name_string as PushScaleformMovieMethodParameterString;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_literal_string as PushScaleformMovieMethodParameterString_2;
pub use crate::natives::client::push_timecycle_modifier as PushTimecycleModifier;
pub use crate::natives::client::query_movie_mesh_set_state as QueryMovieMeshSetState;
pub use crate::natives::client::queue_mission_repeat_load as QueueMissionRepeatLoad;
pub use crate::natives::client::queue_mission_repeat_save as QueueMissionRepeatSave;
pub use crate::natives::client::queue_operation_to_create_sorted_list_of_photos as QueueOperationToCreateSortedListOfPhotos;
pub use crate::natives::client::quit_game as QuitGame;
pub use crate::natives::client::race_gallery_add_blip as RaceGalleryAddBlip;
pub use crate::natives::client::race_gallery_fullscreen as RaceGalleryFullscreen;
pub use crate::natives::client::race_gallery_next_blip_sprite as RaceGalleryNextBlipSprite;
pub use crate::natives::client::raise_convertible_roof as RaiseConvertibleRoof;
#[doc(hidden)]
pub use crate::natives::client::raise_retractable_wheels as RaiseLowerableWheels;
pub use crate::natives::client::raise_retractable_wheels as RaiseRetractableWheels;
pub use crate::natives::client::record_broken_glass as RecordBrokenGlass;
pub use crate::natives::client::refill_ammo_instantly as RefillAmmoInstantly;
pub use crate::natives::client::refresh_closest_ocean_shoreline as RefreshClosestOceanShoreline;
pub use crate::natives::client::refresh_interior as RefreshInterior;
pub use crate::natives::client::refresh_player_list_stats as RefreshPlayerListStats;
pub use crate::natives::client::refresh_waypoint as RefreshWaypoint;
pub use crate::natives::client::register_archetypes as RegisterArchetypes;
pub use crate::natives::client::register_bool_to_save as RegisterBoolToSave;
pub use crate::natives::client::register_command as RegisterCommand;
pub use crate::natives::client::register_entity_for_cutscene as RegisterEntityForCutscene;
pub use crate::natives::client::register_enum_to_save as RegisterEnumToSave;
pub use crate::natives::client::register_float_to_save as RegisterFloatToSave;
pub use crate::natives::client::register_font_file as RegisterFontFile;
pub use crate::natives::client::register_font_id as RegisterFontId;
pub use crate::natives::client::register_hated_targets_around_ped as RegisterHatedTargetsAroundPed;
pub use crate::natives::client::register_int64_to_save as RegisterInt64ToSave;
pub use crate::natives::client::register_int_to_save as RegisterIntToSave;
pub use crate::natives::client::register_key_mapping as RegisterKeyMapping;
pub use crate::natives::client::register_named_rendertarget as RegisterNamedRendertarget;
pub use crate::natives::client::register_noir_screen_effect_this_frame as RegisterNoirScreenEffectThisFrame;
pub use crate::natives::client::register_nui_callback as RegisterNuiCallback;
pub use crate::natives::client::register_nui_callback_type as RegisterNuiCallbackType;
pub use crate::natives::client::register_object_script_brain as RegisterObjectScriptBrain;
pub use crate::natives::client::register_pedheadshot as RegisterPedheadshot;
pub use crate::natives::client::register_pedheadshot_transparent as RegisterPedheadshotTransparent;
pub use crate::natives::client::register_pedheadshot_3 as RegisterPedheadshot_3;
pub use crate::natives::client::register_raw_nui_callback as RegisterRawNuiCallback;
pub use crate::natives::client::register_resource_as_event_handler as RegisterResourceAsEventHandler;
pub use crate::natives::client::register_rope_data as RegisterRopeData;
pub use crate::natives::client::register_save_house as RegisterSaveHouse;
pub use crate::natives::client::register_script_with_audio as RegisterScriptWithAudio;
pub use crate::natives::client::register_streaming_file_from_cache as RegisterStreamingFileFromCache;
pub use crate::natives::client::register_streaming_file_from_kvs as RegisterStreamingFileFromKvs;
pub use crate::natives::client::register_streaming_file_from_url as RegisterStreamingFileFromUrl;
pub use crate::natives::client::register_synchronised_script_speech as RegisterSynchronisedScriptSpeech;
pub use crate::natives::client::register_target as RegisterTarget;
pub use crate::natives::client::register_text_label_to_save as RegisterTextLabelToSave;
pub use crate::natives::client::register_text_label_to_save_2 as RegisterTextLabelToSave_2;
pub use crate::natives::client::register_track_junction as RegisterTrackJunction;
pub use crate::natives::client::register_world_point_script_brain as RegisterWorldPointScriptBrain;
pub use crate::natives::client::release_all_commerce_item_images as ReleaseAllCommerceItemImages;
pub use crate::natives::client::release_ambient_audio_bank as ReleaseAmbientAudioBank;
pub use crate::natives::client::release_bink_movie as ReleaseBinkMovie;
pub use crate::natives::client::release_control_of_frontend as ReleaseControlOfFrontend;
pub use crate::natives::client::release_mission_audio_bank as ReleaseMissionAudioBank;
pub use crate::natives::client::release_movie_mesh_set as ReleaseMovieMeshSet;
pub use crate::natives::client::release_named_rendertarget as ReleaseNamedRendertarget;
pub use crate::natives::client::release_named_script_audio_bank as ReleaseNamedScriptAudioBank;
pub use crate::natives::client::release_ped_preload_prop_data as ReleasePedPreloadPropData;
pub use crate::natives::client::release_ped_preload_variation_data as ReleasePedPreloadVariationData;
pub use crate::natives::client::release_pedheadshot_img_upload as ReleasePedheadshotImgUpload;
pub use crate::natives::client::release_preload_mods as ReleasePreloadMods;
pub use crate::natives::client::release_script_audio_bank as ReleaseScriptAudioBank;
pub use crate::natives::client::release_script_guid_from_entity as ReleaseScriptGuidFromEntity;
pub use crate::natives::client::release_sound_id as ReleaseSoundId;
pub use crate::natives::client::release_weapon_audio as ReleaseWeaponAudio;
pub use crate::natives::client::reload_map_menu as ReloadMapMenu;
pub use crate::natives::client::remote_cheat_detected as RemoteCheatDetected;
pub use crate::natives::client::remove_action_mode_asset as RemoveActionModeAsset;
pub use crate::natives::client::remove_air_defense_zone as RemoveAirDefenseZone;
pub use crate::natives::client::remove_all_air_defense_zones as RemoveAllAirDefenseZones;
pub use crate::natives::client::remove_all_cover_blocking_areas as RemoveAllCoverBlockingAreas;
pub use crate::natives::client::remove_all_ped_weapons as RemoveAllPedWeapons;
pub use crate::natives::client::remove_all_pickups_of_type as RemoveAllPickupsOfType;
pub use crate::natives::client::remove_all_projectiles_of_type as RemoveAllProjectilesOfType;
pub use crate::natives::client::remove_all_shocking_events as RemoveAllShockingEvents;
pub use crate::natives::client::remove_all_sticky_bombs_from_entity as RemoveAllStickyBombsFromEntity;
pub use crate::natives::client::remove_anim_dict as RemoveAnimDict;
pub use crate::natives::client::remove_anim_set as RemoveAnimSet;
pub use crate::natives::client::remove_blip as RemoveBlip;
pub use crate::natives::client::remove_clip_set as RemoveClipSet;
pub use crate::natives::client::remove_convar_change_listener as RemoveConvarChangeListener;
pub use crate::natives::client::remove_cover_point as RemoveCoverPoint;
pub use crate::natives::client::remove_current_rise as RemoveCurrentRise;
pub use crate::natives::client::remove_cut_file as RemoveCutFile;
pub use crate::natives::client::remove_cutscene as RemoveCutscene;
pub use crate::natives::client::remove_decal as RemoveDecal;
pub use crate::natives::client::remove_decals_from_object as RemoveDecalsFromObject;
pub use crate::natives::client::remove_decals_from_object_facing as RemoveDecalsFromObjectFacing;
pub use crate::natives::client::remove_decals_from_vehicle as RemoveDecalsFromVehicle;
pub use crate::natives::client::remove_decals_in_range as RemoveDecalsInRange;
pub use crate::natives::client::remove_dispatch_spawn_blocking_area as RemoveDispatchSpawnBlockingArea;
pub use crate::natives::client::remove_door_from_system as RemoveDoorFromSystem;
pub use crate::natives::client::remove_dry_volume as RemoveDryVolume;
pub use crate::natives::client::remove_entity_from_audio_mix_group as RemoveEntityFromAudioMixGroup;
pub use crate::natives::client::remove_forced_object as RemoveForcedObject;
pub use crate::natives::client::remove_from_itemset as RemoveFromItemset;
pub use crate::natives::client::remove_group as RemoveGroup;
pub use crate::natives::client::remove_health_config as RemoveHealthConfig;
pub use crate::natives::client::remove_ipl as RemoveIpl;
#[doc(hidden)]
pub use crate::natives::client::busyspinner_off as RemoveLoadingPrompt;
pub use crate::natives::client::remove_model_from_creator_budget as RemoveModelFromCreatorBudget;
pub use crate::natives::client::remove_model_hide as RemoveModelHide;
pub use crate::natives::client::remove_model_swap as RemoveModelSwap;
pub use crate::natives::client::remove_mp_gamer_tag as RemoveMpGamerTag;
pub use crate::natives::client::remove_multiplayer_bank_cash as RemoveMultiplayerBankCash;
pub use crate::natives::client::remove_multiplayer_hud_cash as RemoveMultiplayerHudCash;
pub use crate::natives::client::remove_multiplayer_wallet_cash as RemoveMultiplayerWalletCash;
pub use crate::natives::client::remove_named_ptfx_asset as RemoveNamedPtfxAsset;
pub use crate::natives::client::remove_navmesh_blocking_object as RemoveNavmeshBlockingObject;
pub use crate::natives::client::remove_navmesh_required_regions as RemoveNavmeshRequiredRegions;
#[doc(hidden)]
pub use crate::natives::client::thefeed_remove_item as RemoveNotification;
pub use crate::natives::client::remove_object_high_detail_model as RemoveObjectHighDetailModel;
pub use crate::natives::client::remove_particle_fx as RemoveParticleFx;
pub use crate::natives::client::remove_particle_fx_from_entity as RemoveParticleFxFromEntity;
pub use crate::natives::client::remove_particle_fx_in_range as RemoveParticleFxInRange;
pub use crate::natives::client::remove_ped_defensive_area as RemovePedDefensiveArea;
pub use crate::natives::client::remove_ped_elegantly as RemovePedElegantly;
pub use crate::natives::client::remove_ped_from_group as RemovePedFromGroup;
pub use crate::natives::client::remove_ped_helmet as RemovePedHelmet;
pub use crate::natives::client::remove_ped_preferred_cover_set as RemovePedPreferredCoverSet;
#[doc(hidden)]
pub use crate::natives::client::clear_ped_scuba_gear_variation as RemovePedScubaGearNow;
pub use crate::natives::client::remove_pick_up_rope_for_cargobob as RemovePickUpRopeForCargobob;
pub use crate::natives::client::remove_pickup as RemovePickup;
pub use crate::natives::client::remove_player_helmet as RemovePlayerHelmet;
pub use crate::natives::client::remove_pop_multiplier_area as RemovePopMultiplierArea;
pub use crate::natives::client::remove_pop_multiplier_sphere as RemovePopMultiplierSphere;
pub use crate::natives::client::remove_portal_settings_override as RemovePortalSettingsOverride;
pub use crate::natives::client::remove_ptfx_asset as RemovePtfxAsset;
pub use crate::natives::client::remove_relationship_group as RemoveRelationshipGroup;
pub use crate::natives::client::remove_replace_texture as RemoveReplaceTexture;
pub use crate::natives::client::remove_road_node_speed_zone as RemoveRoadNodeSpeedZone;
pub use crate::natives::client::remove_scaleform_script_hud_movie as RemoveScaleformScriptHudMovie;
pub use crate::natives::client::remove_scenario_blocking_area as RemoveScenarioBlockingArea;
pub use crate::natives::client::remove_scenario_blocking_areas as RemoveScenarioBlockingAreas;
pub use crate::natives::client::remove_script_fire as RemoveScriptFire;
pub use crate::natives::client::remove_shocking_event as RemoveShockingEvent;
pub use crate::natives::client::remove_shocking_event_spawn_blocking_areas as RemoveShockingEventSpawnBlockingAreas;
#[doc(hidden)]
pub use crate::natives::client::remove_road_node_speed_zone as RemoveSpeedZone;
pub use crate::natives::client::remove_state_bag_change_handler as RemoveStateBagChangeHandler;
pub use crate::natives::client::remove_stealth_kill as RemoveStealthKill;
pub use crate::natives::client::remove_stealth_mode_asset as RemoveStealthModeAsset;
pub use crate::natives::client::remove_tcmodifier_override as RemoveTcmodifierOverride;
pub use crate::natives::client::remove_timecycle_modifier as RemoveTimecycleModifier;
pub use crate::natives::client::remove_timecycle_modifier_var as RemoveTimecycleModifierVar;
pub use crate::natives::client::remove_track_junction as RemoveTrackJunction;
pub use crate::natives::client::remove_vehicle_asset as RemoveVehicleAsset;
pub use crate::natives::client::remove_vehicle_combat_avoidance_area as RemoveVehicleCombatAvoidanceArea;
pub use crate::natives::client::remove_vehicle_crew_emblem as RemoveVehicleCrewEmblem;
pub use crate::natives::client::remove_vehicle_high_detail_model as RemoveVehicleHighDetailModel;
pub use crate::natives::client::remove_vehicle_mod as RemoveVehicleMod;
pub use crate::natives::client::remove_vehicle_recording as RemoveVehicleRecording;
pub use crate::natives::client::remove_vehicle_shadow_effect as RemoveVehicleShadowEffect;
pub use crate::natives::client::remove_vehicle_stuck_check as RemoveVehicleStuckCheck;
pub use crate::natives::client::remove_vehicle_upsidedown_check as RemoveVehicleUpsidedownCheck;
pub use crate::natives::client::remove_vehicle_window as RemoveVehicleWindow;
pub use crate::natives::client::remove_vehicles_from_generators_in_area as RemoveVehiclesFromGeneratorsInArea;
pub use crate::natives::client::remove_warning_message_list_items as RemoveWarningMessageListItems;
pub use crate::natives::client::remove_waypoint_recording as RemoveWaypointRecording;
pub use crate::natives::client::remove_weapon_asset as RemoveWeaponAsset;
pub use crate::natives::client::remove_weapon_component_from_ped as RemoveWeaponComponentFromPed;
pub use crate::natives::client::remove_weapon_component_from_weapon_object as RemoveWeaponComponentFromWeaponObject;
pub use crate::natives::client::remove_weapon_from_ped as RemoveWeaponFromPed;
pub use crate::natives::client::render_fake_pickup_glow as RenderFakePickupGlow;
#[doc(hidden)]
pub use crate::natives::client::stop_rendering_script_cams_using_catch_up as RenderFirstPersonCam;
pub use crate::natives::client::render_script_cams as RenderScriptCams;
pub use crate::natives::client::replace_hud_colour as ReplaceHudColour;
pub use crate::natives::client::replace_hud_colour_with_rgba as ReplaceHudColourWithRgba;
pub use crate::natives::client::replay_free_cam_get_max_range as ReplayFreeCamGetMaxRange;
pub use crate::natives::client::report_crime as ReportCrime;
pub use crate::natives::client::report_police_spotted_player as ReportPoliceSpottedPlayer;
pub use crate::natives::client::request_action_mode_asset as RequestActionModeAsset;
pub use crate::natives::client::request_additional_collision_at_coord as RequestAdditionalCollisionAtCoord;
pub use crate::natives::client::request_additional_text as RequestAdditionalText;
pub use crate::natives::client::request_additional_text_for_dlc as RequestAdditionalTextForDlc;
#[doc(hidden)]
pub use crate::natives::client::request_additional_text_for_dlc as RequestAdditionalText_2;
pub use crate::natives::client::request_ambient_audio_bank as RequestAmbientAudioBank;
pub use crate::natives::client::request_anim_dict as RequestAnimDict;
pub use crate::natives::client::request_anim_set as RequestAnimSet;
pub use crate::natives::client::request_clip_set as RequestClipSet;
pub use crate::natives::client::request_collision_at_coord as RequestCollisionAtCoord;
pub use crate::natives::client::request_collision_for_model as RequestCollisionForModel;
pub use crate::natives::client::request_commerce_item_image as RequestCommerceItemImage;
pub use crate::natives::client::request_cut_file as RequestCutFile;
pub use crate::natives::client::request_cutscene as RequestCutscene;
#[doc(hidden)]
pub use crate::natives::client::request_cutscene_with_playback_list as RequestCutsceneEx;
pub use crate::natives::client::request_cutscene_with_playback_list as RequestCutsceneWithPlaybackList;
#[doc(hidden)]
pub use crate::natives::client::request_scaleform_script_hud_movie as RequestHudScaleform;
#[doc(hidden)]
pub use crate::natives::client::request_models_in_room as RequestInteriorRoomByName;
pub use crate::natives::client::request_ipl as RequestIpl;
pub use crate::natives::client::request_menu_ped_model as RequestMenuPedModel;
pub use crate::natives::client::request_mission_audio_bank as RequestMissionAudioBank;
pub use crate::natives::client::request_model as RequestModel;
pub use crate::natives::client::request_models_in_room as RequestModelsInRoom;
pub use crate::natives::client::request_named_ptfx_asset as RequestNamedPtfxAsset;
pub use crate::natives::client::request_paths_prefer_accurate_boundingstruct as RequestPathsPreferAccurateBoundingstruct;
pub use crate::natives::client::request_ped_vehicle_visibility_tracking as RequestPedVehicleVisibilityTracking;
pub use crate::natives::client::request_ped_visibility_tracking as RequestPedVisibilityTracking;
pub use crate::natives::client::request_pedheadshot_img_upload as RequestPedheadshotImgUpload;
pub use crate::natives::client::request_ptfx_asset as RequestPtfxAsset;
pub use crate::natives::client::request_resource_file_set as RequestResourceFileSet;
pub use crate::natives::client::request_scaleform_movie as RequestScaleformMovie;
#[doc(hidden)]
pub use crate::natives::client::request_scaleform_movie_skip_render_while_paused as RequestScaleformMovie3;
pub use crate::natives::client::request_scaleform_movie_instance as RequestScaleformMovieInstance;
#[doc(hidden)]
pub use crate::natives::client::request_scaleform_movie_skip_render_while_paused as RequestScaleformMovieInteractive;
pub use crate::natives::client::request_scaleform_movie_skip_render_while_paused as RequestScaleformMovieSkipRenderWhilePaused;
pub use crate::natives::client::request_scaleform_movie_with_ignore_super_widescreen as RequestScaleformMovieWithIgnoreSuperWidescreen;
#[doc(hidden)]
pub use crate::natives::client::request_scaleform_movie_with_ignore_super_widescreen as RequestScaleformMovie_2;
pub use crate::natives::client::request_scaleform_script_hud_movie as RequestScaleformScriptHudMovie;
pub use crate::natives::client::request_script as RequestScript;
pub use crate::natives::client::request_script_audio_bank as RequestScriptAudioBank;
pub use crate::natives::client::request_script_with_name_hash as RequestScriptWithNameHash;
pub use crate::natives::client::request_stealth_mode_asset as RequestStealthModeAsset;
#[doc(hidden)]
pub use crate::natives::client::request_script_with_name_hash as RequestStreamedScript;
pub use crate::natives::client::request_streamed_texture_dict as RequestStreamedTextureDict;
pub use crate::natives::client::request_task_move_network_state_transition as RequestTaskMoveNetworkStateTransition;
pub use crate::natives::client::request_tennis_banks as RequestTennisBanks;
pub use crate::natives::client::request_vehicle_asset as RequestVehicleAsset;
pub use crate::natives::client::request_vehicle_dashboard_scaleform_movie as RequestVehicleDashboardScaleformMovie;
pub use crate::natives::client::request_vehicle_high_detail_model as RequestVehicleHighDetailModel;
#[doc(hidden)]
pub use crate::natives::client::detonate_vehicle_phone_explosive_device as RequestVehiclePhoneExplosion;
pub use crate::natives::client::request_vehicle_recording as RequestVehicleRecording;
pub use crate::natives::client::request_waypoint_recording as RequestWaypointRecording;
pub use crate::natives::client::request_weapon_asset as RequestWeaponAsset;
pub use crate::natives::client::request_weapon_high_detail_model as RequestWeaponHighDetailModel;
pub use crate::natives::client::reserve_network_local_objects as ReserveNetworkLocalObjects;
pub use crate::natives::client::reserve_network_local_peds as ReserveNetworkLocalPeds;
pub use crate::natives::client::reserve_network_local_vehicles as ReserveNetworkLocalVehicles;
pub use crate::natives::client::reserve_network_mission_objects as ReserveNetworkMissionObjects;
pub use crate::natives::client::reserve_network_mission_peds as ReserveNetworkMissionPeds;
pub use crate::natives::client::reserve_network_mission_vehicles as ReserveNetworkMissionVehicles;
pub use crate::natives::client::reset_adaptation as ResetAdaptation;
pub use crate::natives::client::reset_ai_melee_weapon_damage_modifier as ResetAiMeleeWeaponDamageModifier;
pub use crate::natives::client::reset_ai_weapon_damage_modifier as ResetAiWeaponDamageModifier;
pub use crate::natives::client::reset_benchmark_recording as ResetBenchmarkRecording;
#[doc(hidden)]
pub use crate::natives::client::reset_deep_ocean_scaler as ResetCurrentIntensity;
pub use crate::natives::client::reset_deep_ocean_scaler as ResetDeepOceanScaler;
pub use crate::natives::client::reset_dispatch_ideal_spawn_distance as ResetDispatchIdealSpawnDistance;
pub use crate::natives::client::reset_dispatch_spawn_blocking_areas as ResetDispatchSpawnBlockingAreas;
pub use crate::natives::client::reset_dispatch_spawn_location as ResetDispatchSpawnLocation;
pub use crate::natives::client::reset_dispatch_time_between_spawn_attempts as ResetDispatchTimeBetweenSpawnAttempts;
pub use crate::natives::client::reset_editor_values as ResetEditorValues;
pub use crate::natives::client::reset_entity_alpha as ResetEntityAlpha;
pub use crate::natives::client::reset_entity_draw_outline_render_technique as ResetEntityDrawOutlineRenderTechnique;
pub use crate::natives::client::reset_exclusive_scenario_group as ResetExclusiveScenarioGroup;
#[doc(hidden)]
pub use crate::natives::client::disable_moon_cycle_override as ResetExtraTimecycleModifierStrength;
pub use crate::natives::client::reset_fly_through_windscreen_params as ResetFlyThroughWindscreenParams;
pub use crate::natives::client::reset_ghosted_entity_alpha as ResetGhostedEntityAlpha;
pub use crate::natives::client::reset_global_actionscript_flag as ResetGlobalActionscriptFlag;
pub use crate::natives::client::reset_group_formation_default_spacing as ResetGroupFormationDefaultSpacing;
pub use crate::natives::client::reset_hud_component_values as ResetHudComponentValues;
pub use crate::natives::client::reset_input_mapping_scheme as ResetInputMappingScheme;
#[doc(hidden)]
pub use crate::natives::client::force_game_state_playing as ResetLocalplayerState;
pub use crate::natives::client::reset_map_zoom_data_level as ResetMapZoomDataLevel;
pub use crate::natives::client::reset_mapdata_entity_matrix as ResetMapdataEntityMatrix;
#[doc(hidden)]
pub use crate::natives::client::reset_particle_fx_override as ResetParticleFxAssetOldToNew;
pub use crate::natives::client::reset_particle_fx_override as ResetParticleFxOverride;
pub use crate::natives::client::reset_paused_renderphases as ResetPausedRenderphases;
pub use crate::natives::client::reset_ped_audio_flags as ResetPedAudioFlags;
pub use crate::natives::client::reset_ped_in_vehicle_context as ResetPedInVehicleContext;
pub use crate::natives::client::reset_ped_last_vehicle as ResetPedLastVehicle;
pub use crate::natives::client::reset_ped_model_personality as ResetPedModelPersonality;
pub use crate::natives::client::reset_ped_movement_clipset as ResetPedMovementClipset;
#[doc(hidden)]
pub use crate::natives::client::clear_ragdoll_blocking_flags as ResetPedRagdollBlockingFlags;
pub use crate::natives::client::reset_ped_ragdoll_timer as ResetPedRagdollTimer;
pub use crate::natives::client::reset_ped_strafe_clipset as ResetPedStrafeClipset;
pub use crate::natives::client::reset_ped_visible_damage as ResetPedVisibleDamage;
pub use crate::natives::client::reset_ped_weapon_movement_clipset as ResetPedWeaponMovementClipset;
pub use crate::natives::client::reset_player_arrest_state as ResetPlayerArrestState;
pub use crate::natives::client::reset_player_input_gait as ResetPlayerInputGait;
pub use crate::natives::client::reset_player_stamina as ResetPlayerStamina;
pub use crate::natives::client::reset_reticule_values as ResetReticuleValues;
pub use crate::natives::client::reset_scenario_groups_enabled as ResetScenarioGroupsEnabled;
pub use crate::natives::client::reset_scenario_types_enabled as ResetScenarioTypesEnabled;
pub use crate::natives::client::reset_script_gfx_align as ResetScriptGfxAlign;
#[doc(hidden)]
pub use crate::natives::client::special_ability_charge_normalized as ResetSpecialAbilityControlsCinematic;
pub use crate::natives::client::reset_trevor_rage as ResetTrevorRage;
pub use crate::natives::client::reset_vehicle_peds_can_stand_on_top_flag as ResetVehiclePedsCanStandOnTopFlag;
pub use crate::natives::client::reset_vehicle_startup_rev_sound as ResetVehicleStartupRevSound;
pub use crate::natives::client::reset_vehicle_stuck_timer as ResetVehicleStuckTimer;
pub use crate::natives::client::reset_vehicle_wheels as ResetVehicleWheels;
pub use crate::natives::client::reset_wanted_level_difficulty as ResetWantedLevelDifficulty;
pub use crate::natives::client::reset_water as ResetWater;
#[doc(hidden)]
pub use crate::natives::client::reset_deep_ocean_scaler as ResetWavesIntensity;
pub use crate::natives::client::reset_world_boundary_for_player as ResetWorldBoundaryForPlayer;
#[doc(hidden)]
pub use crate::natives::client::set_radar_zoom_precise as RespondingAsTemp;
pub use crate::natives::client::restart_frontend_menu as RestartFrontendMenu;
pub use crate::natives::client::restart_game as RestartGame;
pub use crate::natives::client::restart_scripted_conversation as RestartScriptedConversation;
pub use crate::natives::client::restore_player_stamina as RestorePlayerStamina;
pub use crate::natives::client::resurrect_ped as ResurrectPed;
#[doc(hidden)]
pub use crate::natives::client::remove_pick_up_rope_for_cargobob as RetractCargobobHook;
pub use crate::natives::client::return_two as ReturnTwo;
#[doc(hidden)]
pub use crate::natives::client::n_0xf2ca003f167e21d2 as ReturnZero;
pub use crate::natives::client::revive_injured_ped as ReviveInjuredPed;
pub use crate::natives::client::rockstar_message_get_string as RockstarMessageGetString;
pub use crate::natives::client::roll_down_window as RollDownWindow;
pub use crate::natives::client::roll_down_windows as RollDownWindows;
pub use crate::natives::client::roll_up_window as RollUpWindow;
pub use crate::natives::client::rope_are_textures_loaded as RopeAreTexturesLoaded;
pub use crate::natives::client::rope_convert_to_simple as RopeConvertToSimple;
pub use crate::natives::client::rope_draw_shadow_enabled as RopeDrawShadowEnabled;
pub use crate::natives::client::rope_force_length as RopeForceLength;
pub use crate::natives::client::rope_get_distance_between_ends as RopeGetDistanceBetweenEnds;
pub use crate::natives::client::rope_load_textures as RopeLoadTextures;
pub use crate::natives::client::rope_reset_length as RopeResetLength;
pub use crate::natives::client::rope_set_update_order as RopeSetUpdateOrder;
pub use crate::natives::client::rope_set_update_pinverts as RopeSetUpdatePinverts;
pub use crate::natives::client::rope_unload_textures as RopeUnloadTextures;
pub use crate::natives::client::round as Round;
pub use crate::natives::client::save_benchmark_recording as SaveBenchmarkRecording;
pub use crate::natives::client::save_high_quality_photo as SaveHighQualityPhoto;
pub use crate::natives::client::save_recording_clip as SaveRecordingClip;
pub use crate::natives::client::sc_email_message_clear_recip_list as ScEmailMessageClearRecipList;
pub use crate::natives::client::sc_email_message_push_gamer_to_recip_list as ScEmailMessagePushGamerToRecipList;
pub use crate::natives::client::sc_gamerdata_get_bool as ScGamerdataGetBool;
pub use crate::natives::client::sc_gamerdata_get_float as ScGamerdataGetFloat;
pub use crate::natives::client::sc_gamerdata_get_int as ScGamerdataGetInt;
#[doc(hidden)]
pub use crate::natives::client::sc_profanity_get_check_is_pending as ScGetCheckStringStatus;
pub use crate::natives::client::sc_get_has_achievement_been_passed as ScGetHasAchievementBeenPassed;
#[doc(hidden)]
pub use crate::natives::client::sc_gamerdata_get_bool as ScGetIsProfileAttributeSet;
pub use crate::natives::client::sc_get_nickname as ScGetNickname;
#[doc(hidden)]
pub use crate::natives::client::sc_profanity_get_check_is_valid as ScHasCheckStringTaskCompleted;
pub use crate::natives::client::sc_inbox_get_emails as ScInboxGetEmails;
pub use crate::natives::client::sc_inbox_get_message_is_read_at_index as ScInboxGetMessageIsReadAtIndex;
pub use crate::natives::client::sc_inbox_get_message_type_at_index as ScInboxGetMessageTypeAtIndex;
pub use crate::natives::client::sc_inbox_get_total_num_messages as ScInboxGetTotalNumMessages;
pub use crate::natives::client::sc_inbox_message_do_apply as ScInboxMessageDoApply;
pub use crate::natives::client::sc_inbox_message_get_bounty_data as ScInboxMessageGetBountyData;
pub use crate::natives::client::sc_inbox_message_get_data_bool as ScInboxMessageGetDataBool;
pub use crate::natives::client::sc_inbox_message_get_data_int as ScInboxMessageGetDataInt;
pub use crate::natives::client::sc_inbox_message_get_data_string as ScInboxMessageGetDataString;
pub use crate::natives::client::sc_inbox_message_get_string as ScInboxMessageGetString;
pub use crate::natives::client::sc_inbox_message_get_ugcdata as ScInboxMessageGetUgcdata;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_get_message_type_at_index as ScInboxMessageInit;
pub use crate::natives::client::sc_inbox_message_pop as ScInboxMessagePop;
#[doc(hidden)]
pub use crate::natives::client::sc_inbox_message_do_apply as ScInboxMessagePush;
pub use crate::natives::client::sc_inbox_message_push_gamer_to_event_recip_list as ScInboxMessagePushGamerToEventRecipList;
pub use crate::natives::client::sc_inbox_message_send_bounty_presence_event as ScInboxMessageSendBountyPresenceEvent;
pub use crate::natives::client::sc_inbox_message_send_ugc_stat_update_event as ScInboxMessageSendUgcStatUpdateEvent;
pub use crate::natives::client::sc_licenseplate_add as ScLicenseplateAdd;
pub use crate::natives::client::sc_licenseplate_get_add_is_pending as ScLicenseplateGetAddIsPending;
pub use crate::natives::client::sc_licenseplate_get_add_status as ScLicenseplateGetAddStatus;
pub use crate::natives::client::sc_licenseplate_get_count as ScLicenseplateGetCount;
pub use crate::natives::client::sc_licenseplate_get_isvalid_is_pending as ScLicenseplateGetIsvalidIsPending;
pub use crate::natives::client::sc_licenseplate_get_isvalid_status as ScLicenseplateGetIsvalidStatus;
pub use crate::natives::client::sc_licenseplate_get_plate as ScLicenseplateGetPlate;
pub use crate::natives::client::sc_licenseplate_get_plate_data as ScLicenseplateGetPlateData;
pub use crate::natives::client::sc_licenseplate_isvalid as ScLicenseplateIsvalid;
pub use crate::natives::client::sc_licenseplate_set_plate_data as ScLicenseplateSetPlateData;
pub use crate::natives::client::sc_presence_attr_set_float as ScPresenceAttrSetFloat;
pub use crate::natives::client::sc_presence_attr_set_int as ScPresenceAttrSetInt;
pub use crate::natives::client::sc_presence_attr_set_string as ScPresenceAttrSetString;
pub use crate::natives::client::sc_profanity_check_string as ScProfanityCheckString;
pub use crate::natives::client::sc_profanity_check_ugc_string as ScProfanityCheckUgcString;
pub use crate::natives::client::sc_profanity_get_check_is_pending as ScProfanityGetCheckIsPending;
pub use crate::natives::client::sc_profanity_get_check_is_valid as ScProfanityGetCheckIsValid;
pub use crate::natives::client::sc_profanity_get_string_passed as ScProfanityGetStringPassed;
pub use crate::natives::client::sc_profanity_get_string_status as ScProfanityGetStringStatus;
#[doc(hidden)]
pub use crate::natives::client::sc_profanity_check_string as ScStartCheckStringTask;
pub use crate::natives::client::scaleform_movie_method_add_param_bool as ScaleformMovieMethodAddParamBool;
pub use crate::natives::client::scaleform_movie_method_add_param_float as ScaleformMovieMethodAddParamFloat;
pub use crate::natives::client::scaleform_movie_method_add_param_int as ScaleformMovieMethodAddParamInt;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_latest_brief_string as ScaleformMovieMethodAddParamIntString;
pub use crate::natives::client::scaleform_movie_method_add_param_latest_brief_string as ScaleformMovieMethodAddParamLatestBriefString;
pub use crate::natives::client::scaleform_movie_method_add_param_literal_string as ScaleformMovieMethodAddParamLiteralString;
pub use crate::natives::client::scaleform_movie_method_add_param_player_name_string as ScaleformMovieMethodAddParamPlayerNameString;
pub use crate::natives::client::scaleform_movie_method_add_param_texture_name_string as ScaleformMovieMethodAddParamTextureNameString;
#[doc(hidden)]
pub use crate::natives::client::scaleform_movie_method_add_param_literal_string as ScaleformMovieMethodAddParamTextureNameString_2;
#[doc(hidden)]
pub use crate::natives::client::set_script_gfx_align as ScreenDrawPositionBegin;
#[doc(hidden)]
pub use crate::natives::client::reset_script_gfx_align as ScreenDrawPositionEnd;
#[doc(hidden)]
pub use crate::natives::client::set_script_gfx_align_params as ScreenDrawPositionRatio;
pub use crate::natives::client::script_is_moving_mobile_phone_offscreen as ScriptIsMovingMobilePhoneOffscreen;
pub use crate::natives::client::script_overrides_wind_elevation as ScriptOverridesWindElevation;
pub use crate::natives::client::script_race_get_player_split_time as ScriptRaceGetPlayerSplitTime;
pub use crate::natives::client::script_race_init as ScriptRaceInit;
pub use crate::natives::client::script_race_player_hit_checkpoint as ScriptRacePlayerHitCheckpoint;
pub use crate::natives::client::script_race_shutdown as ScriptRaceShutdown;
pub use crate::natives::client::script_thread_iterator_get_next_thread_id as ScriptThreadIteratorGetNextThreadId;
pub use crate::natives::client::script_thread_iterator_reset as ScriptThreadIteratorReset;
pub use crate::natives::client::seethrough_get_max_thickness as SeethroughGetMaxThickness;
pub use crate::natives::client::seethrough_reset as SeethroughReset;
pub use crate::natives::client::seethrough_set_color_near as SeethroughSetColorNear;
pub use crate::natives::client::seethrough_set_fade_end_distance as SeethroughSetFadeEndDistance;
pub use crate::natives::client::seethrough_set_fade_start_distance as SeethroughSetFadeStartDistance;
pub use crate::natives::client::seethrough_set_heatscale as SeethroughSetHeatscale;
pub use crate::natives::client::seethrough_set_hi_light_intensity as SeethroughSetHiLightIntensity;
pub use crate::natives::client::seethrough_set_hi_light_noise as SeethroughSetHiLightNoise;
pub use crate::natives::client::seethrough_set_max_thickness as SeethroughSetMaxThickness;
pub use crate::natives::client::seethrough_set_noise_amount_max as SeethroughSetNoiseAmountMax;
pub use crate::natives::client::seethrough_set_noise_amount_min as SeethroughSetNoiseAmountMin;
pub use crate::natives::client::select_entity_at_cursor as SelectEntityAtCursor;
pub use crate::natives::client::select_entity_at_pos as SelectEntityAtPos;
pub use crate::natives::client::send_dui_message as SendDuiMessage;
pub use crate::natives::client::send_dui_mouse_down as SendDuiMouseDown;
pub use crate::natives::client::send_dui_mouse_move as SendDuiMouseMove;
pub use crate::natives::client::send_dui_mouse_up as SendDuiMouseUp;
pub use crate::natives::client::send_dui_mouse_wheel as SendDuiMouseWheel;
pub use crate::natives::client::send_loading_screen_message as SendLoadingScreenMessage;
pub use crate::natives::client::send_nui_message as SendNuiMessage;
pub use crate::natives::client::set_ability_bar_value as SetAbilityBarValue;
pub use crate::natives::client::set_ability_bar_visibility_in_multiplayer as SetAbilityBarVisibilityInMultiplayer;
pub use crate::natives::client::set_achievement_progress as SetAchievementProgress;
#[doc(hidden)]
pub use crate::natives::client::set_achievement_progress as SetAchievementProgression;
pub use crate::natives::client::set_activate_object_physics_as_soon_as_it_is_unfrozen as SetActivateObjectPhysicsAsSoonAsItIsUnfrozen;
pub use crate::natives::client::set_aggressive_horns as SetAggressiveHorns;
#[doc(hidden)]
pub use crate::natives::client::set_ped_ai_blip_notice_range as SetAiBlipMaxDistance;
#[doc(hidden)]
pub use crate::natives::client::set_ped_ai_blip_gang_id as SetAiBlipType;
pub use crate::natives::client::set_ai_global_path_nodes_type as SetAiGlobalPathNodesType;
pub use crate::natives::client::set_ai_melee_weapon_damage_modifier as SetAiMeleeWeaponDamageModifier;
pub use crate::natives::client::set_ai_weapon_damage_modifier as SetAiWeaponDamageModifier;
pub use crate::natives::client::set_aim_cooldown as SetAimCooldown;
pub use crate::natives::client::set_air_drag_multiplier_for_players_vehicle as SetAirDragMultiplierForPlayersVehicle;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_bomb_count as SetAircraftBombCount;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_countermeasure_count as SetAircraftCountermeasureCount;
pub use crate::natives::client::set_all_low_priority_vehicle_generators_active as SetAllLowPriorityVehicleGeneratorsActive;
pub use crate::natives::client::set_all_paths_cache_boundingstruct as SetAllPathsCacheBoundingstruct;
pub use crate::natives::client::set_all_random_peds_flee as SetAllRandomPedsFlee;
pub use crate::natives::client::set_all_random_peds_flee_this_frame as SetAllRandomPedsFleeThisFrame;
pub use crate::natives::client::set_all_vehicle_generators_active as SetAllVehicleGeneratorsActive;
pub use crate::natives::client::set_all_vehicle_generators_active_in_area as SetAllVehicleGeneratorsActiveInArea;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_use_cutscene_wheel_compression as SetAllVehiclesSpawn;
pub use crate::natives::client::set_allow_ability_bar_in_multiplayer as SetAllowAbilityBarInMultiplayer;
pub use crate::natives::client::set_allow_comma_on_text_input as SetAllowCommaOnTextInput;
pub use crate::natives::client::set_ambient_ped_range_multiplier_this_frame as SetAmbientPedRangeMultiplierThisFrame;
pub use crate::natives::client::set_ambient_peds_drop_money as SetAmbientPedsDropMoney;
pub use crate::natives::client::set_ambient_vehicle_range_multiplier_this_frame as SetAmbientVehicleRangeMultiplierThisFrame;
pub use crate::natives::client::set_ambient_voice_name as SetAmbientVoiceName;
pub use crate::natives::client::set_ambient_voice_name_hash as SetAmbientVoiceNameHash;
pub use crate::natives::client::set_ambient_zone_list_state as SetAmbientZoneListState;
pub use crate::natives::client::set_ambient_zone_list_state_persistent as SetAmbientZoneListStatePersistent;
pub use crate::natives::client::set_ambient_zone_state as SetAmbientZoneState;
pub use crate::natives::client::set_ambient_zone_state_persistent as SetAmbientZoneStatePersistent;
pub use crate::natives::client::set_ammo_in_clip as SetAmmoInClip;
pub use crate::natives::client::set_ammo_in_vehicle_weapon_clip as SetAmmoInVehicleWeaponClip;
pub use crate::natives::client::set_anim_looped as SetAnimLooped;
pub use crate::natives::client::set_anim_phase as SetAnimPhase;
#[doc(hidden)]
pub use crate::natives::client::set_anim_phase as SetAnimPlaybackTime;
pub use crate::natives::client::set_anim_rate as SetAnimRate;
pub use crate::natives::client::set_anim_weight as SetAnimWeight;
pub use crate::natives::client::set_animal_mood as SetAnimalMood;
#[doc(hidden)]
pub use crate::natives::client::n_0xc3376f42b1faccc6 as SetAreasGeneratorOrientation;
pub use crate::natives::client::set_artificial_lights_state as SetArtificialLightsState;
pub use crate::natives::client::set_artificial_lights_state_affects_vehicles as SetArtificialLightsStateAffectsVehicles;
pub use crate::natives::client::set_audio_flag as SetAudioFlag;
pub use crate::natives::client::set_audio_scene_variable as SetAudioSceneVariable;
pub use crate::natives::client::set_audio_script_cleanup_time as SetAudioScriptCleanupTime;
pub use crate::natives::client::set_audio_special_effect_mode as SetAudioSpecialEffectMode;
pub use crate::natives::client::set_audio_submix_effect_param_float as SetAudioSubmixEffectParamFloat;
pub use crate::natives::client::set_audio_submix_effect_param_int as SetAudioSubmixEffectParamInt;
pub use crate::natives::client::set_audio_submix_effect_radio_fx as SetAudioSubmixEffectRadioFx;
pub use crate::natives::client::set_audio_submix_output_volumes as SetAudioSubmixOutputVolumes;
pub use crate::natives::client::set_audio_vehicle_priority as SetAudioVehiclePriority;
pub use crate::natives::client::set_auto_give_parachute_when_enter_plane as SetAutoGiveParachuteWhenEnterPlane;
pub use crate::natives::client::set_auto_give_scuba_gear_when_exit_vehicle as SetAutoGiveScubaGearWhenExitVehicle;
pub use crate::natives::client::set_backfaceculling as SetBackfaceculling;
pub use crate::natives::client::set_balance_add_machine as SetBalanceAddMachine;
pub use crate::natives::client::set_balance_add_machines as SetBalanceAddMachines;
pub use crate::natives::client::set_beast_mode_active as SetBeastModeActive;
pub use crate::natives::client::set_bigmap_active as SetBigmapActive;
#[doc(hidden)]
pub use crate::natives::client::set_bike_on_stand as SetBikeLeanAngle;
pub use crate::natives::client::set_bike_on_stand as SetBikeOnStand;
pub use crate::natives::client::set_bink_movie as SetBinkMovie;
#[doc(hidden)]
pub use crate::natives::client::set_bink_movie_time as SetBinkMovieProgress;
#[doc(hidden)]
pub use crate::natives::client::set_bink_movie as SetBinkMovieRequested;
pub use crate::natives::client::set_bink_movie_time as SetBinkMovieTime;
#[doc(hidden)]
pub use crate::natives::client::set_bink_movie_volume as SetBinkMovieUnk;
pub use crate::natives::client::set_bink_movie_unk_2 as SetBinkMovieUnk_2;
pub use crate::natives::client::set_bink_movie_volume as SetBinkMovieVolume;
pub use crate::natives::client::set_bink_should_skip as SetBinkShouldSkip;
pub use crate::natives::client::set_bit as SetBit;
pub use crate::natives::client::set_bits_in_range as SetBitsInRange;
#[doc(hidden)]
pub use crate::natives::client::set_artificial_lights_state as SetBlackout;
pub use crate::natives::client::set_blip_alpha as SetBlipAlpha;
pub use crate::natives::client::set_blip_as_friendly as SetBlipAsFriendly;
pub use crate::natives::client::set_blip_as_mission_creator_blip as SetBlipAsMissionCreatorBlip;
pub use crate::natives::client::set_blip_as_short_range as SetBlipAsShortRange;
pub use crate::natives::client::set_blip_bright as SetBlipBright;
pub use crate::natives::client::set_blip_category as SetBlipCategory;
#[doc(hidden)]
pub use crate::natives::client::show_tick_on_blip as SetBlipChecked;
pub use crate::natives::client::set_blip_colour as SetBlipColour;
pub use crate::natives::client::set_blip_coords as SetBlipCoords;
#[doc(hidden)]
pub use crate::natives::client::show_crew_indicator_on_blip as SetBlipCrew;
pub use crate::natives::client::set_blip_display as SetBlipDisplay;
pub use crate::natives::client::set_blip_display_indicator_on_blip as SetBlipDisplayIndicatorOnBlip;
pub use crate::natives::client::set_blip_fade as SetBlipFade;
pub use crate::natives::client::set_blip_flash_interval as SetBlipFlashInterval;
pub use crate::natives::client::set_blip_flash_timer as SetBlipFlashTimer;
pub use crate::natives::client::set_blip_flashes as SetBlipFlashes;
pub use crate::natives::client::set_blip_flashes_alternate as SetBlipFlashesAlternate;
#[doc(hidden)]
pub use crate::natives::client::show_friend_indicator_on_blip as SetBlipFriend;
#[doc(hidden)]
pub use crate::natives::client::show_outline_indicator_on_blip as SetBlipFriendly;
pub use crate::natives::client::set_blip_hidden_on_legend as SetBlipHiddenOnLegend;
pub use crate::natives::client::set_blip_high_detail as SetBlipHighDetail;
pub use crate::natives::client::set_blip_name_from_text_file as SetBlipNameFromTextFile;
pub use crate::natives::client::set_blip_name_to_player_name as SetBlipNameToPlayerName;
pub use crate::natives::client::set_blip_priority as SetBlipPriority;
pub use crate::natives::client::set_blip_rotation as SetBlipRotation;
pub use crate::natives::client::set_blip_route as SetBlipRoute;
pub use crate::natives::client::set_blip_route_colour as SetBlipRouteColour;
pub use crate::natives::client::set_blip_scale as SetBlipScale;
pub use crate::natives::client::set_blip_scale_transformation as SetBlipScaleTransformation;
pub use crate::natives::client::set_blip_secondary_colour as SetBlipSecondaryColour;
pub use crate::natives::client::set_blip_show_cone as SetBlipShowCone;
pub use crate::natives::client::set_blip_shrink as SetBlipShrink;
pub use crate::natives::client::set_blip_sprite as SetBlipSprite;
pub use crate::natives::client::set_blip_squared_rotation as SetBlipSquaredRotation;
pub use crate::natives::client::set_block_ambient_peds_from_dropping_weapons_this_frame as SetBlockAmbientPedsFromDroppingWeaponsThisFrame;
pub use crate::natives::client::set_blocking_of_non_temporary_events as SetBlockingOfNonTemporaryEvents;
pub use crate::natives::client::set_boat_anchor as SetBoatAnchor;
#[doc(hidden)]
pub use crate::natives::client::set_boat_low_lod_anchor_distance as SetBoatAnchorBuoyancyCoefficient;
pub use crate::natives::client::set_boat_boom_position_ratio as SetBoatBoomPositionRatio;
pub use crate::natives::client::set_boat_disable_avoidance as SetBoatDisableAvoidance;
#[doc(hidden)]
pub use crate::natives::client::set_boat_sinks_when_wrecked as SetBoatExplodesOnWreckedAction;
#[doc(hidden)]
pub use crate::natives::client::set_boat_remains_anchored_while_player_is_driver as SetBoatFrozenWhenAnchored;
pub use crate::natives::client::set_boat_is_sinking as SetBoatIsSinking;
pub use crate::natives::client::set_boat_low_lod_anchor_distance as SetBoatLowLodAnchorDistance;
#[doc(hidden)]
pub use crate::natives::client::set_boat_low_lod_anchor_distance as SetBoatMovementResistance;
pub use crate::natives::client::set_boat_remains_anchored_while_player_is_driver as SetBoatRemainsAnchoredWhilePlayerIsDriver;
#[doc(hidden)]
pub use crate::natives::client::set_boat_is_sinking as SetBoatSinking;
pub use crate::natives::client::set_boat_sinks_when_wrecked as SetBoatSinksWhenWrecked;
pub use crate::natives::client::set_calming_quad_bounds as SetCalmingQuadBounds;
pub use crate::natives::client::set_calming_quad_dampening as SetCalmingQuadDampening;
pub use crate::natives::client::set_cam_active as SetCamActive;
pub use crate::natives::client::set_cam_active_with_interp as SetCamActiveWithInterp;
pub use crate::natives::client::set_cam_affects_aiming as SetCamAffectsAiming;
pub use crate::natives::client::set_cam_anim_current_phase as SetCamAnimCurrentPhase;
pub use crate::natives::client::set_cam_controls_mini_map_heading as SetCamControlsMiniMapHeading;
pub use crate::natives::client::set_cam_coord as SetCamCoord;
pub use crate::natives::client::set_cam_debug_name as SetCamDebugName;
pub use crate::natives::client::set_cam_dof_fnumber_of_lens as SetCamDofFnumberOfLens;
pub use crate::natives::client::set_cam_dof_focal_length_multiplier as SetCamDofFocalLengthMultiplier;
pub use crate::natives::client::set_cam_dof_focus_distance_bias as SetCamDofFocusDistanceBias;
pub use crate::natives::client::set_cam_dof_max_near_in_focus_distance as SetCamDofMaxNearInFocusDistance;
pub use crate::natives::client::set_cam_dof_max_near_in_focus_distance_blend_level as SetCamDofMaxNearInFocusDistanceBlendLevel;
pub use crate::natives::client::set_cam_dof_planes as SetCamDofPlanes;
pub use crate::natives::client::set_cam_dof_strength as SetCamDofStrength;
pub use crate::natives::client::set_cam_effect as SetCamEffect;
pub use crate::natives::client::set_cam_far_clip as SetCamFarClip;
pub use crate::natives::client::set_cam_far_dof as SetCamFarDof;
pub use crate::natives::client::set_cam_fov as SetCamFov;
pub use crate::natives::client::set_cam_inherit_roll_vehicle as SetCamInheritRollVehicle;
pub use crate::natives::client::set_cam_motion_blur_strength as SetCamMotionBlurStrength;
pub use crate::natives::client::set_cam_near_clip as SetCamNearClip;
pub use crate::natives::client::set_cam_near_dof as SetCamNearDof;
pub use crate::natives::client::set_cam_params as SetCamParams;
pub use crate::natives::client::set_cam_rot as SetCamRot;
pub use crate::natives::client::set_cam_shake_amplitude as SetCamShakeAmplitude;
pub use crate::natives::client::set_cam_spline_duration as SetCamSplineDuration;
pub use crate::natives::client::set_cam_spline_node_ease as SetCamSplineNodeEase;
pub use crate::natives::client::set_cam_spline_node_extra_flags as SetCamSplineNodeExtraFlags;
pub use crate::natives::client::set_cam_spline_node_velocity_scale as SetCamSplineNodeVelocityScale;
pub use crate::natives::client::set_cam_spline_phase as SetCamSplinePhase;
pub use crate::natives::client::set_cam_spline_smoothing_style as SetCamSplineSmoothingStyle;
pub use crate::natives::client::set_cam_use_shallow_dof_mode as SetCamUseShallowDofMode;
pub use crate::natives::client::set_cam_view_mode_for_context as SetCamViewModeForContext;
pub use crate::natives::client::set_cambered_wheels_disabled as SetCamberedWheelsDisabled;
#[doc(hidden)]
pub use crate::natives::client::enable_clown_blood_vfx as SetCameraEndtime;
#[doc(hidden)]
pub use crate::natives::client::set_fly_cam_max_height as SetCameraRange;
pub use crate::natives::client::set_can_attack_friendly as SetCanAttackFriendly;
pub use crate::natives::client::set_can_auto_vault_on_entity as SetCanAutoVaultOnEntity;
pub use crate::natives::client::set_can_climb_on_entity as SetCanClimbOnEntity;
pub use crate::natives::client::set_can_ped_equip_all_weapons as SetCanPedEquipAllWeapons;
pub use crate::natives::client::set_can_ped_equip_weapon as SetCanPedEquipWeapon;
#[doc(hidden)]
pub use crate::natives::client::set_can_ped_equip_weapon as SetCanPedSelectWeapon;
pub use crate::natives::client::set_can_respray_vehicle as SetCanResprayVehicle;
pub use crate::natives::client::set_car_boot_open as SetCarBootOpen;
pub use crate::natives::client::set_car_high_speed_bump_severity_multiplier as SetCarHighSpeedBumpSeverityMultiplier;
pub use crate::natives::client::set_cargobob_exclude_from_pickup_entity as SetCargobobExcludeFromPickupEntity;
pub use crate::natives::client::set_cargobob_force_dont_detach_vehicle as SetCargobobForceDontDetachVehicle;
pub use crate::natives::client::set_cargobob_hook_can_attach as SetCargobobHookCanAttach;
#[doc(hidden)]
pub use crate::natives::client::set_cargobob_force_dont_detach_vehicle as SetCargobobHookCanDetach;
#[doc(hidden)]
pub use crate::natives::client::set_pickup_rope_length_for_cargobob as SetCargobobHookPosition;
pub use crate::natives::client::set_cargobob_pickup_magnet_active as SetCargobobPickupMagnetActive;
pub use crate::natives::client::set_cargobob_pickup_magnet_effect_radius as SetCargobobPickupMagnetEffectRadius;
pub use crate::natives::client::set_cargobob_pickup_magnet_falloff as SetCargobobPickupMagnetFalloff;
pub use crate::natives::client::set_cargobob_pickup_magnet_pull_rope_length as SetCargobobPickupMagnetPullRopeLength;
pub use crate::natives::client::set_cargobob_pickup_magnet_pull_strength as SetCargobobPickupMagnetPullStrength;
pub use crate::natives::client::set_cargobob_pickup_magnet_reduced_falloff as SetCargobobPickupMagnetReducedFalloff;
pub use crate::natives::client::set_cargobob_pickup_magnet_reduced_strength as SetCargobobPickupMagnetReducedStrength;
pub use crate::natives::client::set_cargobob_pickup_magnet_strength as SetCargobobPickupMagnetStrength;
pub use crate::natives::client::set_cargobob_pickup_rope_damping_multiplier as SetCargobobPickupRopeDampingMultiplier;
pub use crate::natives::client::set_cargobob_pickup_rope_type as SetCargobobPickupRopeType;
pub use crate::natives::client::set_cg_at_boundcenter as SetCgAtBoundcenter;
pub use crate::natives::client::set_cgoffset as SetCgoffset;
pub use crate::natives::client::set_checkpoint_cylinder_height as SetCheckpointCylinderHeight;
pub use crate::natives::client::set_checkpoint_icon_height as SetCheckpointIconHeight;
#[doc(hidden)]
pub use crate::natives::client::set_checkpoint_rgba2 as SetCheckpointIconRgba;
pub use crate::natives::client::set_checkpoint_icon_scale as SetCheckpointIconScale;
pub use crate::natives::client::set_checkpoint_rgba as SetCheckpointRgba;
pub use crate::natives::client::set_checkpoint_rgba2 as SetCheckpointRgba2;
#[doc(hidden)]
pub use crate::natives::client::set_checkpoint_icon_height as SetCheckpointScale;
pub use crate::natives::client::set_cinematic_button_active as SetCinematicButtonActive;
pub use crate::natives::client::set_cinematic_cam_shake_amplitude as SetCinematicCamShakeAmplitude;
pub use crate::natives::client::set_cinematic_mode_active as SetCinematicModeActive;
pub use crate::natives::client::set_cinematic_news_channel_active_this_update as SetCinematicNewsChannelActiveThisUpdate;
pub use crate::natives::client::set_clock_date as SetClockDate;
pub use crate::natives::client::set_clock_time as SetClockTime;
#[doc(hidden)]
pub use crate::natives::client::set_clouds_alpha as SetCloudHatOpacity;
#[doc(hidden)]
pub use crate::natives::client::load_cloud_hat as SetCloudHatTransition;
pub use crate::natives::client::set_cloud_settings_override as SetCloudSettingsOverride;
pub use crate::natives::client::set_clouds_alpha as SetCloudsAlpha;
pub use crate::natives::client::set_colour_of_next_text_component as SetColourOfNextTextComponent;
pub use crate::natives::client::set_colshape_entity_type as SetColshapeEntityType;
pub use crate::natives::client::set_combat_float as SetCombatFloat;
#[doc(hidden)]
pub use crate::natives::client::set_control_light_effect_color as SetControlGroupColor;
pub use crate::natives::client::set_control_light_effect_color as SetControlLightEffectColor;
pub use crate::natives::client::set_control_normal as SetControlNormal;
pub use crate::natives::client::set_conversation_audio_controlled_by_anim as SetConversationAudioControlledByAnim;
pub use crate::natives::client::set_conversation_audio_placeholder as SetConversationAudioPlaceholder;
pub use crate::natives::client::set_convertible_roof as SetConvertibleRoof;
pub use crate::natives::client::set_convertible_roof_latch_state as SetConvertibleRoofLatchState;
pub use crate::natives::client::set_create_random_cops as SetCreateRandomCops;
pub use crate::natives::client::set_create_random_cops_not_on_scenarios as SetCreateRandomCopsNotOnScenarios;
pub use crate::natives::client::set_create_random_cops_on_scenarios as SetCreateRandomCopsOnScenarios;
pub use crate::natives::client::set_create_weapon_object_light_source as SetCreateWeaponObjectLightSource;
pub use crate::natives::client::set_credits_active as SetCreditsActive;
#[doc(hidden)]
pub use crate::natives::client::set_deep_ocean_scaler as SetCurrentIntensity;
pub use crate::natives::client::set_current_ped_vehicle_weapon as SetCurrentPedVehicleWeapon;
pub use crate::natives::client::set_current_ped_weapon as SetCurrentPedWeapon;
pub use crate::natives::client::set_current_player_tcmodifier as SetCurrentPlayerTcmodifier;
pub use crate::natives::client::set_cursor_location as SetCursorLocation;
#[doc(hidden)]
pub use crate::natives::client::set_mouse_cursor_style as SetCursorSprite;
pub use crate::natives::client::set_custom_mp_hud_color as SetCustomMpHudColor;
pub use crate::natives::client::set_custom_radio_track_list as SetCustomRadioTrackList;
#[doc(hidden)]
pub use crate::natives::client::set_restart_custom_position as SetCustomRespawnPosition;
pub use crate::natives::client::set_cutscene_audio_override as SetCutsceneAudioOverride;
pub use crate::natives::client::set_cutscene_can_be_skipped as SetCutsceneCanBeSkipped;
pub use crate::natives::client::set_cutscene_entity_streaming_flags as SetCutsceneEntityStreamingFlags;
pub use crate::natives::client::set_cutscene_fade_values as SetCutsceneFadeValues;
pub use crate::natives::client::set_cutscene_origin as SetCutsceneOrigin;
pub use crate::natives::client::set_cutscene_origin_and_orientation as SetCutsceneOriginAndOrientation;
pub use crate::natives::client::set_cutscene_ped_component_variation as SetCutscenePedComponentVariation;
pub use crate::natives::client::set_cutscene_ped_component_variation_from_ped as SetCutscenePedComponentVariationFromPed;
pub use crate::natives::client::set_cutscene_ped_prop_variation as SetCutscenePedPropVariation;
pub use crate::natives::client::set_cutscene_trigger_area as SetCutsceneTriggerArea;
pub use crate::natives::client::set_damping as SetDamping;
pub use crate::natives::client::set_debug_lines_and_spheres_drawing_active as SetDebugLinesAndSpheresDrawingActive;
pub use crate::natives::client::set_decision_maker as SetDecisionMaker;
pub use crate::natives::client::set_deep_ocean_scaler as SetDeepOceanScaler;
pub use crate::natives::client::set_default_vehicle_number_plate_text_pattern as SetDefaultVehicleNumberPlateTextPattern;
pub use crate::natives::client::set_deploy_heli_stub_wings as SetDeployHeliStubWings;
#[doc(hidden)]
pub use crate::natives::client::set_state_of_rayfire_map_object as SetDesObjectState;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_flight_nozzle_position as SetDesiredVerticalFlightPhase;
#[doc(hidden)]
pub use crate::natives::client::set_player_is_in_director_mode as SetDirectorMode;
pub use crate::natives::client::set_director_mode_clear_triggered_flag as SetDirectorModeClearTriggeredFlag;
pub use crate::natives::client::set_disable_ambient_melee_move as SetDisableAmbientMeleeMove;
pub use crate::natives::client::set_disable_bmx_extra_trick_forces as SetDisableBmxExtraTrickForces;
pub use crate::natives::client::set_disable_breaking as SetDisableBreaking;
pub use crate::natives::client::set_disable_decal_rendering_this_frame as SetDisableDecalRenderingThisFrame;
pub use crate::natives::client::set_disable_explode_from_body_damage_on_collision as SetDisableExplodeFromBodyDamageOnCollision;
pub use crate::natives::client::set_disable_explode_from_body_damage_received_by_ai_vehicle as SetDisableExplodeFromBodyDamageReceivedByAiVehicle;
pub use crate::natives::client::set_disable_frag_damage as SetDisableFragDamage;
pub use crate::natives::client::set_disable_heli_explode_from_body_damage as SetDisableHeliExplodeFromBodyDamage;
pub use crate::natives::client::set_disable_hover_mode_flight as SetDisableHoverModeFlight;
pub use crate::natives::client::set_disable_petrol_decals_igniting_this_frame as SetDisablePetrolDecalsIgnitingThisFrame;
pub use crate::natives::client::set_disable_pretend_occupants as SetDisablePretendOccupants;
pub use crate::natives::client::set_disable_random_trains_this_frame as SetDisableRandomTrainsThisFrame;
pub use crate::natives::client::set_disable_superdummy_mode as SetDisableSuperdummyMode;
#[doc(hidden)]
pub use crate::natives::client::set_disable_turret_movement_this_frame as SetDisableTurretMovement;
pub use crate::natives::client::set_disable_turret_movement_this_frame as SetDisableTurretMovementThisFrame;
pub use crate::natives::client::set_disable_vehicle_engine_fires as SetDisableVehicleEngineFires;
pub use crate::natives::client::set_disable_vehicle_flight_nozzle_position as SetDisableVehicleFlightNozzlePosition;
pub use crate::natives::client::set_disable_vehicle_petrol_tank_damage as SetDisableVehiclePetrolTankDamage;
pub use crate::natives::client::set_disable_vehicle_petrol_tank_fires as SetDisableVehiclePetrolTankFires;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_has_muted_sirens as SetDisableVehicleSirenSound;
pub use crate::natives::client::set_disable_vehicle_unk as SetDisableVehicleUnk;
pub use crate::natives::client::set_disable_vehicle_unk_2 as SetDisableVehicleUnk_2;
pub use crate::natives::client::set_disable_vehicle_window_collisions as SetDisableVehicleWindowCollisions;
pub use crate::natives::client::set_discord_app_id as SetDiscordAppId;
pub use crate::natives::client::set_discord_rich_presence_action as SetDiscordRichPresenceAction;
pub use crate::natives::client::set_discord_rich_presence_asset as SetDiscordRichPresenceAsset;
pub use crate::natives::client::set_discord_rich_presence_asset_small as SetDiscordRichPresenceAssetSmall;
pub use crate::natives::client::set_discord_rich_presence_asset_small_text as SetDiscordRichPresenceAssetSmallText;
pub use crate::natives::client::set_discord_rich_presence_asset_text as SetDiscordRichPresenceAssetText;
pub use crate::natives::client::set_dispatch_cops_for_player as SetDispatchCopsForPlayer;
pub use crate::natives::client::set_dispatch_ideal_spawn_distance as SetDispatchIdealSpawnDistance;
pub use crate::natives::client::set_dispatch_spawn_location as SetDispatchSpawnLocation;
pub use crate::natives::client::set_dispatch_time_between_spawn_attempts as SetDispatchTimeBetweenSpawnAttempts;
pub use crate::natives::client::set_dispatch_time_between_spawn_attempts_multiplier as SetDispatchTimeBetweenSpawnAttemptsMultiplier;
pub use crate::natives::client::set_distant_cars_enabled as SetDistantCarsEnabled;
pub use crate::natives::client::set_ditch_police_models as SetDitchPoliceModels;
#[doc(hidden)]
pub use crate::natives::client::door_system_set_door_state as SetDoorAccelerationLimit;
#[doc(hidden)]
pub use crate::natives::client::door_system_set_open_ratio as SetDoorAjarAngle;
#[doc(hidden)]
pub use crate::natives::client::set_minimap_in_prologue as SetDrawMapVisible;
pub use crate::natives::client::set_draw_origin as SetDrawOrigin;
pub use crate::natives::client::set_drift_tyres_enabled as SetDriftTyresEnabled;
pub use crate::natives::client::set_drive_task_cruise_speed as SetDriveTaskCruiseSpeed;
pub use crate::natives::client::set_drive_task_driving_style as SetDriveTaskDrivingStyle;
pub use crate::natives::client::set_drive_task_max_cruise_speed as SetDriveTaskMaxCruiseSpeed;
pub use crate::natives::client::set_driveby_task_target as SetDrivebyTaskTarget;
pub use crate::natives::client::set_driver_ability as SetDriverAbility;
pub use crate::natives::client::set_driver_aggressiveness as SetDriverAggressiveness;
pub use crate::natives::client::set_driver_racing_modifier as SetDriverRacingModifier;
pub use crate::natives::client::set_dui_url as SetDuiUrl;
pub use crate::natives::client::set_emitter_probe_length as SetEmitterProbeLength;
pub use crate::natives::client::set_emitter_radio_station as SetEmitterRadioStation;
pub use crate::natives::client::set_enable_arena_prop_physics as SetEnableArenaPropPhysics;
pub use crate::natives::client::set_enable_arena_prop_physics_on_ped as SetEnableArenaPropPhysicsOnPed;
pub use crate::natives::client::set_enable_bound_ankles as SetEnableBoundAnkles;
pub use crate::natives::client::set_enable_handcuffs as SetEnableHandcuffs;
pub use crate::natives::client::set_enable_ped_enveff_scale as SetEnablePedEnveffScale;
pub use crate::natives::client::set_enable_scuba as SetEnableScuba;
pub use crate::natives::client::set_enable_scuba_gear_light as SetEnableScubaGearLight;
pub use crate::natives::client::set_enable_vehicle_slipstreaming as SetEnableVehicleSlipstreaming;
pub use crate::natives::client::set_entity_alpha as SetEntityAlpha;
pub use crate::natives::client::set_entity_always_prerender as SetEntityAlwaysPrerender;
pub use crate::natives::client::set_entity_angular_velocity as SetEntityAngularVelocity;
pub use crate::natives::client::set_entity_anim_current_time as SetEntityAnimCurrentTime;
pub use crate::natives::client::set_entity_anim_speed as SetEntityAnimSpeed;
pub use crate::natives::client::set_entity_as_mission_entity as SetEntityAsMissionEntity;
pub use crate::natives::client::set_entity_as_no_longer_needed as SetEntityAsNoLongerNeeded;
pub use crate::natives::client::set_entity_can_be_damaged as SetEntityCanBeDamaged;
pub use crate::natives::client::set_entity_can_be_damaged_by_relationship_group as SetEntityCanBeDamagedByRelationshipGroup;
pub use crate::natives::client::set_entity_can_be_targeted_without_los as SetEntityCanBeTargetedWithoutLos;
pub use crate::natives::client::set_entity_cleanup_by_engine as SetEntityCleanupByEngine;
pub use crate::natives::client::set_entity_collision as SetEntityCollision;
#[doc(hidden)]
pub use crate::natives::client::set_entity_completely_disable_collision as SetEntityCollision_2;
pub use crate::natives::client::set_entity_completely_disable_collision as SetEntityCompletelyDisableCollision;
pub use crate::natives::client::set_entity_coords as SetEntityCoords;
pub use crate::natives::client::set_entity_coords_no_offset as SetEntityCoordsNoOffset;
pub use crate::natives::client::set_entity_coords_without_plants_reset as SetEntityCoordsWithoutPlantsReset;
#[doc(hidden)]
pub use crate::natives::client::set_entity_coords_without_plants_reset as SetEntityCoords_2;
pub use crate::natives::client::set_entity_decals_disabled as SetEntityDecalsDisabled;
pub use crate::natives::client::set_entity_draw_outline as SetEntityDrawOutline;
pub use crate::natives::client::set_entity_draw_outline_color as SetEntityDrawOutlineColor;
pub use crate::natives::client::set_entity_draw_outline_render_technique as SetEntityDrawOutlineRenderTechnique;
pub use crate::natives::client::set_entity_draw_outline_shader as SetEntityDrawOutlineShader;
pub use crate::natives::client::set_entity_dynamic as SetEntityDynamic;
pub use crate::natives::client::set_entity_for_null_conv_ped as SetEntityForNullConvPed;
pub use crate::natives::client::set_entity_has_gravity as SetEntityHasGravity;
pub use crate::natives::client::set_entity_heading as SetEntityHeading;
pub use crate::natives::client::set_entity_health as SetEntityHealth;
pub use crate::natives::client::set_entity_icon_color as SetEntityIconColor;
pub use crate::natives::client::set_entity_icon_visibility as SetEntityIconVisibility;
pub use crate::natives::client::set_entity_invincible as SetEntityInvincible;
pub use crate::natives::client::set_entity_is_target_priority as SetEntityIsTargetPriority;
pub use crate::natives::client::set_entity_lights as SetEntityLights;
pub use crate::natives::client::set_entity_load_collision_flag as SetEntityLoadCollisionFlag;
pub use crate::natives::client::set_entity_locally_invisible as SetEntityLocallyInvisible;
pub use crate::natives::client::set_entity_locally_visible as SetEntityLocallyVisible;
pub use crate::natives::client::set_entity_lod_dist as SetEntityLodDist;
pub use crate::natives::client::set_entity_matrix as SetEntityMatrix;
pub use crate::natives::client::set_entity_max_health as SetEntityMaxHealth;
pub use crate::natives::client::set_entity_max_speed as SetEntityMaxSpeed;
pub use crate::natives::client::set_entity_motion_blur as SetEntityMotionBlur;
pub use crate::natives::client::set_entity_no_collision_entity as SetEntityNoCollisionEntity;
pub use crate::natives::client::set_entity_no_collision_with_networked_entity as SetEntityNoCollisionWithNetworkedEntity;
pub use crate::natives::client::set_entity_only_damaged_by_player as SetEntityOnlyDamagedByPlayer;
pub use crate::natives::client::set_entity_only_damaged_by_relationship_group as SetEntityOnlyDamagedByRelationshipGroup;
pub use crate::natives::client::set_entity_proof_unk as SetEntityProofUnk;
pub use crate::natives::client::set_entity_proofs as SetEntityProofs;
pub use crate::natives::client::set_entity_quaternion as SetEntityQuaternion;
pub use crate::natives::client::set_entity_records_collisions as SetEntityRecordsCollisions;
#[doc(hidden)]
pub use crate::natives::client::set_entity_cleanup_by_engine as SetEntityRegister;
pub use crate::natives::client::set_entity_render_scorched as SetEntityRenderScorched;
pub use crate::natives::client::set_entity_requires_more_expensive_river_check as SetEntityRequiresMoreExpensiveRiverCheck;
pub use crate::natives::client::set_entity_rotation as SetEntityRotation;
#[doc(hidden)]
pub use crate::natives::client::set_entity_cleanup_by_engine as SetEntitySomething;
pub use crate::natives::client::set_entity_trafficlight_override as SetEntityTrafficlightOverride;
pub use crate::natives::client::set_entity_velocity as SetEntityVelocity;
pub use crate::natives::client::set_entity_visible as SetEntityVisible;
pub use crate::natives::client::set_entity_visible_in_cutscene as SetEntityVisibleInCutscene;
pub use crate::natives::client::set_everyone_ignore_player as SetEveryoneIgnorePlayer;
#[doc(hidden)]
pub use crate::natives::client::get_vehicle_ped_is_entering as SetExclusivePhoneRelationships;
pub use crate::natives::client::set_exclusive_scenario_group as SetExclusiveScenarioGroup;
pub use crate::natives::client::set_explosive_ammo_this_frame as SetExplosiveAmmoThisFrame;
pub use crate::natives::client::set_explosive_melee_this_frame as SetExplosiveMeleeThisFrame;
pub use crate::natives::client::set_extra_timecycle_modifier as SetExtraTimecycleModifier;
#[doc(hidden)]
pub use crate::natives::client::enable_moon_cycle_override as SetExtraTimecycleModifierStrength;
pub use crate::natives::client::set_facial_clipset_override as SetFacialClipsetOverride;
pub use crate::natives::client::set_facial_idle_anim_override as SetFacialIdleAnimOverride;
pub use crate::natives::client::set_fade_in_after_death_arrest as SetFadeInAfterDeathArrest;
pub use crate::natives::client::set_fade_in_after_load as SetFadeInAfterLoad;
pub use crate::natives::client::set_fade_out_after_arrest as SetFadeOutAfterArrest;
pub use crate::natives::client::set_fade_out_after_death as SetFadeOutAfterDeath;
pub use crate::natives::client::set_fake_pausemap_player_position_this_frame as SetFakePausemapPlayerPositionThisFrame;
pub use crate::natives::client::set_fake_wanted_level as SetFakeWantedLevel;
pub use crate::natives::client::set_fall_damage_land_on_foot_multiplier as SetFallDamageLandOnFootMultiplier;
pub use crate::natives::client::set_fall_damage_multiplier as SetFallDamageMultiplier;
pub use crate::natives::client::set_far_draw_vehicles as SetFarDrawVehicles;
#[doc(hidden)]
pub use crate::natives::client::cascade_shadows_enable_entity_tracker as SetFarShadowsSuppressed;
pub use crate::natives::client::set_fire_ammo_this_frame as SetFireAmmoThisFrame;
pub use crate::natives::client::set_fire_spread_rate as SetFireSpreadRate;
pub use crate::natives::client::set_first_person_aim_cam_near_clip_this_update as SetFirstPersonAimCamNearClipThisUpdate;
pub use crate::natives::client::set_first_person_aim_cam_zoom_factor as SetFirstPersonAimCamZoomFactor;
#[doc(hidden)]
pub use crate::natives::client::set_first_person_aim_cam_near_clip_this_update as SetFirstPersonCamNearClip;
pub use crate::natives::client::set_first_person_cam_pitch_range as SetFirstPersonCamPitchRange;
pub use crate::natives::client::set_flash as SetFlash;
pub use crate::natives::client::set_flash_light_enabled as SetFlashLightEnabled;
pub use crate::natives::client::set_flash_light_fade_distance as SetFlashLightFadeDistance;
pub use crate::natives::client::set_flash_light_keep_on_while_moving as SetFlashLightKeepOnWhileMoving;
pub use crate::natives::client::set_floating_help_text_screen_position as SetFloatingHelpTextScreenPosition;
pub use crate::natives::client::set_floating_help_text_style as SetFloatingHelpTextStyle;
pub use crate::natives::client::set_floating_help_text_to_entity as SetFloatingHelpTextToEntity;
pub use crate::natives::client::set_floating_help_text_world_position as SetFloatingHelpTextWorldPosition;
pub use crate::natives::client::set_fly_cam_coord_and_constrain as SetFlyCamCoordAndConstrain;
pub use crate::natives::client::set_fly_cam_horizontal_response as SetFlyCamHorizontalResponse;
pub use crate::natives::client::set_fly_cam_max_height as SetFlyCamMaxHeight;
pub use crate::natives::client::set_fly_cam_vertical_speed_multiplier as SetFlyCamVerticalSpeedMultiplier;
pub use crate::natives::client::set_fly_through_windscreen_params as SetFlyThroughWindscreenParams;
#[doc(hidden)]
pub use crate::natives::client::set_focus_pos_and_vel as SetFocusArea;
pub use crate::natives::client::set_focus_entity as SetFocusEntity;
pub use crate::natives::client::set_focus_pos_and_vel as SetFocusPosAndVel;
pub use crate::natives::client::set_fog_volume_render_disabled as SetFogVolumeRenderDisabled;
#[doc(hidden)]
pub use crate::natives::client::set_follow_ped_cam_this_update as SetFollowPedCamCutsceneChat;
pub use crate::natives::client::set_follow_ped_cam_this_update as SetFollowPedCamThisUpdate;
pub use crate::natives::client::set_follow_ped_cam_view_mode as SetFollowPedCamViewMode;
pub use crate::natives::client::set_follow_turret_seat_cam as SetFollowTurretSeatCam;
pub use crate::natives::client::set_follow_vehicle_cam_view_mode as SetFollowVehicleCamViewMode;
pub use crate::natives::client::set_follow_vehicle_cam_zoom_level as SetFollowVehicleCamZoomLevel;
pub use crate::natives::client::set_force_footstep_update as SetForceFootstepUpdate;
pub use crate::natives::client::set_force_hd_vehicle as SetForceHdVehicle;
pub use crate::natives::client::set_force_low_lod_anchor_mode as SetForceLowLodAnchorMode;
pub use crate::natives::client::set_force_object_this_frame as SetForceObjectThisFrame;
pub use crate::natives::client::set_force_ped_footsteps_tracks as SetForcePedFootstepsTracks;
pub use crate::natives::client::set_force_player_to_jump as SetForcePlayerToJump;
pub use crate::natives::client::set_force_step_type as SetForceStepType;
pub use crate::natives::client::set_force_vehicle_trails as SetForceVehicleTrails;
#[doc(hidden)]
pub use crate::natives::client::set_force_low_lod_anchor_mode as SetForcedBoatLocationWhenAnchored;
pub use crate::natives::client::set_forklift_fork_height as SetForkliftForkHeight;
pub use crate::natives::client::set_frontend_active as SetFrontendActive;
pub use crate::natives::client::set_frontend_radio_active as SetFrontendRadioActive;
#[doc(hidden)]
pub use crate::natives::client::toggle_paused_renderphases as SetFrozenRenderingDisabled;
pub use crate::natives::client::set_fuel_consumption_rate_multiplier as SetFuelConsumptionRateMultiplier;
pub use crate::natives::client::set_fuel_consumption_state as SetFuelConsumptionState;
pub use crate::natives::client::set_game_paused as SetGamePaused;
pub use crate::natives::client::set_game_pauses_for_streaming as SetGamePausesForStreaming;
pub use crate::natives::client::set_gameplay_cam_follow_ped_this_update as SetGameplayCamFollowPedThisUpdate;
pub use crate::natives::client::set_gameplay_cam_hash as SetGameplayCamHash;
pub use crate::natives::client::set_gameplay_cam_raw_pitch as SetGameplayCamRawPitch;
pub use crate::natives::client::set_gameplay_cam_raw_yaw as SetGameplayCamRawYaw;
pub use crate::natives::client::set_gameplay_cam_relative_heading as SetGameplayCamRelativeHeading;
pub use crate::natives::client::set_gameplay_cam_relative_pitch as SetGameplayCamRelativePitch;
pub use crate::natives::client::set_gameplay_cam_relative_rotation as SetGameplayCamRelativeRotation;
pub use crate::natives::client::set_gameplay_cam_shake_amplitude as SetGameplayCamShakeAmplitude;
pub use crate::natives::client::set_gameplay_cam_vehicle_camera as SetGameplayCamVehicleCamera;
pub use crate::natives::client::set_gameplay_cam_vehicle_camera_name as SetGameplayCamVehicleCameraName;
pub use crate::natives::client::set_gameplay_coord_hint as SetGameplayCoordHint;
pub use crate::natives::client::set_gameplay_entity_hint as SetGameplayEntityHint;
#[doc(hidden)]
pub use crate::natives::client::set_gameplay_hint_base_orbit_pitch_offset as SetGameplayHintAngle;
pub use crate::natives::client::set_gameplay_hint_anim_closeup as SetGameplayHintAnimCloseup;
pub use crate::natives::client::set_gameplay_hint_anim_offsetx as SetGameplayHintAnimOffsetx;
pub use crate::natives::client::set_gameplay_hint_anim_offsety as SetGameplayHintAnimOffsety;
#[doc(hidden)]
pub use crate::natives::client::set_gameplay_hint_follow_distance_scalar as SetGameplayHintAnimOffsetz;
pub use crate::natives::client::set_gameplay_hint_base_orbit_pitch_offset as SetGameplayHintBaseOrbitPitchOffset;
pub use crate::natives::client::set_gameplay_hint_follow_distance_scalar as SetGameplayHintFollowDistanceScalar;
pub use crate::natives::client::set_gameplay_hint_fov as SetGameplayHintFov;
pub use crate::natives::client::set_gameplay_object_hint as SetGameplayObjectHint;
pub use crate::natives::client::set_gameplay_ped_hint as SetGameplayPedHint;
pub use crate::natives::client::set_gameplay_vehicle_hint as SetGameplayVehicleHint;
pub use crate::natives::client::set_garbage_trucks as SetGarbageTrucks;
pub use crate::natives::client::set_ghosted_entity_alpha as SetGhostedEntityAlpha;
pub use crate::natives::client::set_global_min_bird_flight_height as SetGlobalMinBirdFlightHeight;
pub use crate::natives::client::set_global_passenger_mass_multiplier as SetGlobalPassengerMassMultiplier;
pub use crate::natives::client::set_global_radio_signal_level as SetGlobalRadioSignalLevel;
pub use crate::natives::client::set_gps_active as SetGpsActive;
pub use crate::natives::client::set_gps_custom_route_render as SetGpsCustomRouteRender;
pub use crate::natives::client::set_gps_disabled_zone as SetGpsDisabledZone;
pub use crate::natives::client::set_gps_disabled_zone_at_index as SetGpsDisabledZoneAtIndex;
pub use crate::natives::client::set_gps_flags as SetGpsFlags;
pub use crate::natives::client::set_gps_flashes as SetGpsFlashes;
pub use crate::natives::client::set_gps_multi_route_render as SetGpsMultiRouteRender;
pub use crate::natives::client::set_gravity_level as SetGravityLevel;
pub use crate::natives::client::set_group_formation as SetGroupFormation;
pub use crate::natives::client::set_group_formation_spacing as SetGroupFormationSpacing;
pub use crate::natives::client::set_group_separation_range as SetGroupSeparationRange;
pub use crate::natives::client::set_handle_rockstar_message_via_script as SetHandleRockstarMessageViaScript;
pub use crate::natives::client::set_handling_field as SetHandlingField;
pub use crate::natives::client::set_handling_float as SetHandlingFloat;
pub use crate::natives::client::set_handling_int as SetHandlingInt;
pub use crate::natives::client::set_handling_vector as SetHandlingVector;
pub use crate::natives::client::set_has_content_unlocks_flags as SetHasContentUnlocksFlags;
pub use crate::natives::client::set_hd_area as SetHdArea;
pub use crate::natives::client::set_head_blend_palette_color as SetHeadBlendPaletteColor;
pub use crate::natives::client::set_health_config_default_armor as SetHealthConfigDefaultArmor;
pub use crate::natives::client::set_health_config_default_endurance as SetHealthConfigDefaultEndurance;
pub use crate::natives::client::set_health_config_default_health as SetHealthConfigDefaultHealth;
pub use crate::natives::client::set_health_config_dog_takedown_threshold as SetHealthConfigDogTakedownThreshold;
pub use crate::natives::client::set_health_config_dying_threshold as SetHealthConfigDyingThreshold;
pub use crate::natives::client::set_health_config_fatigued_threshold as SetHealthConfigFatiguedThreshold;
pub use crate::natives::client::set_health_config_hurt_threshold as SetHealthConfigHurtThreshold;
pub use crate::natives::client::set_health_config_injured_threshold as SetHealthConfigInjuredThreshold;
pub use crate::natives::client::set_health_config_invincible as SetHealthConfigInvincible;
pub use crate::natives::client::set_health_config_melee_fatal_attack as SetHealthConfigMeleeFatalAttack;
pub use crate::natives::client::set_health_config_writhe_from_bullet_threshold as SetHealthConfigWritheFromBulletThreshold;
pub use crate::natives::client::set_health_hud_display_values as SetHealthHudDisplayValues;
pub use crate::natives::client::set_heli_blades_full_speed as SetHeliBladesFullSpeed;
pub use crate::natives::client::set_heli_blades_speed as SetHeliBladesSpeed;
pub use crate::natives::client::set_heli_combat_offset as SetHeliCombatOffset;
pub use crate::natives::client::set_heli_main_rotor_health as SetHeliMainRotorHealth;
pub use crate::natives::client::set_heli_resist_to_explosion as SetHeliResistToExplosion;
pub use crate::natives::client::set_heli_tail_boom_can_break_off as SetHeliTailBoomCanBreakOff;
#[doc(hidden)]
pub use crate::natives::client::set_heli_tail_boom_can_break_off as SetHeliTailExplodeThrowDashboard;
pub use crate::natives::client::set_heli_tail_rotor_health as SetHeliTailRotorHealth;
pub use crate::natives::client::set_heli_turbulence_scalar as SetHeliTurbulenceScalar;
pub use crate::natives::client::set_helicopter_roll_pitch_yaw_mult as SetHelicopterRollPitchYawMult;
pub use crate::natives::client::set_help_message_text_style as SetHelpMessageTextStyle;
#[doc(hidden)]
pub use crate::natives::client::set_hidof_override as SetHidofEnvBlurParams;
pub use crate::natives::client::set_hidof_override as SetHidofOverride;
pub use crate::natives::client::set_high_fall_task as SetHighFallTask;
pub use crate::natives::client::set_horn_enabled as SetHornEnabled;
pub use crate::natives::client::set_horn_permanently_on_time as SetHornPermanentlyOnTime;
pub use crate::natives::client::set_hover_mode_wing_ratio as SetHoverModeWingRatio;
#[doc(hidden)]
pub use crate::natives::client::n_0xde45d1a1ef45ee61 as SetHudAnimStopLevel;
#[doc(hidden)]
pub use crate::natives::client::replace_hud_colour_with_rgba as SetHudColour;
#[doc(hidden)]
pub use crate::natives::client::replace_hud_colour as SetHudColoursSwitch;
pub use crate::natives::client::set_hud_component_align as SetHudComponentAlign;
pub use crate::natives::client::set_hud_component_position as SetHudComponentPosition;
pub use crate::natives::client::set_hud_component_size as SetHudComponentSize;
pub use crate::natives::client::set_hydraulic_raised as SetHydraulicRaised;
#[doc(hidden)]
pub use crate::natives::client::set_hydraulic_wheel_value as SetHydraulicState;
pub use crate::natives::client::set_hydraulic_wheel_state as SetHydraulicWheelState;
pub use crate::natives::client::set_hydraulic_wheel_state_transition as SetHydraulicWheelStateTransition;
pub use crate::natives::client::set_hydraulic_wheel_value as SetHydraulicWheelValue;
pub use crate::natives::client::set_ignore_low_priority_shocking_events as SetIgnoreLowPriorityShockingEvents;
pub use crate::natives::client::set_ignore_no_gps_flag as SetIgnoreNoGpsFlag;
pub use crate::natives::client::set_ignore_secondary_route_nodes as SetIgnoreSecondaryRouteNodes;
pub use crate::natives::client::set_ik_target as SetIkTarget;
pub use crate::natives::client::set_in_vehicle_cam_state_this_update as SetInVehicleCamStateThisUpdate;
pub use crate::natives::client::set_incident_requested_units as SetIncidentRequestedUnits;
pub use crate::natives::client::set_incident_unk as SetIncidentUnk;
pub use crate::natives::client::set_initial_player_station as SetInitialPlayerStation;
pub use crate::natives::client::set_input_exclusive as SetInputExclusive;
pub use crate::natives::client::set_instance_priority_hint as SetInstancePriorityHint;
pub use crate::natives::client::set_instance_priority_mode as SetInstancePriorityMode;
pub use crate::natives::client::set_interior_active as SetInteriorActive;
pub use crate::natives::client::set_interior_entity_set_color as SetInteriorEntitySetColor;
pub use crate::natives::client::set_interior_portal_corner_position as SetInteriorPortalCornerPosition;
pub use crate::natives::client::set_interior_portal_entity_flag as SetInteriorPortalEntityFlag;
pub use crate::natives::client::set_interior_portal_flag as SetInteriorPortalFlag;
pub use crate::natives::client::set_interior_portal_room_from as SetInteriorPortalRoomFrom;
pub use crate::natives::client::set_interior_portal_room_to as SetInteriorPortalRoomTo;
pub use crate::natives::client::set_interior_probe_length as SetInteriorProbeLength;
#[doc(hidden)]
pub use crate::natives::client::set_interior_entity_set_color as SetInteriorPropColor;
pub use crate::natives::client::set_interior_room_extents as SetInteriorRoomExtents;
pub use crate::natives::client::set_interior_room_flag as SetInteriorRoomFlag;
pub use crate::natives::client::set_interior_room_timecycle as SetInteriorRoomTimecycle;
pub use crate::natives::client::set_interior_zoom_level_decreased as SetInteriorZoomLevelDecreased;
pub use crate::natives::client::set_interior_zoom_level_increased as SetInteriorZoomLevelIncreased;
#[doc(hidden)]
pub use crate::natives::client::flag_player_context_in_tournament as SetIsInTournament;
pub use crate::natives::client::set_island_enabled as SetIslandEnabled;
#[doc(hidden)]
pub use crate::natives::client::set_island_enabled as SetIslandHopperEnabled;
pub use crate::natives::client::set_key_mapping_hide_resources as SetKeyMappingHideResources;
pub use crate::natives::client::set_kill_fall_height as SetKillFallHeight;
pub use crate::natives::client::set_last_driven_vehicle as SetLastDrivenVehicle;
pub use crate::natives::client::set_launch_control_enabled as SetLaunchControlEnabled;
pub use crate::natives::client::set_light_alpha as SetLightAlpha;
pub use crate::natives::client::set_light_ao as SetLightAo;
pub use crate::natives::client::set_light_capsule_size as SetLightCapsuleSize;
pub use crate::natives::client::set_light_clip_rect as SetLightClipRect;
pub use crate::natives::client::set_light_color as SetLightColor;
pub use crate::natives::client::set_light_cone as SetLightCone;
pub use crate::natives::client::set_light_coords as SetLightCoords;
pub use crate::natives::client::set_light_direction as SetLightDirection;
pub use crate::natives::client::set_light_extraflags as SetLightExtraflags;
pub use crate::natives::client::set_light_fade_distance as SetLightFadeDistance;
pub use crate::natives::client::set_light_falloff as SetLightFalloff;
pub use crate::natives::client::set_light_flags as SetLightFlags;
pub use crate::natives::client::set_light_headlight as SetLightHeadlight;
pub use crate::natives::client::set_light_intensity as SetLightIntensity;
pub use crate::natives::client::set_light_interior as SetLightInterior;
pub use crate::natives::client::set_light_plane as SetLightPlane;
pub use crate::natives::client::set_light_radius as SetLightRadius;
pub use crate::natives::client::set_light_shadow_details as SetLightShadowDetails;
pub use crate::natives::client::set_light_shadow_fade_distance as SetLightShadowFadeDistance;
pub use crate::natives::client::set_light_specular_fade_distance as SetLightSpecularFadeDistance;
pub use crate::natives::client::set_light_texture as SetLightTexture;
pub use crate::natives::client::set_light_type as SetLightType;
pub use crate::natives::client::set_light_volume_details as SetLightVolumeDetails;
pub use crate::natives::client::set_light_volumetric_fade_distance as SetLightVolumetricFadeDistance;
pub use crate::natives::client::set_lights_cutoff_distance_tweak as SetLightsCutoffDistanceTweak;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_busyspinner_on as SetLoadingPromptTextEntry;
pub use crate::natives::client::set_local_player_as_ghost as SetLocalPlayerAsGhost;
pub use crate::natives::client::set_local_player_can_collect_portable_pickups as SetLocalPlayerCanCollectPortablePickups;
pub use crate::natives::client::set_local_player_can_use_pickups_with_this_model as SetLocalPlayerCanUsePickupsWithThisModel;
pub use crate::natives::client::set_local_player_invisible_locally as SetLocalPlayerInvisibleLocally;
pub use crate::natives::client::set_local_player_visible_in_cutscene as SetLocalPlayerVisibleInCutscene;
pub use crate::natives::client::set_local_player_visible_locally as SetLocalPlayerVisibleLocally;
pub use crate::natives::client::set_main_player_blip_colour as SetMainPlayerBlipColour;
pub use crate::natives::client::set_manual_shutdown_loading_screen_nui as SetManualShutdownLoadingScreenNui;
#[doc(hidden)]
pub use crate::natives::client::race_gallery_fullscreen as SetMapFullScreen;
pub use crate::natives::client::set_map_zoom_data_level as SetMapZoomDataLevel;
pub use crate::natives::client::set_mapdatacullbox_enabled as SetMapdatacullboxEnabled;
pub use crate::natives::client::set_max_armour_hud_display as SetMaxArmourHudDisplay;
pub use crate::natives::client::set_max_health_hud_display as SetMaxHealthHudDisplay;
pub use crate::natives::client::set_max_num_portable_pickups_carried_by_player as SetMaxNumPortablePickupsCarriedByPlayer;
pub use crate::natives::client::set_max_wanted_level as SetMaxWantedLevel;
pub use crate::natives::client::set_microphone_position as SetMicrophonePosition;
pub use crate::natives::client::set_milliseconds_per_game_minute as SetMillisecondsPerGameMinute;
pub use crate::natives::client::set_minigame_in_progress as SetMinigameInProgress;
pub use crate::natives::client::set_minimap_altitude_indicator_level as SetMinimapAltitudeIndicatorLevel;
#[doc(hidden)]
pub use crate::natives::client::set_minimap_altitude_indicator_level as SetMinimapAttitudeIndicatorLevel;
pub use crate::natives::client::set_minimap_block_waypoint as SetMinimapBlockWaypoint;
pub use crate::natives::client::set_minimap_clip_type as SetMinimapClipType;
pub use crate::natives::client::set_minimap_component as SetMinimapComponent;
pub use crate::natives::client::set_minimap_component_position as SetMinimapComponentPosition;
pub use crate::natives::client::set_minimap_fow_reveal_coordinate as SetMinimapFowRevealCoordinate;
pub use crate::natives::client::set_minimap_golf_course as SetMinimapGolfCourse;
pub use crate::natives::client::set_minimap_golf_course_off as SetMinimapGolfCourseOff;
pub use crate::natives::client::set_minimap_hide_fow as SetMinimapHideFow;
pub use crate::natives::client::set_minimap_in_prologue as SetMinimapInPrologue;
pub use crate::natives::client::set_minimap_in_spectator_mode as SetMinimapInSpectatorMode;
pub use crate::natives::client::set_minimap_overlay_display as SetMinimapOverlayDisplay;
#[doc(hidden)]
pub use crate::natives::client::set_minimap_hide_fow as SetMinimapRevealed;
#[doc(hidden)]
pub use crate::natives::client::set_minimap_sonar_sweep as SetMinimapSonarEnabled;
pub use crate::natives::client::set_minimap_sonar_sweep as SetMinimapSonarSweep;
pub use crate::natives::client::set_mission_flag as SetMissionFlag;
pub use crate::natives::client::set_mission_name as SetMissionName;
pub use crate::natives::client::set_mission_name_2 as SetMissionName_2;
pub use crate::natives::client::set_mission_train_as_no_longer_needed as SetMissionTrainAsNoLongerNeeded;
pub use crate::natives::client::set_mission_train_coords as SetMissionTrainCoords;
pub use crate::natives::client::set_mobile_phone_dof_state as SetMobilePhoneDofState;
pub use crate::natives::client::set_mobile_phone_position as SetMobilePhonePosition;
pub use crate::natives::client::set_mobile_phone_radio_state as SetMobilePhoneRadioState;
pub use crate::natives::client::set_mobile_phone_rotation as SetMobilePhoneRotation;
pub use crate::natives::client::set_mobile_phone_scale as SetMobilePhoneScale;
#[doc(hidden)]
pub use crate::natives::client::set_mobile_phone_dof_state as SetMobilePhoneUnk;
pub use crate::natives::client::set_mobile_radio_enabled_during_gameplay as SetMobileRadioEnabledDuringGameplay;
pub use crate::natives::client::set_model_as_no_longer_needed as SetModelAsNoLongerNeeded;
pub use crate::natives::client::set_model_headlight_configuration as SetModelHeadlightConfiguration;
pub use crate::natives::client::set_mounted_weapon_target as SetMountedWeaponTarget;
#[doc(hidden)]
pub use crate::natives::client::set_mouse_cursor_this_frame as SetMouseCursorActiveThisFrame;
#[doc(hidden)]
pub use crate::natives::client::set_mouse_cursor_style as SetMouseCursorSprite;
pub use crate::natives::client::set_mouse_cursor_style as SetMouseCursorStyle;
pub use crate::natives::client::set_mouse_cursor_this_frame as SetMouseCursorThisFrame;
pub use crate::natives::client::set_mouse_cursor_visible as SetMouseCursorVisible;
#[doc(hidden)]
pub use crate::natives::client::set_mouse_cursor_visible as SetMouseCursorVisibleInMenus;
pub use crate::natives::client::set_movement_mode_override as SetMovementModeOverride;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_disable_player_health_sync as SetMpGamerHealthBarDisplay;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_override_player_health as SetMpGamerHealthBarMax;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_visibility_all as SetMpGamerTag;
pub use crate::natives::client::set_mp_gamer_tag_alpha as SetMpGamerTagAlpha;
pub use crate::natives::client::set_mp_gamer_tag_big_text as SetMpGamerTagBigText;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_big_text as SetMpGamerTagChatting;
#[doc(hidden)]
pub use crate::natives::client::create_mp_gamer_tag_with_crew_color as SetMpGamerTagColor;
pub use crate::natives::client::set_mp_gamer_tag_colour as SetMpGamerTagColour;
pub use crate::natives::client::set_mp_gamer_tag_disable_player_health_sync as SetMpGamerTagDisablePlayerHealthSync;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_visibility_all as SetMpGamerTagEnabled;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_health_bar_colour as SetMpGamerTagHealthBarColor;
pub use crate::natives::client::set_mp_gamer_tag_health_bar_colour as SetMpGamerTagHealthBarColour;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_use_vehicle_health as SetMpGamerTagIcons;
pub use crate::natives::client::set_mp_gamer_tag_mp_bag_large_count as SetMpGamerTagMpBagLargeCount;
pub use crate::natives::client::set_mp_gamer_tag_name as SetMpGamerTagName;
pub use crate::natives::client::set_mp_gamer_tag_override_player_health as SetMpGamerTagOverridePlayerHealth;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_mp_bag_large_count as SetMpGamerTagUnk;
pub use crate::natives::client::set_mp_gamer_tag_use_vehicle_health as SetMpGamerTagUseVehicleHealth;
pub use crate::natives::client::set_mp_gamer_tag_visibility as SetMpGamerTagVisibility;
pub use crate::natives::client::set_mp_gamer_tag_visibility_all as SetMpGamerTagVisibilityAll;
pub use crate::natives::client::set_mp_gamer_tag_wanted_level as SetMpGamerTagWantedLevel;
#[doc(hidden)]
pub use crate::natives::client::set_mp_gamer_tag_visibility_all as SetMpGamerTag_;
pub use crate::natives::client::set_mp_gamer_tags_use_vehicle_behavior as SetMpGamerTagsUseVehicleBehavior;
pub use crate::natives::client::set_mp_gamer_tags_visible_distance as SetMpGamerTagsVisibleDistance;
pub use crate::natives::client::set_multiplayer_bank_cash as SetMultiplayerBankCash;
pub use crate::natives::client::set_multiplayer_hud_cash as SetMultiplayerHudCash;
pub use crate::natives::client::set_multiplayer_wallet_cash as SetMultiplayerWalletCash;
pub use crate::natives::client::set_network_cutscene_entities as SetNetworkCutsceneEntities;
pub use crate::natives::client::set_network_enable_vehicle_position_correction as SetNetworkEnableVehiclePositionCorrection;
pub use crate::natives::client::set_network_id_always_exists_for_player as SetNetworkIdAlwaysExistsForPlayer;
pub use crate::natives::client::set_network_id_can_migrate as SetNetworkIdCanMigrate;
pub use crate::natives::client::set_network_id_exists_on_all_machines as SetNetworkIdExistsOnAllMachines;
#[doc(hidden)]
pub use crate::natives::client::set_network_id_always_exists_for_player as SetNetworkIdSyncToPlayer;
pub use crate::natives::client::set_network_id_visible_in_cutscene as SetNetworkIdVisibleInCutscene;
#[doc(hidden)]
pub use crate::natives::client::set_network_vehicle_as_ghost as SetNetworkObjectNonContact;
pub use crate::natives::client::set_network_vehicle_as_ghost as SetNetworkVehicleAsGhost;
#[doc(hidden)]
pub use crate::natives::client::set_network_vehicle_position_update_multiplier as SetNetworkVehicleBlenderDistanceMultiplier;
pub use crate::natives::client::set_network_vehicle_position_update_multiplier as SetNetworkVehiclePositionUpdateMultiplier;
pub use crate::natives::client::set_network_vehicle_respot_timer as SetNetworkVehicleRespotTimer;
pub use crate::natives::client::set_new_waypoint as SetNewWaypoint;
pub use crate::natives::client::set_next_desired_move_state as SetNextDesiredMoveState;
pub use crate::natives::client::set_next_player_tcmodifier as SetNextPlayerTcmodifier;
#[doc(hidden)]
pub use crate::natives::client::clear_restart_custom_position as SetNextRespawnToCustom;
pub use crate::natives::client::set_nightvision as SetNightvision;
pub use crate::natives::client::set_nitrous_is_active as SetNitrousIsActive;
pub use crate::natives::client::set_no_loading_screen as SetNoLoadingScreen;
pub use crate::natives::client::set_noiseoveride as SetNoiseoveride;
pub use crate::natives::client::set_noisinessoveride as SetNoisinessoveride;
#[doc(hidden)]
pub use crate::natives::client::set_minimap_in_prologue as SetNorthYanktonMap;
#[doc(hidden)]
pub use crate::natives::client::thefeed_set_next_post_background_color as SetNotificationBackgroundColor;
#[doc(hidden)]
pub use crate::natives::client::set_colour_of_next_text_component as SetNotificationColorNext;
#[doc(hidden)]
pub use crate::natives::client::thefeed_set_animpostfx_color as SetNotificationFlashColor;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_messagetext as SetNotificationMessage;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_messagetext_with_crew_tag as SetNotificationMessageClanTag;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_messagetext_with_crew_tag_and_additional_icon as SetNotificationMessageClanTag_2;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_stats as SetNotificationMessage_2;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_messagetext_gxt_entry as SetNotificationMessage_3;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_thefeed_post_messagetext_tu as SetNotificationMessage_4;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_thefeed_post as SetNotificationTextEntry;
pub use crate::natives::client::set_nui_focus as SetNuiFocus;
pub use crate::natives::client::set_nui_focus_keep_input as SetNuiFocusKeepInput;
pub use crate::natives::client::set_nui_zindex as SetNuiZindex;
pub use crate::natives::client::set_number_of_parked_vehicles as SetNumberOfParkedVehicles;
pub use crate::natives::client::set_object_allow_low_lod_buoyancy as SetObjectAllowLowLodBuoyancy;
pub use crate::natives::client::set_object_as_no_longer_needed as SetObjectAsNoLongerNeeded;
#[doc(hidden)]
pub use crate::natives::client::set_object_allow_low_lod_buoyancy as SetObjectCanClimbOn;
#[doc(hidden)]
pub use crate::natives::client::n_0x3b2fd68db5f8331c as SetObjectColour;
pub use crate::natives::client::set_object_force_vehicles_to_avoid as SetObjectForceVehiclesToAvoid;
pub use crate::natives::client::set_object_light_color as SetObjectLightColor;
pub use crate::natives::client::set_object_physics_params as SetObjectPhysicsParams;
#[doc(hidden)]
pub use crate::natives::client::set_object_force_vehicles_to_avoid as SetObjectSomething;
pub use crate::natives::client::set_object_stunt_prop_duration as SetObjectStuntPropDuration;
pub use crate::natives::client::set_object_stunt_prop_speedup as SetObjectStuntPropSpeedup;
pub use crate::natives::client::set_object_targettable as SetObjectTargettable;
pub use crate::natives::client::set_object_targettable_by_player as SetObjectTargettableByPlayer;
#[doc(hidden)]
pub use crate::natives::client::set_object_texture_variation as SetObjectTextureVariant;
pub use crate::natives::client::set_object_texture_variation as SetObjectTextureVariation;
pub use crate::natives::client::set_open_rear_doors_on_explosion as SetOpenRearDoorsOnExplosion;
pub use crate::natives::client::set_oppressor_transform_state as SetOppressorTransformState;
pub use crate::natives::client::set_override_nitrous_level as SetOverrideNitrousLevel;
pub use crate::natives::client::set_override_weather as SetOverrideWeather;
pub use crate::natives::client::set_pad_shake as SetPadShake;
pub use crate::natives::client::set_parachute_task_target as SetParachuteTaskTarget;
pub use crate::natives::client::set_parachute_task_thrust as SetParachuteTaskThrust;
pub use crate::natives::client::set_parked_vehicle_density_multiplier_this_frame as SetParkedVehicleDensityMultiplierThisFrame;
#[doc(hidden)]
pub use crate::natives::client::set_particle_fx_override as SetParticleFxAssetOldToNew;
#[doc(hidden)]
pub use crate::natives::client::n_0x5f6df3d92271e8a1 as SetParticleFxBloodScale;
pub use crate::natives::client::set_particle_fx_bullet_impact_scale as SetParticleFxBulletImpactScale;
pub use crate::natives::client::set_particle_fx_cam_inside_nonplayer_vehicle as SetParticleFxCamInsideNonplayerVehicle;
pub use crate::natives::client::set_particle_fx_cam_inside_vehicle as SetParticleFxCamInsideVehicle;
pub use crate::natives::client::set_particle_fx_looped_alpha as SetParticleFxLoopedAlpha;
pub use crate::natives::client::set_particle_fx_looped_colour as SetParticleFxLoopedColour;
pub use crate::natives::client::set_particle_fx_looped_evolution as SetParticleFxLoopedEvolution;
pub use crate::natives::client::set_particle_fx_looped_far_clip_dist as SetParticleFxLoopedFarClipDist;
pub use crate::natives::client::set_particle_fx_looped_offsets as SetParticleFxLoopedOffsets;
#[doc(hidden)]
pub use crate::natives::client::set_particle_fx_looped_far_clip_dist as SetParticleFxLoopedRange;
pub use crate::natives::client::set_particle_fx_looped_scale as SetParticleFxLoopedScale;
pub use crate::natives::client::set_particle_fx_non_looped_alpha as SetParticleFxNonLoopedAlpha;
pub use crate::natives::client::set_particle_fx_non_looped_colour as SetParticleFxNonLoopedColour;
pub use crate::natives::client::set_particle_fx_non_looped_emitter_scale as SetParticleFxNonLoopedEmitterScale;
pub use crate::natives::client::set_particle_fx_override as SetParticleFxOverride;
pub use crate::natives::client::set_particle_fx_shootout_boat as SetParticleFxShootoutBoat;
pub use crate::natives::client::set_pause_menu_active as SetPauseMenuActive;
pub use crate::natives::client::set_pause_menu_ped_lighting as SetPauseMenuPedLighting;
pub use crate::natives::client::set_pause_menu_ped_sleep_state as SetPauseMenuPedSleepState;
pub use crate::natives::client::set_ped_accuracy as SetPedAccuracy;
#[doc(hidden)]
pub use crate::natives::client::set_ped_has_ai_blip as SetPedAiBlip;
pub use crate::natives::client::set_ped_ai_blip_forced_on as SetPedAiBlipForcedOn;
pub use crate::natives::client::set_ped_ai_blip_gang_id as SetPedAiBlipGangId;
pub use crate::natives::client::set_ped_ai_blip_has_cone as SetPedAiBlipHasCone;
pub use crate::natives::client::set_ped_ai_blip_notice_range as SetPedAiBlipNoticeRange;
pub use crate::natives::client::set_ped_ai_blip_sprite as SetPedAiBlipSprite;
pub use crate::natives::client::set_ped_alertness as SetPedAlertness;
pub use crate::natives::client::set_ped_allow_vehicles_override as SetPedAllowVehiclesOverride;
pub use crate::natives::client::set_ped_allowed_to_duck as SetPedAllowedToDuck;
pub use crate::natives::client::set_ped_alternate_movement_anim as SetPedAlternateMovementAnim;
pub use crate::natives::client::set_ped_alternate_walk_anim as SetPedAlternateWalkAnim;
pub use crate::natives::client::set_ped_ammo as SetPedAmmo;
pub use crate::natives::client::set_ped_ammo_by_type as SetPedAmmoByType;
pub use crate::natives::client::set_ped_ammo_to_drop as SetPedAmmoToDrop;
pub use crate::natives::client::set_ped_angled_defensive_area as SetPedAngledDefensiveArea;
pub use crate::natives::client::set_ped_ao_blob_rendering as SetPedAoBlobRendering;
pub use crate::natives::client::set_ped_armour as SetPedArmour;
pub use crate::natives::client::set_ped_as_cop as SetPedAsCop;
pub use crate::natives::client::set_ped_as_enemy as SetPedAsEnemy;
pub use crate::natives::client::set_ped_as_group_leader as SetPedAsGroupLeader;
pub use crate::natives::client::set_ped_as_group_member as SetPedAsGroupMember;
pub use crate::natives::client::set_ped_as_no_longer_needed as SetPedAsNoLongerNeeded;
pub use crate::natives::client::set_ped_audio_footstep_loud as SetPedAudioFootstepLoud;
#[doc(hidden)]
pub use crate::natives::client::set_ped_cloth_events_enabled as SetPedAudioFootstepQuiet;
pub use crate::natives::client::set_ped_audio_gender as SetPedAudioGender;
pub use crate::natives::client::set_ped_blend_from_parents as SetPedBlendFromParents;
pub use crate::natives::client::set_ped_blocks_pathing_when_dead as SetPedBlocksPathingWhenDead;
pub use crate::natives::client::set_ped_bounds_orientation as SetPedBoundsOrientation;
pub use crate::natives::client::set_ped_can_arm_ik as SetPedCanArmIk;
pub use crate::natives::client::set_ped_can_be_dragged_out as SetPedCanBeDraggedOut;
pub use crate::natives::client::set_ped_can_be_knocked_off_vehicle as SetPedCanBeKnockedOffVehicle;
pub use crate::natives::client::set_ped_can_be_shot_in_vehicle as SetPedCanBeShotInVehicle;
pub use crate::natives::client::set_ped_can_be_targeted_when_injured as SetPedCanBeTargetedWhenInjured;
pub use crate::natives::client::set_ped_can_be_targeted_without_los as SetPedCanBeTargetedWithoutLos;
pub use crate::natives::client::set_ped_can_be_targetted as SetPedCanBeTargetted;
pub use crate::natives::client::set_ped_can_be_targetted_by_player as SetPedCanBeTargettedByPlayer;
pub use crate::natives::client::set_ped_can_be_targetted_by_team as SetPedCanBeTargettedByTeam;
pub use crate::natives::client::set_ped_can_cower_in_cover as SetPedCanCowerInCover;
pub use crate::natives::client::set_ped_can_evasive_dive as SetPedCanEvasiveDive;
pub use crate::natives::client::set_ped_can_head_ik as SetPedCanHeadIk;
pub use crate::natives::client::set_ped_can_leg_ik as SetPedCanLegIk;
pub use crate::natives::client::set_ped_can_lose_props_on_damage as SetPedCanLosePropsOnDamage;
pub use crate::natives::client::set_ped_can_peek_in_cover as SetPedCanPeekInCover;
pub use crate::natives::client::set_ped_can_play_ambient_anims as SetPedCanPlayAmbientAnims;
pub use crate::natives::client::set_ped_can_play_ambient_base_anims as SetPedCanPlayAmbientBaseAnims;
pub use crate::natives::client::set_ped_can_play_ambient_idles as SetPedCanPlayAmbientIdles;
pub use crate::natives::client::set_ped_can_play_gesture_anims as SetPedCanPlayGestureAnims;
pub use crate::natives::client::set_ped_can_play_injured_anims as SetPedCanPlayInjuredAnims;
pub use crate::natives::client::set_ped_can_play_viseme_anims as SetPedCanPlayVisemeAnims;
pub use crate::natives::client::set_ped_can_ragdoll as SetPedCanRagdoll;
pub use crate::natives::client::set_ped_can_ragdoll_from_player_impact as SetPedCanRagdollFromPlayerImpact;
pub use crate::natives::client::set_ped_can_smash_glass as SetPedCanSmashGlass;
pub use crate::natives::client::set_ped_can_switch_weapon as SetPedCanSwitchWeapon;
pub use crate::natives::client::set_ped_can_teleport_to_group_leader as SetPedCanTeleportToGroupLeader;
pub use crate::natives::client::set_ped_can_torso_ik as SetPedCanTorsoIk;
pub use crate::natives::client::set_ped_can_torso_react_ik as SetPedCanTorsoReactIk;
pub use crate::natives::client::set_ped_can_torso_vehicle_ik as SetPedCanTorsoVehicleIk;
pub use crate::natives::client::set_ped_can_use_auto_conversation_lookat as SetPedCanUseAutoConversationLookat;
pub use crate::natives::client::set_ped_capsule as SetPedCapsule;
pub use crate::natives::client::set_ped_chance_of_firing_blanks as SetPedChanceOfFiringBlanks;
pub use crate::natives::client::set_ped_cloth_events_enabled as SetPedClothEventsEnabled;
pub use crate::natives::client::set_ped_cloth_package_index as SetPedClothPackageIndex;
pub use crate::natives::client::set_ped_cloth_prone as SetPedClothProne;
pub use crate::natives::client::set_ped_collection_component_variation as SetPedCollectionComponentVariation;
pub use crate::natives::client::set_ped_collection_preload_prop_data as SetPedCollectionPreloadPropData;
pub use crate::natives::client::set_ped_collection_preload_variation_data as SetPedCollectionPreloadVariationData;
pub use crate::natives::client::set_ped_collection_prop_index as SetPedCollectionPropIndex;
pub use crate::natives::client::set_ped_combat_ability as SetPedCombatAbility;
pub use crate::natives::client::set_ped_combat_attributes as SetPedCombatAttributes;
pub use crate::natives::client::set_ped_combat_movement as SetPedCombatMovement;
pub use crate::natives::client::set_ped_combat_range as SetPedCombatRange;
pub use crate::natives::client::set_ped_component_variation as SetPedComponentVariation;
pub use crate::natives::client::set_ped_config_flag as SetPedConfigFlag;
pub use crate::natives::client::set_ped_coords_keep_vehicle as SetPedCoordsKeepVehicle;
pub use crate::natives::client::set_ped_coords_no_gang as SetPedCoordsNoGang;
pub use crate::natives::client::set_ped_cover_clipset_override as SetPedCoverClipsetOverride;
pub use crate::natives::client::set_ped_cower_hash as SetPedCowerHash;
pub use crate::natives::client::set_ped_current_weapon_visible as SetPedCurrentWeaponVisible;
pub use crate::natives::client::set_ped_cycle_vehicle_weapons_only as SetPedCycleVehicleWeaponsOnly;
#[doc(hidden)]
pub use crate::natives::client::add_ped_decoration_from_hashes as SetPedDecoration;
pub use crate::natives::client::set_ped_default_component_variation as SetPedDefaultComponentVariation;
pub use crate::natives::client::set_ped_defensive_area_attached_to_ped as SetPedDefensiveAreaAttachedToPed;
pub use crate::natives::client::set_ped_defensive_area_direction as SetPedDefensiveAreaDirection;
pub use crate::natives::client::set_ped_defensive_sphere_attached_to_ped as SetPedDefensiveSphereAttachedToPed;
pub use crate::natives::client::set_ped_defensive_sphere_attached_to_vehicle as SetPedDefensiveSphereAttachedToVehicle;
pub use crate::natives::client::set_ped_density_multiplier_this_frame as SetPedDensityMultiplierThisFrame;
pub use crate::natives::client::set_ped_desired_heading as SetPedDesiredHeading;
pub use crate::natives::client::set_ped_desired_move_blend_ratio as SetPedDesiredMoveBlendRatio;
pub use crate::natives::client::set_ped_dies_in_sinking_vehicle as SetPedDiesInSinkingVehicle;
pub use crate::natives::client::set_ped_dies_in_vehicle as SetPedDiesInVehicle;
pub use crate::natives::client::set_ped_dies_in_water as SetPedDiesInWater;
pub use crate::natives::client::set_ped_dies_instantly_in_water as SetPedDiesInstantlyInWater;
pub use crate::natives::client::set_ped_dies_when_injured as SetPedDiesWhenInjured;
pub use crate::natives::client::set_ped_drive_by_clipset_override as SetPedDriveByClipsetOverride;
pub use crate::natives::client::set_ped_drops_inventory_weapon as SetPedDropsInventoryWeapon;
pub use crate::natives::client::set_ped_drops_weapon as SetPedDropsWeapon;
pub use crate::natives::client::set_ped_drops_weapons_when_dead as SetPedDropsWeaponsWhenDead;
pub use crate::natives::client::set_ped_ducking as SetPedDucking;
pub use crate::natives::client::set_ped_emissive_intensity as SetPedEmissiveIntensity;
pub use crate::natives::client::set_ped_enable_weapon_blocking as SetPedEnableWeaponBlocking;
#[doc(hidden)]
pub use crate::natives::client::is_entity_attached_to_handler_frame as SetPedEnabledBikeRingtone;
#[doc(hidden)]
pub use crate::natives::client::set_ped_has_ai_blip as SetPedEnemyAiBlip;
pub use crate::natives::client::set_ped_enveff_color_modulator as SetPedEnveffColorModulator;
pub use crate::natives::client::set_ped_enveff_scale as SetPedEnveffScale;
pub use crate::natives::client::set_ped_eye_color as SetPedEyeColor;
pub use crate::natives::client::set_ped_face_feature as SetPedFaceFeature;
#[doc(hidden)]
pub use crate::natives::client::add_ped_decoration_from_hashes_in_corona as SetPedFacialDecoration;
pub use crate::natives::client::set_ped_firing_pattern as SetPedFiringPattern;
pub use crate::natives::client::set_ped_flee_attributes as SetPedFleeAttributes;
pub use crate::natives::client::set_ped_gadget as SetPedGadget;
pub use crate::natives::client::set_ped_generates_dead_body_events as SetPedGeneratesDeadBodyEvents;
pub use crate::natives::client::set_ped_gesture_group as SetPedGestureGroup;
pub use crate::natives::client::set_ped_get_out_upside_down_vehicle as SetPedGetOutUpsideDownVehicle;
pub use crate::natives::client::set_ped_gravity as SetPedGravity;
pub use crate::natives::client::set_ped_group_member_passenger_index as SetPedGroupMemberPassengerIndex;
#[doc(hidden)]
pub use crate::natives::client::set_ped_hair_tint as SetPedHairColor;
pub use crate::natives::client::set_ped_hair_tint as SetPedHairTint;
pub use crate::natives::client::set_ped_has_ai_blip as SetPedHasAiBlip;
pub use crate::natives::client::set_ped_has_ai_blip_with_color as SetPedHasAiBlipWithColor;
pub use crate::natives::client::set_ped_head_blend_data as SetPedHeadBlendData;
pub use crate::natives::client::set_ped_head_overlay as SetPedHeadOverlay;
pub use crate::natives::client::set_ped_head_overlay_color as SetPedHeadOverlayColor;
pub use crate::natives::client::set_ped_hearing_range as SetPedHearingRange;
pub use crate::natives::client::set_ped_heatscale_override as SetPedHeatscaleOverride;
pub use crate::natives::client::set_ped_helmet as SetPedHelmet;
pub use crate::natives::client::set_ped_helmet_flag as SetPedHelmetFlag;
pub use crate::natives::client::set_ped_helmet_prop_index as SetPedHelmetPropIndex;
pub use crate::natives::client::set_ped_helmet_texture_index as SetPedHelmetTextureIndex;
pub use crate::natives::client::set_ped_helmet_unk as SetPedHelmetUnk;
pub use crate::natives::client::set_ped_highly_perceptive as SetPedHighlyPerceptive;
pub use crate::natives::client::set_ped_id_range as SetPedIdRange;
#[doc(hidden)]
pub use crate::natives::client::set_ped_emissive_intensity as SetPedIlluminatedClothingGlowIntensity;
pub use crate::natives::client::set_ped_in_vehicle_context as SetPedInVehicleContext;
pub use crate::natives::client::set_ped_increased_avoidance_radius as SetPedIncreasedAvoidanceRadius;
pub use crate::natives::client::set_ped_infinite_ammo as SetPedInfiniteAmmo;
pub use crate::natives::client::set_ped_infinite_ammo_clip as SetPedInfiniteAmmoClip;
pub use crate::natives::client::set_ped_into_vehicle as SetPedIntoVehicle;
pub use crate::natives::client::set_ped_is_drunk as SetPedIsDrunk;
pub use crate::natives::client::set_ped_keep_task as SetPedKeepTask;
pub use crate::natives::client::set_ped_leg_ik_mode as SetPedLegIkMode;
pub use crate::natives::client::set_ped_lod_multiplier as SetPedLodMultiplier;
pub use crate::natives::client::set_ped_max_health as SetPedMaxHealth;
pub use crate::natives::client::set_ped_max_move_blend_ratio as SetPedMaxMoveBlendRatio;
pub use crate::natives::client::set_ped_max_time_in_water as SetPedMaxTimeInWater;
pub use crate::natives::client::set_ped_max_time_underwater as SetPedMaxTimeUnderwater;
pub use crate::natives::client::set_ped_melee_combat_limits as SetPedMeleeCombatLimits;
pub use crate::natives::client::set_ped_min_ground_time_for_stungun as SetPedMinGroundTimeForStungun;
pub use crate::natives::client::set_ped_min_move_blend_ratio as SetPedMinMoveBlendRatio;
pub use crate::natives::client::set_ped_model_health_config as SetPedModelHealthConfig;
pub use crate::natives::client::set_ped_model_is_suppressed as SetPedModelIsSuppressed;
pub use crate::natives::client::set_ped_model_personality as SetPedModelPersonality;
pub use crate::natives::client::set_ped_money as SetPedMoney;
pub use crate::natives::client::set_ped_motion_blur as SetPedMotionBlur;
pub use crate::natives::client::set_ped_move_anims_blend_out as SetPedMoveAnimsBlendOut;
pub use crate::natives::client::set_ped_move_rate_override as SetPedMoveRateOverride;
pub use crate::natives::client::set_ped_movement_clipset as SetPedMovementClipset;
#[doc(hidden)]
pub use crate::natives::client::stop_current_playing_speech as SetPedMute;
pub use crate::natives::client::set_ped_name_debug as SetPedNameDebug;
pub use crate::natives::client::set_ped_never_leaves_group as SetPedNeverLeavesGroup;
pub use crate::natives::client::set_ped_non_creation_area as SetPedNonCreationArea;
pub use crate::natives::client::set_ped_panic_exit_scenario as SetPedPanicExitScenario;
pub use crate::natives::client::set_ped_parachute_tint_index as SetPedParachuteTintIndex;
pub use crate::natives::client::set_ped_path_avoid_fire as SetPedPathAvoidFire;
pub use crate::natives::client::set_ped_path_can_drop_from_height as SetPedPathCanDropFromHeight;
pub use crate::natives::client::set_ped_path_can_use_climbovers as SetPedPathCanUseClimbovers;
pub use crate::natives::client::set_ped_path_can_use_ladders as SetPedPathCanUseLadders;
pub use crate::natives::client::set_ped_path_climb_cost_modifier as SetPedPathClimbCostModifier;
pub use crate::natives::client::set_ped_path_may_enter_water as SetPedPathMayEnterWater;
pub use crate::natives::client::set_ped_path_prefer_to_avoid_water as SetPedPathPreferToAvoidWater;
pub use crate::natives::client::set_ped_paths_back_to_original as SetPedPathsBackToOriginal;
pub use crate::natives::client::set_ped_paths_in_area as SetPedPathsInArea;
#[doc(hidden)]
pub use crate::natives::client::set_ped_path_may_enter_water as SetPedPathsWidthPlant;
pub use crate::natives::client::set_ped_phone_palette_idx as SetPedPhonePaletteIdx;
pub use crate::natives::client::set_ped_pinned_down as SetPedPinnedDown;
pub use crate::natives::client::set_ped_plays_head_on_horn_anim_when_dies_in_vehicle as SetPedPlaysHeadOnHornAnimWhenDiesInVehicle;
pub use crate::natives::client::set_ped_population_budget as SetPedPopulationBudget;
pub use crate::natives::client::set_ped_preferred_cover_set as SetPedPreferredCoverSet;
pub use crate::natives::client::set_ped_preload_prop_data as SetPedPreloadPropData;
pub use crate::natives::client::set_ped_preload_variation_data as SetPedPreloadVariationData;
pub use crate::natives::client::set_ped_primary_lookat as SetPedPrimaryLookat;
pub use crate::natives::client::set_ped_prop_index as SetPedPropIndex;
pub use crate::natives::client::set_ped_race_and_voice_group as SetPedRaceAndVoiceGroup;
#[doc(hidden)]
pub use crate::natives::client::set_ragdoll_blocking_flags as SetPedRagdollBlockingFlags;
pub use crate::natives::client::set_ped_ragdoll_force_fall as SetPedRagdollForceFall;
pub use crate::natives::client::set_ped_ragdoll_on_collision as SetPedRagdollOnCollision;
pub use crate::natives::client::set_ped_random_component_variation as SetPedRandomComponentVariation;
pub use crate::natives::client::set_ped_random_props as SetPedRandomProps;
pub use crate::natives::client::set_ped_relationship_group_default_hash as SetPedRelationshipGroupDefaultHash;
pub use crate::natives::client::set_ped_relationship_group_hash as SetPedRelationshipGroupHash;
pub use crate::natives::client::set_ped_reserve_parachute_tint_index as SetPedReserveParachuteTintIndex;
pub use crate::natives::client::set_ped_reset_flag as SetPedResetFlag;
#[doc(hidden)]
pub use crate::natives::client::set_ped_voice_full as SetPedScream;
pub use crate::natives::client::set_ped_scuba_gear_variation as SetPedScubaGearVariation;
pub use crate::natives::client::set_ped_seeing_range as SetPedSeeingRange;
pub use crate::natives::client::set_ped_shoot_ordnance_weapon as SetPedShootOrdnanceWeapon;
pub use crate::natives::client::set_ped_shoot_rate as SetPedShootRate;
pub use crate::natives::client::set_ped_shoots_at_coord as SetPedShootsAtCoord;
pub use crate::natives::client::set_ped_should_play_directed_scenario_exit as SetPedShouldPlayDirectedScenarioExit;
pub use crate::natives::client::set_ped_should_play_flee_scenario_exit as SetPedShouldPlayFleeScenarioExit;
pub use crate::natives::client::set_ped_should_play_immediate_scenario_exit as SetPedShouldPlayImmediateScenarioExit;
pub use crate::natives::client::set_ped_should_play_normal_scenario_exit as SetPedShouldPlayNormalScenarioExit;
pub use crate::natives::client::set_ped_sphere_defensive_area as SetPedSphereDefensiveArea;
pub use crate::natives::client::set_ped_stay_in_vehicle_when_jacked as SetPedStayInVehicleWhenJacked;
pub use crate::natives::client::set_ped_stealth_movement as SetPedStealthMovement;
pub use crate::natives::client::set_ped_steers_around_objects as SetPedSteersAroundObjects;
pub use crate::natives::client::set_ped_steers_around_peds as SetPedSteersAroundPeds;
pub use crate::natives::client::set_ped_steers_around_vehicles as SetPedSteersAroundVehicles;
pub use crate::natives::client::set_ped_strafe_clipset as SetPedStrafeClipset;
pub use crate::natives::client::set_ped_suffers_critical_hits as SetPedSuffersCriticalHits;
pub use crate::natives::client::set_ped_survives_being_out_of_water as SetPedSurvivesBeingOutOfWater;
pub use crate::natives::client::set_ped_sweat as SetPedSweat;
#[doc(hidden)]
pub use crate::natives::client::request_tennis_banks as SetPedTalk;
pub use crate::natives::client::set_ped_target_loss_response as SetPedTargetLossResponse;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_individual_doors_locked as SetPedTargettableVehicleDestroy;
pub use crate::natives::client::set_ped_to_inform_respected_friends as SetPedToInformRespectedFriends;
pub use crate::natives::client::set_ped_to_load_cover as SetPedToLoadCover;
pub use crate::natives::client::set_ped_to_ragdoll as SetPedToRagdoll;
pub use crate::natives::client::set_ped_to_ragdoll_with_fall as SetPedToRagdollWithFall;
pub use crate::natives::client::set_ped_turning_thresholds as SetPedTurningThresholds;
pub use crate::natives::client::set_ped_using_action_mode as SetPedUsingActionMode;
pub use crate::natives::client::set_ped_vehicle_forced_seat_usage as SetPedVehicleForcedSeatUsage;
pub use crate::natives::client::set_ped_visual_field_center_angle as SetPedVisualFieldCenterAngle;
pub use crate::natives::client::set_ped_visual_field_max_angle as SetPedVisualFieldMaxAngle;
pub use crate::natives::client::set_ped_visual_field_max_elevation_angle as SetPedVisualFieldMaxElevationAngle;
pub use crate::natives::client::set_ped_visual_field_min_angle as SetPedVisualFieldMinAngle;
pub use crate::natives::client::set_ped_visual_field_min_elevation_angle as SetPedVisualFieldMinElevationAngle;
pub use crate::natives::client::set_ped_visual_field_peripheral_range as SetPedVisualFieldPeripheralRange;
pub use crate::natives::client::set_ped_voice_full as SetPedVoiceFull;
pub use crate::natives::client::set_ped_voice_group as SetPedVoiceGroup;
pub use crate::natives::client::set_ped_voice_group_race as SetPedVoiceGroupRace;
pub use crate::natives::client::set_ped_walla_density as SetPedWallaDensity;
pub use crate::natives::client::set_ped_waypoint_route_offset as SetPedWaypointRouteOffset;
pub use crate::natives::client::set_ped_weapon_livery_color as SetPedWeaponLiveryColor;
pub use crate::natives::client::set_ped_weapon_movement_clipset as SetPedWeaponMovementClipset;
pub use crate::natives::client::set_ped_weapon_tint_index as SetPedWeaponTintIndex;
pub use crate::natives::client::set_ped_wetness_enabled_this_frame as SetPedWetnessEnabledThisFrame;
pub use crate::natives::client::set_ped_wetness_height as SetPedWetnessHeight;
#[doc(hidden)]
pub use crate::natives::client::cell_cam_set_lean as SetPhoneLean;
pub use crate::natives::client::set_pick_up_by_cargobob_disabled as SetPickUpByCargobobDisabled;
pub use crate::natives::client::set_pickup_ammo_amount_scaler as SetPickupAmmoAmountScaler;
pub use crate::natives::client::set_pickup_generation_range_multiplier as SetPickupGenerationRangeMultiplier;
pub use crate::natives::client::set_pickup_hidden_when_uncollectable as SetPickupHiddenWhenUncollectable;
pub use crate::natives::client::set_pickup_regeneration_time as SetPickupRegenerationTime;
pub use crate::natives::client::set_pickup_rope_length_for_cargobob as SetPickupRopeLengthForCargobob;
pub use crate::natives::client::set_pickup_uncollectable as SetPickupUncollectable;
pub use crate::natives::client::set_plane_avoids_others as SetPlaneAvoidsOthers;
pub use crate::natives::client::set_plane_control_sections_should_break_off_from_explosions as SetPlaneControlSectionsShouldBreakOffFromExplosions;
pub use crate::natives::client::set_plane_engine_health as SetPlaneEngineHealth;
#[doc(hidden)]
pub use crate::natives::client::set_task_vehicle_goto_plane_min_height_above_terrain as SetPlaneMinHeightAboveGround;
#[doc(hidden)]
pub use crate::natives::client::set_task_vehicle_goto_plane_min_height_above_terrain as SetPlaneMinHeightAboveTerrain;
pub use crate::natives::client::set_plane_propellers_health as SetPlanePropellersHealth;
pub use crate::natives::client::set_plane_resist_to_explosion as SetPlaneResistToExplosion;
pub use crate::natives::client::set_plane_section_damage_scale as SetPlaneSectionDamageScale;
pub use crate::natives::client::set_plane_turbulence_multiplier as SetPlaneTurbulenceMultiplier;
#[doc(hidden)]
pub use crate::natives::client::set_disable_vehicle_flight_nozzle_position as SetPlaneVtolAnimationDisabled;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_flight_nozzle_position as SetPlaneVtolDesiredDirection;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_flight_nozzle_position_immediate as SetPlaneVtolDirection;
pub use crate::natives::client::set_playback_speed as SetPlaybackSpeed;
pub use crate::natives::client::set_playback_to_use_ai as SetPlaybackToUseAi;
pub use crate::natives::client::set_playback_to_use_ai_try_to_revert_back_later as SetPlaybackToUseAiTryToRevertBackLater;
pub use crate::natives::client::set_player_air_defense_zone_flag as SetPlayerAirDefenseZoneFlag;
pub use crate::natives::client::set_player_angry as SetPlayerAngry;
#[doc(hidden)]
pub use crate::natives::client::set_fake_pausemap_player_position_this_frame as SetPlayerBlipPositionThisFrame;
pub use crate::natives::client::set_player_bluetooth_state as SetPlayerBluetoothState;
pub use crate::natives::client::set_player_can_be_hassled_by_gangs as SetPlayerCanBeHassledByGangs;
pub use crate::natives::client::set_player_can_do_drive_by as SetPlayerCanDoDriveBy;
pub use crate::natives::client::set_player_can_leave_parachute_smoke_trail as SetPlayerCanLeaveParachuteSmokeTrail;
pub use crate::natives::client::set_player_can_use_cover as SetPlayerCanUseCover;
#[doc(hidden)]
pub use crate::natives::client::change_fake_mp_cash as SetPlayerCashChange;
pub use crate::natives::client::set_player_cloth_lock_counter as SetPlayerClothLockCounter;
pub use crate::natives::client::set_player_cloth_package_index as SetPlayerClothPackageIndex;
pub use crate::natives::client::set_player_cloth_pin_frames as SetPlayerClothPinFrames;
pub use crate::natives::client::set_player_control as SetPlayerControl;
pub use crate::natives::client::set_player_fall_distance as SetPlayerFallDistance;
pub use crate::natives::client::set_player_force_skip_aim_intro as SetPlayerForceSkipAimIntro;
pub use crate::natives::client::set_player_forced_aim as SetPlayerForcedAim;
pub use crate::natives::client::set_player_forced_zoom as SetPlayerForcedZoom;
pub use crate::natives::client::set_player_has_reserve_parachute as SetPlayerHasReserveParachute;
pub use crate::natives::client::set_player_health_recharge_limit as SetPlayerHealthRechargeLimit;
pub use crate::natives::client::set_player_health_recharge_multiplier as SetPlayerHealthRechargeMultiplier;
pub use crate::natives::client::set_player_homing_rocket_disabled as SetPlayerHomingRocketDisabled;
#[doc(hidden)]
pub use crate::natives::client::get_player_switch_interp_out_duration as SetPlayerInvertedUp;
pub use crate::natives::client::set_player_invincible as SetPlayerInvincible;
pub use crate::natives::client::set_player_invincible_keep_ragdoll_enabled as SetPlayerInvincibleKeepRagdollEnabled;
pub use crate::natives::client::set_player_invisible_locally as SetPlayerInvisibleLocally;
pub use crate::natives::client::set_player_is_in_animal_form as SetPlayerIsInAnimalForm;
pub use crate::natives::client::set_player_is_in_director_mode as SetPlayerIsInDirectorMode;
pub use crate::natives::client::set_player_kill_fall_height as SetPlayerKillFallHeight;
pub use crate::natives::client::set_player_leave_ped_behind as SetPlayerLeavePedBehind;
pub use crate::natives::client::set_player_lockon as SetPlayerLockon;
pub use crate::natives::client::set_player_lockon_range_override as SetPlayerLockonRangeOverride;
pub use crate::natives::client::set_player_max_armour as SetPlayerMaxArmour;
pub use crate::natives::client::set_player_max_stamina as SetPlayerMaxStamina;
pub use crate::natives::client::set_player_may_not_enter_any_vehicle as SetPlayerMayNotEnterAnyVehicle;
pub use crate::natives::client::set_player_may_only_enter_this_vehicle as SetPlayerMayOnlyEnterThisVehicle;
pub use crate::natives::client::set_player_melee_weapon_damage_modifier as SetPlayerMeleeWeaponDamageModifier;
pub use crate::natives::client::set_player_melee_weapon_defense_modifier as SetPlayerMeleeWeaponDefenseModifier;
pub use crate::natives::client::set_player_model as SetPlayerModel;
pub use crate::natives::client::set_player_noise_multiplier as SetPlayerNoiseMultiplier;
pub use crate::natives::client::set_player_parachute_model_override as SetPlayerParachuteModelOverride;
pub use crate::natives::client::set_player_parachute_pack_model_override as SetPlayerParachutePackModelOverride;
pub use crate::natives::client::set_player_parachute_pack_tint_index as SetPlayerParachutePackTintIndex;
pub use crate::natives::client::set_player_parachute_smoke_trail_color as SetPlayerParachuteSmokeTrailColor;
pub use crate::natives::client::set_player_parachute_tint_index as SetPlayerParachuteTintIndex;
pub use crate::natives::client::set_player_parachute_variation_override as SetPlayerParachuteVariationOverride;
pub use crate::natives::client::set_player_reserve_parachute_model_override as SetPlayerReserveParachuteModelOverride;
pub use crate::natives::client::set_player_reserve_parachute_tint_index as SetPlayerReserveParachuteTintIndex;
pub use crate::natives::client::set_player_reset_flag_prefer_rear_seats as SetPlayerResetFlagPreferRearSeats;
pub use crate::natives::client::set_player_rockstar_editor_disabled as SetPlayerRockstarEditorDisabled;
pub use crate::natives::client::set_player_short_switch_style as SetPlayerShortSwitchStyle;
pub use crate::natives::client::set_player_simulate_aiming as SetPlayerSimulateAiming;
pub use crate::natives::client::set_player_sneaking_noise_multiplier as SetPlayerSneakingNoiseMultiplier;
pub use crate::natives::client::set_player_sprint as SetPlayerSprint;
pub use crate::natives::client::set_player_stamina as SetPlayerStamina;
pub use crate::natives::client::set_player_stealth_perception_modifier as SetPlayerStealthPerceptionModifier;
pub use crate::natives::client::set_player_switch_establishing_shot as SetPlayerSwitchEstablishingShot;
pub use crate::natives::client::set_player_switch_outro as SetPlayerSwitchOutro;
pub use crate::natives::client::set_player_talking_override as SetPlayerTalkingOverride;
pub use crate::natives::client::set_player_target_level as SetPlayerTargetLevel;
pub use crate::natives::client::set_player_targeting_mode as SetPlayerTargetingMode;
pub use crate::natives::client::set_player_tcmodifier_transition as SetPlayerTcmodifierTransition;
pub use crate::natives::client::set_player_team as SetPlayerTeam;
pub use crate::natives::client::set_player_underwater_time_remaining as SetPlayerUnderwaterTimeRemaining;
pub use crate::natives::client::set_player_vehicle_alarm_audio_active as SetPlayerVehicleAlarmAudioActive;
pub use crate::natives::client::set_player_vehicle_damage_modifier as SetPlayerVehicleDamageModifier;
pub use crate::natives::client::set_player_vehicle_defense_modifier as SetPlayerVehicleDefenseModifier;
pub use crate::natives::client::set_player_visible_locally as SetPlayerVisibleLocally;
pub use crate::natives::client::set_player_wanted_centre_position as SetPlayerWantedCentrePosition;
pub use crate::natives::client::set_player_wanted_level as SetPlayerWantedLevel;
pub use crate::natives::client::set_player_wanted_level_no_drop as SetPlayerWantedLevelNoDrop;
pub use crate::natives::client::set_player_wanted_level_now as SetPlayerWantedLevelNow;
pub use crate::natives::client::set_player_weapon_damage_modifier as SetPlayerWeaponDamageModifier;
pub use crate::natives::client::set_player_weapon_defense_modifier as SetPlayerWeaponDefenseModifier;
pub use crate::natives::client::set_player_weapon_defense_modifier_2 as SetPlayerWeaponDefenseModifier_2;
pub use crate::natives::client::set_playerpad_shakes_when_controller_disabled as SetPlayerpadShakesWhenControllerDisabled;
pub use crate::natives::client::set_players_last_vehicle as SetPlayersLastVehicle;
pub use crate::natives::client::set_pm_warningscreen_active as SetPmWarningscreenActive;
pub use crate::natives::client::set_police_focus_will_track_vehicle as SetPoliceFocusWillTrackVehicle;
pub use crate::natives::client::set_police_ignore_player as SetPoliceIgnorePlayer;
pub use crate::natives::client::set_police_radar_blips as SetPoliceRadarBlips;
pub use crate::natives::client::set_pop_control_sphere_this_frame as SetPopControlSphereThisFrame;
pub use crate::natives::client::set_portal_settings_override as SetPortalSettingsOverride;
pub use crate::natives::client::set_position_for_null_conv_ped as SetPositionForNullConvPed;
pub use crate::natives::client::set_positioned_player_vehicle_radio_emitter_enabled as SetPositionedPlayerVehicleRadioEmitterEnabled;
pub use crate::natives::client::set_profile_setting_prologue_complete as SetProfileSettingPrologueComplete;
#[doc(hidden)]
pub use crate::natives::client::use_particle_fx_asset as SetPtfxAssetNextCall;
#[doc(hidden)]
pub use crate::natives::client::set_particle_fx_override as SetPtfxAssetOld_2New;
pub use crate::natives::client::set_race_track_render as SetRaceTrackRender;
pub use crate::natives::client::set_radar_as_exterior_this_frame as SetRadarAsExteriorThisFrame;
pub use crate::natives::client::set_radar_as_interior_this_frame as SetRadarAsInteriorThisFrame;
#[doc(hidden)]
pub use crate::natives::client::set_bigmap_active as SetRadarBigmapEnabled;
pub use crate::natives::client::set_radar_zoom as SetRadarZoom;
#[doc(hidden)]
pub use crate::natives::client::set_radar_zoom_to_distance as SetRadarZoomLevelThisFrame;
pub use crate::natives::client::set_radar_zoom_precise as SetRadarZoomPrecise;
pub use crate::natives::client::set_radar_zoom_to_blip as SetRadarZoomToBlip;
pub use crate::natives::client::set_radar_zoom_to_distance as SetRadarZoomToDistance;
pub use crate::natives::client::set_radio_auto_unfreeze as SetRadioAutoUnfreeze;
pub use crate::natives::client::set_radio_frontend_fade_time as SetRadioFrontendFadeTime;
pub use crate::natives::client::set_radio_retune_down as SetRadioRetuneDown;
pub use crate::natives::client::set_radio_retune_up as SetRadioRetuneUp;
#[doc(hidden)]
pub use crate::natives::client::lock_radio_station as SetRadioStationDisabled;
pub use crate::natives::client::set_radio_station_is_visible as SetRadioStationIsVisible;
pub use crate::natives::client::set_radio_station_music_only as SetRadioStationMusicOnly;
pub use crate::natives::client::set_radio_to_station_index as SetRadioToStationIndex;
pub use crate::natives::client::set_radio_to_station_name as SetRadioToStationName;
pub use crate::natives::client::set_radio_track as SetRadioTrack;
pub use crate::natives::client::set_radio_track_mix as SetRadioTrackMix;
pub use crate::natives::client::set_radius_blip_edge as SetRadiusBlipEdge;
pub use crate::natives::client::set_ragdoll_blocking_flags as SetRagdollBlockingFlags;
#[doc(hidden)]
pub use crate::natives::client::set_rain_level as SetRainFxIntensity;
pub use crate::natives::client::set_rain_level as SetRainLevel;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_receives_ramp_damage as SetRampVehicleReceivesRampDamage;
pub use crate::natives::client::set_random_boats as SetRandomBoats;
pub use crate::natives::client::set_random_boats_in_mp as SetRandomBoatsInMp;
pub use crate::natives::client::set_random_event_flag as SetRandomEventFlag;
pub use crate::natives::client::set_random_seed as SetRandomSeed;
pub use crate::natives::client::set_random_trains as SetRandomTrains;
pub use crate::natives::client::set_random_vehicle_density_multiplier_this_frame as SetRandomVehicleDensityMultiplierThisFrame;
pub use crate::natives::client::set_random_weather_type as SetRandomWeatherType;
pub use crate::natives::client::set_reaction_to_vehicle_siren_disabled as SetReactionToVehicleSirenDisabled;
#[doc(hidden)]
pub use crate::natives::client::set_reaction_to_vehicle_siren_disabled as SetReactionToVehicleWithSirenDisabled;
pub use crate::natives::client::set_reduce_drift_vehicle_suspension as SetReduceDriftVehicleSuspension;
pub use crate::natives::client::set_reduce_ped_model_budget as SetReducePedModelBudget;
pub use crate::natives::client::set_reduce_vehicle_model_budget as SetReduceVehicleModelBudget;
pub use crate::natives::client::set_relationship_between_groups as SetRelationshipBetweenGroups;
pub use crate::natives::client::set_relationship_group_dont_affect_wanted_level as SetRelationshipGroupDontAffectWantedLevel;
pub use crate::natives::client::set_relationship_to_player as SetRelationshipToPlayer;
pub use crate::natives::client::set_render_hd_only as SetRenderHdOnly;
pub use crate::natives::client::set_render_train_as_derailed as SetRenderTrainAsDerailed;
pub use crate::natives::client::set_resource_kvp as SetResourceKvp;
pub use crate::natives::client::set_resource_kvp_float as SetResourceKvpFloat;
pub use crate::natives::client::set_resource_kvp_float_no_sync as SetResourceKvpFloatNoSync;
pub use crate::natives::client::set_resource_kvp_int as SetResourceKvpInt;
pub use crate::natives::client::set_resource_kvp_int_no_sync as SetResourceKvpIntNoSync;
pub use crate::natives::client::set_resource_kvp_no_sync as SetResourceKvpNoSync;
pub use crate::natives::client::set_restart_custom_position as SetRestartCustomPosition;
pub use crate::natives::client::set_rich_presence as SetRichPresence;
pub use crate::natives::client::set_riot_mode_enabled as SetRiotModeEnabled;
pub use crate::natives::client::set_roads_back_to_original as SetRoadsBackToOriginal;
pub use crate::natives::client::set_roads_back_to_original_in_angled_area as SetRoadsBackToOriginalInAngledArea;
pub use crate::natives::client::set_roads_in_angled_area as SetRoadsInAngledArea;
pub use crate::natives::client::set_roads_in_area as SetRoadsInArea;
pub use crate::natives::client::set_rope_length_change_rate as SetRopeLengthChangeRate;
pub use crate::natives::client::set_ropes_create_network_world_state as SetRopesCreateNetworkWorldState;
pub use crate::natives::client::set_run_sprint_multiplier_for_player as SetRunSprintMultiplierForPlayer;
pub use crate::natives::client::set_runtime_texture_argb_data as SetRuntimeTextureArgbData;
pub use crate::natives::client::set_runtime_texture_image as SetRuntimeTextureImage;
pub use crate::natives::client::set_runtime_texture_pixel as SetRuntimeTexturePixel;
pub use crate::natives::client::set_save_house as SetSaveHouse;
pub use crate::natives::client::set_save_menu_active as SetSaveMenuActive;
pub use crate::natives::client::set_save_migration_transaction_id as SetSaveMigrationTransactionId;
#[doc(hidden)]
pub use crate::natives::client::set_scaleform_movie_to_use_super_large_rt as SetScaleformFitRendertarget;
pub use crate::natives::client::set_scaleform_movie_as_no_longer_needed as SetScaleformMovieAsNoLongerNeeded;
pub use crate::natives::client::set_scaleform_movie_to_use_large_rt as SetScaleformMovieToUseLargeRt;
pub use crate::natives::client::set_scaleform_movie_to_use_super_large_rt as SetScaleformMovieToUseSuperLargeRt;
pub use crate::natives::client::set_scaleform_movie_to_use_system_time as SetScaleformMovieToUseSystemTime;
pub use crate::natives::client::set_scenario_group_enabled as SetScenarioGroupEnabled;
pub use crate::natives::client::set_scenario_ped_density_multiplier_this_frame as SetScenarioPedDensityMultiplierThisFrame;
pub use crate::natives::client::set_scenario_peds_spawn_in_sphere_area as SetScenarioPedsSpawnInSphereArea;
pub use crate::natives::client::set_scenario_peds_to_be_returned_by_next_command as SetScenarioPedsToBeReturnedByNextCommand;
pub use crate::natives::client::set_scenario_type_enabled as SetScenarioTypeEnabled;
#[doc(hidden)]
pub use crate::natives::client::set_script_gfx_align as SetScreenDrawPosition;
pub use crate::natives::client::set_script_as_no_longer_needed as SetScriptAsNoLongerNeeded;
pub use crate::natives::client::set_script_gfx_align as SetScriptGfxAlign;
pub use crate::natives::client::set_script_gfx_align_params as SetScriptGfxAlignParams;
pub use crate::natives::client::set_script_gfx_draw_behind_pausemenu as SetScriptGfxDrawBehindPausemenu;
pub use crate::natives::client::set_script_gfx_draw_order as SetScriptGfxDrawOrder;
pub use crate::natives::client::set_script_update_door_audio as SetScriptUpdateDoorAudio;
pub use crate::natives::client::set_script_variable_hud_colour as SetScriptVariableHudColour;
pub use crate::natives::client::set_script_variable_2_hud_colour as SetScriptVariable_2HudColour;
pub use crate::natives::client::set_script_vehicle_generator as SetScriptVehicleGenerator;
pub use crate::natives::client::set_script_with_name_hash_as_no_longer_needed as SetScriptWithNameHashAsNoLongerNeeded;
pub use crate::natives::client::set_scripted_anim_seat_offset as SetScriptedAnimSeatOffset;
pub use crate::natives::client::set_scripted_conversion_coord_this_frame as SetScriptedConversionCoordThisFrame;
pub use crate::natives::client::set_seethrough as SetSeethrough;
pub use crate::natives::client::set_sequence_to_repeat as SetSequenceToRepeat;
#[doc(hidden)]
pub use crate::natives::client::change_fake_mp_cash as SetSingleplayerHudCash;
pub use crate::natives::client::set_siren_keep_on as SetSirenKeepOn;
pub use crate::natives::client::set_siren_with_no_driver as SetSirenWithNoDriver;
pub use crate::natives::client::set_snakeoil_for_entry as SetSnakeoilForEntry;
pub use crate::natives::client::set_snow_level as SetSnowLevel;
pub use crate::natives::client::set_social_club_tour as SetSocialClubTour;
#[doc(hidden)]
pub use crate::natives::client::set_ambient_vehicle_range_multiplier_this_frame as SetSomeVehicleDensityMultiplierThisFrame;
#[doc(hidden)]
pub use crate::natives::client::set_disable_random_trains_this_frame as SetSomethingMultiplierThisFrame;
pub use crate::natives::client::set_special_ability as SetSpecialAbility;
pub use crate::natives::client::set_special_ability_multiplier as SetSpecialAbilityMultiplier;
pub use crate::natives::client::set_special_flight_mode_allowed as SetSpecialFlightModeAllowed;
pub use crate::natives::client::set_special_flight_mode_ratio as SetSpecialFlightModeRatio;
pub use crate::natives::client::set_special_flight_mode_target_ratio as SetSpecialFlightModeTargetRatio;
#[doc(hidden)]
pub use crate::natives::client::set_hover_mode_wing_ratio as SetSpecialflightWingRatio;
pub use crate::natives::client::set_srl_time as SetSrlTime;
pub use crate::natives::client::set_state_bag_value as SetStateBagValue;
pub use crate::natives::client::set_state_of_closest_door_of_type as SetStateOfClosestDoorOfType;
pub use crate::natives::client::set_state_of_rayfire_map_object as SetStateOfRayfireMapObject;
pub use crate::natives::client::set_static_emitter_enabled as SetStaticEmitterEnabled;
pub use crate::natives::client::set_store_enabled as SetStoreEnabled;
#[doc(hidden)]
pub use crate::natives::client::set_script_with_name_hash_as_no_longer_needed as SetStreamedScriptAsNoLongerNeeded;
pub use crate::natives::client::set_streamed_texture_dict_as_no_longer_needed as SetStreamedTextureDictAsNoLongerNeeded;
pub use crate::natives::client::set_streaming as SetStreaming;
pub use crate::natives::client::set_stunt_jumps_can_trigger as SetStuntJumpsCanTrigger;
pub use crate::natives::client::set_submarine_crush_depths as SetSubmarineCrushDepths;
pub use crate::natives::client::set_super_jump_this_frame as SetSuperJumpThisFrame;
pub use crate::natives::client::set_swim_multiplier_for_player as SetSwimMultiplierForPlayer;
#[doc(hidden)]
pub use crate::natives::client::init_synch_scene_audio_with_entity as SetSynchronizedAudioEventPositionThisFrame;
pub use crate::natives::client::set_synchronized_scene_hold_last_frame as SetSynchronizedSceneHoldLastFrame;
pub use crate::natives::client::set_synchronized_scene_looped as SetSynchronizedSceneLooped;
#[doc(hidden)]
pub use crate::natives::client::set_synchronized_scene_hold_last_frame as SetSynchronizedSceneOcclusionPortal;
pub use crate::natives::client::set_synchronized_scene_origin as SetSynchronizedSceneOrigin;
pub use crate::natives::client::set_synchronized_scene_phase as SetSynchronizedScenePhase;
pub use crate::natives::client::set_synchronized_scene_rate as SetSynchronizedSceneRate;
pub use crate::natives::client::set_table_games_camera_this_update as SetTableGamesCameraThisUpdate;
pub use crate::natives::client::set_task_move_network_signal_bool as SetTaskMoveNetworkSignalBool;
pub use crate::natives::client::set_task_move_network_signal_float as SetTaskMoveNetworkSignalFloat;
pub use crate::natives::client::set_task_move_network_signal_float_2 as SetTaskMoveNetworkSignalFloat_2;
#[doc(hidden)]
pub use crate::natives::client::set_task_move_network_signal_bool as SetTaskPropertyBool;
#[doc(hidden)]
pub use crate::natives::client::set_task_move_network_signal_float as SetTaskPropertyFloat;
pub use crate::natives::client::set_task_vehicle_chase_behavior_flag as SetTaskVehicleChaseBehaviorFlag;
pub use crate::natives::client::set_task_vehicle_chase_ideal_pursuit_distance as SetTaskVehicleChaseIdealPursuitDistance;
pub use crate::natives::client::set_task_vehicle_goto_plane_min_height_above_terrain as SetTaskVehicleGotoPlaneMinHeightAboveTerrain;
pub use crate::natives::client::set_taxi_lights as SetTaxiLights;
pub use crate::natives::client::set_team_pickup_object as SetTeamPickupObject;
pub use crate::natives::client::set_text_centre as SetTextCentre;
pub use crate::natives::client::set_text_chat_enabled as SetTextChatEnabled;
#[doc(hidden)]
pub use crate::natives::client::disable_multiplayer_chat as SetTextChatUnk;
pub use crate::natives::client::set_text_colour as SetTextColour;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_display_help as SetTextComponentFormat;
pub use crate::natives::client::set_text_drop_shadow as SetTextDropShadow;
pub use crate::natives::client::set_text_dropshadow as SetTextDropshadow;
pub use crate::natives::client::set_text_edge as SetTextEdge;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_display_text as SetTextEntry;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_get_width as SetTextEntryForWidth;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_print as SetTextEntry_2;
pub use crate::natives::client::set_text_font as SetTextFont;
#[doc(hidden)]
pub use crate::natives::client::begin_text_command_line_count as SetTextGxtEntry;
pub use crate::natives::client::set_text_input_box_enabled as SetTextInputBoxEnabled;
pub use crate::natives::client::set_text_justification as SetTextJustification;
pub use crate::natives::client::set_text_leading as SetTextLeading;
pub use crate::natives::client::set_text_outline as SetTextOutline;
pub use crate::natives::client::set_text_proportional as SetTextProportional;
pub use crate::natives::client::set_text_render_id as SetTextRenderId;
pub use crate::natives::client::set_text_right_justify as SetTextRightJustify;
pub use crate::natives::client::set_text_scale as SetTextScale;
pub use crate::natives::client::set_text_wrap as SetTextWrap;
pub use crate::natives::client::set_texture_variation_of_closest_object_of_type as SetTextureVariationOfClosestObjectOfType;
#[doc(hidden)]
pub use crate::natives::client::set_third_person_aim_cam_near_clip_this_update as SetThirdPersonAimCamNearClip;
pub use crate::natives::client::set_third_person_aim_cam_near_clip_this_update as SetThirdPersonAimCamNearClipThisUpdate;
pub use crate::natives::client::set_this_script_can_be_paused as SetThisScriptCanBePaused;
pub use crate::natives::client::set_this_script_can_remove_blips_created_by_any_script as SetThisScriptCanRemoveBlipsCreatedByAnyScript;
pub use crate::natives::client::set_thread_priority as SetThreadPriority;
#[doc(hidden)]
pub use crate::natives::client::n_0xfd325494792302d7 as SetTimeExclusiveDisplayTexture;
#[doc(hidden)]
pub use crate::natives::client::n_0x9dfe13ecdc1ec196 as SetTimeIdleDrop;
pub use crate::natives::client::set_time_scale as SetTimeScale;
pub use crate::natives::client::set_timecycle_modifier as SetTimecycleModifier;
pub use crate::natives::client::set_timecycle_modifier_strength as SetTimecycleModifierStrength;
pub use crate::natives::client::set_timecycle_modifier_var as SetTimecycleModifierVar;
#[doc(hidden)]
pub use crate::natives::client::set_use_island_map as SetToggleMinimapHeistIsland;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_tow_truck_arm_position as SetTowTruckCraneHeight;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_tow_truck_arm_position as SetTowTruckCraneRaised;
pub use crate::natives::client::set_track_braking_distance as SetTrackBrakingDistance;
pub use crate::natives::client::set_track_enabled as SetTrackEnabled;
pub use crate::natives::client::set_track_junction_active as SetTrackJunctionActive;
pub use crate::natives::client::set_track_max_speed as SetTrackMaxSpeed;
pub use crate::natives::client::set_tracked_point_info as SetTrackedPointInfo;
pub use crate::natives::client::set_trailer_attachment_enabled as SetTrailerAttachmentEnabled;
pub use crate::natives::client::set_trailer_inverse_mass_scale as SetTrailerInverseMassScale;
pub use crate::natives::client::set_trailer_legs_lowered as SetTrailerLegsLowered;
pub use crate::natives::client::set_trailer_legs_raised as SetTrailerLegsRaised;
pub use crate::natives::client::set_train_cruise_speed as SetTrainCruiseSpeed;
pub use crate::natives::client::set_train_door_open_ratio as SetTrainDoorOpenRatio;
pub use crate::natives::client::set_train_speed as SetTrainSpeed;
pub use crate::natives::client::set_train_state as SetTrainState;
pub use crate::natives::client::set_train_stop_at_stations as SetTrainStopAtStations;
pub use crate::natives::client::set_train_track_spawn_frequency as SetTrainTrackSpawnFrequency;
pub use crate::natives::client::set_trains_force_doors_open as SetTrainsForceDoorsOpen;
pub use crate::natives::client::set_transform_rate_for_animation as SetTransformRateForAnimation;
pub use crate::natives::client::set_transform_to_submarine_uses_alternate_input as SetTransformToSubmarineUsesAlternateInput;
pub use crate::natives::client::set_transition_out_of_timecycle_modifier as SetTransitionOutOfTimecycleModifier;
pub use crate::natives::client::set_transition_timecycle_modifier as SetTransitionTimecycleModifier;
pub use crate::natives::client::set_tv_audio_frontend as SetTvAudioFrontend;
pub use crate::natives::client::set_tv_channel as SetTvChannel;
pub use crate::natives::client::set_tv_channel_playlist as SetTvChannelPlaylist;
pub use crate::natives::client::set_tv_channel_playlist_at_hour as SetTvChannelPlaylistAtHour;
pub use crate::natives::client::set_tv_volume as SetTvVolume;
pub use crate::natives::client::set_tyre_health as SetTyreHealth;
pub use crate::natives::client::set_tyre_softness_multiplier as SetTyreSoftnessMultiplier;
pub use crate::natives::client::set_tyre_traction_loss_multiplier as SetTyreTractionLossMultiplier;
pub use crate::natives::client::set_tyre_wear_multiplier as SetTyreWearMultiplier;
#[doc(hidden)]
pub use crate::natives::client::set_script_gfx_draw_order as SetUiLayer;
#[doc(hidden)]
pub use crate::natives::client::set_transform_to_submarine_uses_alternate_input as SetUnkBoolN_0x102ForSubmarineVehicleTask;
#[doc(hidden)]
pub use crate::natives::client::set_transform_rate_for_animation as SetUnkFloatN_0x104ForSubmarineVehicleTask;
pub use crate::natives::client::set_unk_global_bool_related_to_damage as SetUnkGlobalBoolRelatedToDamage;
#[doc(hidden)]
pub use crate::natives::client::set_instance_priority_hint as SetUnkMapFlag;
pub use crate::natives::client::set_use_hi_dof as SetUseHiDof;
pub use crate::natives::client::set_use_hi_dof_in_cutscene as SetUseHiDofInCutscene;
pub use crate::natives::client::set_use_higher_vehicle_jump_force as SetUseHigherVehicleJumpForce;
pub use crate::natives::client::set_use_island_map as SetUseIslandMap;
pub use crate::natives::client::set_use_waypoint_as_destination as SetUseWaypointAsDestination;
pub use crate::natives::client::set_user_radio_control_enabled as SetUserRadioControlEnabled;
#[doc(hidden)]
pub use crate::natives::client::get_menu_ped_int_stat as SetUseridsUihidden;
pub use crate::natives::client::set_variable_on_cutscene_audio as SetVariableOnCutsceneAudio;
pub use crate::natives::client::set_variable_on_sound as SetVariableOnSound;
pub use crate::natives::client::set_variable_on_stream as SetVariableOnStream;
pub use crate::natives::client::set_variable_on_under_water_stream as SetVariableOnUnderWaterStream;
pub use crate::natives::client::set_veh_has_radio_override as SetVehHasRadioOverride;
pub use crate::natives::client::set_veh_radio_station as SetVehRadioStation;
pub use crate::natives::client::set_vehicle_act_as_if_high_speed_for_frag_smashing as SetVehicleActAsIfHighSpeedForFragSmashing;
pub use crate::natives::client::set_vehicle_active_during_playback as SetVehicleActiveDuringPlayback;
pub use crate::natives::client::set_vehicle_active_for_ped_navigation as SetVehicleActiveForPedNavigation;
pub use crate::natives::client::set_vehicle_alarm as SetVehicleAlarm;
pub use crate::natives::client::set_vehicle_alarm_time_left as SetVehicleAlarmTimeLeft;
pub use crate::natives::client::set_vehicle_allow_homing_missle_lockon as SetVehicleAllowHomingMissleLockon;
pub use crate::natives::client::set_vehicle_allow_no_passengers_lockon as SetVehicleAllowNoPassengersLockon;
pub use crate::natives::client::set_vehicle_as_no_longer_needed as SetVehicleAsNoLongerNeeded;
#[doc(hidden)]
pub use crate::natives::client::force_use_audio_game_object as SetVehicleAudio;
pub use crate::natives::client::set_vehicle_audio_body_damage_factor as SetVehicleAudioBodyDamageFactor;
pub use crate::natives::client::set_vehicle_audio_engine_damage_factor as SetVehicleAudioEngineDamageFactor;
pub use crate::natives::client::set_vehicle_auto_repair_disabled as SetVehicleAutoRepairDisabled;
pub use crate::natives::client::set_vehicle_automatically_attaches as SetVehicleAutomaticallyAttaches;
pub use crate::natives::client::set_vehicle_body_health as SetVehicleBodyHealth;
pub use crate::natives::client::set_vehicle_bomb_count as SetVehicleBombCount;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_bomb_count as SetVehicleBombs;
pub use crate::natives::client::set_vehicle_boost_active as SetVehicleBoostActive;
pub use crate::natives::client::set_vehicle_brake as SetVehicleBrake;
pub use crate::natives::client::set_vehicle_brake_lights as SetVehicleBrakeLights;
pub use crate::natives::client::set_vehicle_bulldozer_arm_position as SetVehicleBulldozerArmPosition;
pub use crate::natives::client::set_vehicle_burnout as SetVehicleBurnout;
pub use crate::natives::client::set_vehicle_can_be_locked_on as SetVehicleCanBeLockedOn;
pub use crate::natives::client::set_vehicle_can_be_targetted as SetVehicleCanBeTargetted;
pub use crate::natives::client::set_vehicle_can_be_used_by_fleeing_peds as SetVehicleCanBeUsedByFleeingPeds;
pub use crate::natives::client::set_vehicle_can_be_visibly_damaged as SetVehicleCanBeVisiblyDamaged;
pub use crate::natives::client::set_vehicle_can_break as SetVehicleCanBreak;
pub use crate::natives::client::set_vehicle_can_deform_wheels as SetVehicleCanDeformWheels;
pub use crate::natives::client::set_vehicle_can_engine_operate_on_fire as SetVehicleCanEngineOperateOnFire;
pub use crate::natives::client::set_vehicle_can_leak_oil as SetVehicleCanLeakOil;
pub use crate::natives::client::set_vehicle_can_leak_petrol as SetVehicleCanLeakPetrol;
pub use crate::natives::client::set_vehicle_can_save_in_garage as SetVehicleCanSaveInGarage;
pub use crate::natives::client::set_vehicle_ceiling_height as SetVehicleCeilingHeight;
pub use crate::natives::client::set_vehicle_cheat_power_increase as SetVehicleCheatPowerIncrease;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_active_for_ped_navigation as SetVehicleCloseDoorDeferedAction;
pub use crate::natives::client::set_vehicle_clutch as SetVehicleClutch;
pub use crate::natives::client::set_vehicle_colour_combination as SetVehicleColourCombination;
pub use crate::natives::client::set_vehicle_colours as SetVehicleColours;
pub use crate::natives::client::set_vehicle_controls_inverted as SetVehicleControlsInverted;
pub use crate::natives::client::set_vehicle_countermeasure_count as SetVehicleCountermeasureCount;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_drops_money_when_blown_up as SetVehicleCreatesMoneyPickupsWhenExploded;
pub use crate::natives::client::set_vehicle_current_gear as SetVehicleCurrentGear;
pub use crate::natives::client::set_vehicle_current_rpm as SetVehicleCurrentRpm;
pub use crate::natives::client::set_vehicle_custom_primary_colour as SetVehicleCustomPrimaryColour;
pub use crate::natives::client::set_vehicle_custom_secondary_colour as SetVehicleCustomSecondaryColour;
pub use crate::natives::client::set_vehicle_damage as SetVehicleDamage;
pub use crate::natives::client::set_vehicle_damage_modifier as SetVehicleDamageModifier;
pub use crate::natives::client::set_vehicle_dashboard_color as SetVehicleDashboardColor;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_dashboard_color as SetVehicleDashboardColour;
pub use crate::natives::client::set_vehicle_deformation_fixed as SetVehicleDeformationFixed;
pub use crate::natives::client::set_vehicle_density_multiplier_this_frame as SetVehicleDensityMultiplierThisFrame;
pub use crate::natives::client::set_vehicle_dirt_level as SetVehicleDirtLevel;
pub use crate::natives::client::set_vehicle_disable_towing as SetVehicleDisableTowing;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_door_can_break as SetVehicleDoorBreakable;
pub use crate::natives::client::set_vehicle_door_broken as SetVehicleDoorBroken;
pub use crate::natives::client::set_vehicle_door_can_break as SetVehicleDoorCanBreak;
pub use crate::natives::client::set_vehicle_door_control as SetVehicleDoorControl;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_individual_doors_locked as SetVehicleDoorDestroyType;
pub use crate::natives::client::set_vehicle_door_latched as SetVehicleDoorLatched;
pub use crate::natives::client::set_vehicle_door_open as SetVehicleDoorOpen;
pub use crate::natives::client::set_vehicle_door_shut as SetVehicleDoorShut;
pub use crate::natives::client::set_vehicle_doors_locked as SetVehicleDoorsLocked;
pub use crate::natives::client::set_vehicle_doors_locked_for_all_players as SetVehicleDoorsLockedForAllPlayers;
pub use crate::natives::client::set_vehicle_doors_locked_for_non_script_players as SetVehicleDoorsLockedForNonScriptPlayers;
pub use crate::natives::client::set_vehicle_doors_locked_for_player as SetVehicleDoorsLockedForPlayer;
pub use crate::natives::client::set_vehicle_doors_locked_for_team as SetVehicleDoorsLockedForTeam;
pub use crate::natives::client::set_vehicle_doors_locked_for_unk as SetVehicleDoorsLockedForUnk;
pub use crate::natives::client::set_vehicle_doors_shut as SetVehicleDoorsShut;
pub use crate::natives::client::set_vehicle_drops_money_when_blown_up as SetVehicleDropsMoneyWhenBlownUp;
pub use crate::natives::client::set_vehicle_engine_can_degrade as SetVehicleEngineCanDegrade;
pub use crate::natives::client::set_vehicle_engine_health as SetVehicleEngineHealth;
pub use crate::natives::client::set_vehicle_engine_on as SetVehicleEngineOn;
#[doc(hidden)]
pub use crate::natives::client::modify_vehicle_top_speed as SetVehicleEnginePowerMultiplier;
pub use crate::natives::client::set_vehicle_engine_temperature as SetVehicleEngineTemperature;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_cheat_power_increase as SetVehicleEngineTorqueMultiplier;
pub use crate::natives::client::set_vehicle_enveff_scale as SetVehicleEnveffScale;
pub use crate::natives::client::set_vehicle_exclusive_driver as SetVehicleExclusiveDriver;
pub use crate::natives::client::set_vehicle_exclusive_driver_2 as SetVehicleExclusiveDriver_2;
pub use crate::natives::client::set_vehicle_explodes_on_high_explosion_damage as SetVehicleExplodesOnHighExplosionDamage;
pub use crate::natives::client::set_vehicle_explosive_damage_scale as SetVehicleExplosiveDamageScale;
pub use crate::natives::client::set_vehicle_extended_removal_range as SetVehicleExtendedRemovalRange;
pub use crate::natives::client::set_vehicle_extra as SetVehicleExtra;
pub use crate::natives::client::set_vehicle_extra_colours as SetVehicleExtraColours;
pub use crate::natives::client::set_vehicle_fixed as SetVehicleFixed;
pub use crate::natives::client::set_vehicle_flag as SetVehicleFlag;
pub use crate::natives::client::set_vehicle_flight_nozzle_position as SetVehicleFlightNozzlePosition;
pub use crate::natives::client::set_vehicle_flight_nozzle_position_immediate as SetVehicleFlightNozzlePositionImmediate;
pub use crate::natives::client::set_vehicle_force_afterburner as SetVehicleForceAfterburner;
pub use crate::natives::client::set_vehicle_forward_speed as SetVehicleForwardSpeed;
pub use crate::natives::client::set_vehicle_friction_override as SetVehicleFrictionOverride;
pub use crate::natives::client::set_vehicle_fuel_level as SetVehicleFuelLevel;
pub use crate::natives::client::set_vehicle_fullbeam as SetVehicleFullbeam;
pub use crate::natives::client::set_vehicle_gear_ratio as SetVehicleGearRatio;
pub use crate::natives::client::set_vehicle_generates_engine_shocking_events as SetVehicleGeneratesEngineShockingEvents;
pub use crate::natives::client::set_vehicle_generator_area_of_interest as SetVehicleGeneratorAreaOfInterest;
pub use crate::natives::client::set_vehicle_gravity as SetVehicleGravity;
pub use crate::natives::client::set_vehicle_gravity_amount as SetVehicleGravityAmount;
#[doc(hidden)]
pub use crate::natives::client::bring_vehicle_to_halt as SetVehicleHalt;
pub use crate::natives::client::set_vehicle_handbrake as SetVehicleHandbrake;
pub use crate::natives::client::set_vehicle_handling_field as SetVehicleHandlingField;
pub use crate::natives::client::set_vehicle_handling_float as SetVehicleHandlingFloat;
pub use crate::natives::client::set_vehicle_handling_hash_for_ai as SetVehicleHandlingHashForAi;
pub use crate::natives::client::set_vehicle_handling_int as SetVehicleHandlingInt;
pub use crate::natives::client::set_vehicle_handling_vector as SetVehicleHandlingVector;
pub use crate::natives::client::set_vehicle_has_been_driven_flag as SetVehicleHasBeenDrivenFlag;
pub use crate::natives::client::set_vehicle_has_been_owned_by_player as SetVehicleHasBeenOwnedByPlayer;
pub use crate::natives::client::set_vehicle_has_muted_sirens as SetVehicleHasMutedSirens;
pub use crate::natives::client::set_vehicle_has_strong_axles as SetVehicleHasStrongAxles;
pub use crate::natives::client::set_vehicle_has_unbreakable_lights as SetVehicleHasUnbreakableLights;
pub use crate::natives::client::set_vehicle_headlight_shadows as SetVehicleHeadlightShadows;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_xenon_lights_color as SetVehicleHeadlightsColour;
pub use crate::natives::client::set_vehicle_high_gear as SetVehicleHighGear;
pub use crate::natives::client::set_vehicle_horn_variation as SetVehicleHornVariation;
#[doc(hidden)]
pub use crate::natives::client::set_disable_hover_mode_flight as SetVehicleHoverTransformActive;
#[doc(hidden)]
pub use crate::natives::client::set_special_flight_mode_allowed as SetVehicleHoverTransformEnabled;
#[doc(hidden)]
pub use crate::natives::client::set_special_flight_mode_target_ratio as SetVehicleHoverTransformPercentage;
#[doc(hidden)]
pub use crate::natives::client::set_special_flight_mode_ratio as SetVehicleHoverTransformRatio;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_kers_allowed as SetVehicleHudSpecialAbilityBarActive;
pub use crate::natives::client::set_vehicle_inactive_during_playback as SetVehicleInactiveDuringPlayback;
pub use crate::natives::client::set_vehicle_indicator_lights as SetVehicleIndicatorLights;
pub use crate::natives::client::set_vehicle_individual_doors_locked as SetVehicleIndividualDoorsLocked;
pub use crate::natives::client::set_vehicle_influences_wanted_level as SetVehicleInfluencesWantedLevel;
pub use crate::natives::client::set_vehicle_interior_color as SetVehicleInteriorColor;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_interior_color as SetVehicleInteriorColour;
pub use crate::natives::client::set_vehicle_interiorlight as SetVehicleInteriorlight;
pub use crate::natives::client::set_vehicle_is_considered_by_player as SetVehicleIsConsideredByPlayer;
pub use crate::natives::client::set_vehicle_is_racing as SetVehicleIsRacing;
pub use crate::natives::client::set_vehicle_is_stolen as SetVehicleIsStolen;
pub use crate::natives::client::set_vehicle_is_wanted as SetVehicleIsWanted;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_keep_engine_on_when_abandoned as SetVehicleJetEngineOn;
pub use crate::natives::client::set_vehicle_keep_engine_on_when_abandoned as SetVehicleKeepEngineOnWhenAbandoned;
pub use crate::natives::client::set_vehicle_kers_allowed as SetVehicleKersAllowed;
#[doc(hidden)]
pub use crate::natives::client::control_landing_gear as SetVehicleLandingGear;
pub use crate::natives::client::set_vehicle_light_multiplier as SetVehicleLightMultiplier;
pub use crate::natives::client::set_vehicle_lights as SetVehicleLights;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_has_unbreakable_lights as SetVehicleLightsCanBeVisiblyDamaged;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_headlight_shadows as SetVehicleLightsMode;
pub use crate::natives::client::set_vehicle_livery as SetVehicleLivery;
pub use crate::natives::client::set_vehicle_lod_multiplier as SetVehicleLodMultiplier;
pub use crate::natives::client::set_vehicle_max_speed as SetVehicleMaxSpeed;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_wheels_can_break_off_when_blow_up as SetVehicleMaxStrTrap;
pub use crate::natives::client::set_vehicle_missile_warning_enabled as SetVehicleMissileWarningEnabled;
pub use crate::natives::client::set_vehicle_mod as SetVehicleMod;
pub use crate::natives::client::set_vehicle_mod_color_1 as SetVehicleModColor_1;
pub use crate::natives::client::set_vehicle_mod_color_2 as SetVehicleModColor_2;
pub use crate::natives::client::set_vehicle_mod_kit as SetVehicleModKit;
pub use crate::natives::client::set_vehicle_model_is_suppressed as SetVehicleModelIsSuppressed;
pub use crate::natives::client::set_vehicle_name_debug as SetVehicleNameDebug;
pub use crate::natives::client::set_vehicle_needs_to_be_hotwired as SetVehicleNeedsToBeHotwired;
pub use crate::natives::client::set_vehicle_neon_light_enabled as SetVehicleNeonLightEnabled;
pub use crate::natives::client::set_vehicle_neon_lights_color_2 as SetVehicleNeonLightsColor_2;
pub use crate::natives::client::set_vehicle_neon_lights_colour as SetVehicleNeonLightsColour;
pub use crate::natives::client::set_vehicle_next_gear as SetVehicleNextGear;
#[doc(hidden)]
pub use crate::natives::client::set_override_nitrous_level as SetVehicleNitroEnabled;
pub use crate::natives::client::set_vehicle_nitro_ptfx_range as SetVehicleNitroPtfxRange;
pub use crate::natives::client::set_vehicle_number_plate_text as SetVehicleNumberPlateText;
pub use crate::natives::client::set_vehicle_number_plate_text_index as SetVehicleNumberPlateTextIndex;
pub use crate::natives::client::set_vehicle_oil_level as SetVehicleOilLevel;
pub use crate::natives::client::set_vehicle_on_ground_properly as SetVehicleOnGroundProperly;
pub use crate::natives::client::set_vehicle_out_of_control as SetVehicleOutOfControl;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_enveff_scale as SetVehiclePaintFade;
pub use crate::natives::client::set_vehicle_parachute_active as SetVehicleParachuteActive;
pub use crate::natives::client::set_vehicle_parachute_model as SetVehicleParachuteModel;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_parachute_texture_variation as SetVehicleParachuteTextureVariatiion;
pub use crate::natives::client::set_vehicle_parachute_texture_variation as SetVehicleParachuteTextureVariation;
pub use crate::natives::client::set_vehicle_petrol_tank_health as SetVehiclePetrolTankHealth;
pub use crate::natives::client::set_vehicle_pitch_bias as SetVehiclePitchBias;
pub use crate::natives::client::set_vehicle_population_budget as SetVehiclePopulationBudget;
pub use crate::natives::client::set_vehicle_provides_cover as SetVehicleProvidesCover;
pub use crate::natives::client::set_vehicle_radio_enabled as SetVehicleRadioEnabled;
pub use crate::natives::client::set_vehicle_radio_loud as SetVehicleRadioLoud;
pub use crate::natives::client::set_vehicle_ramp_launch_modifier as SetVehicleRampLaunchModifier;
pub use crate::natives::client::set_vehicle_ramp_sideways_launch_motion as SetVehicleRampSidewaysLaunchMotion;
pub use crate::natives::client::set_vehicle_ramp_upwards_launch_motion as SetVehicleRampUpwardsLaunchMotion;
pub use crate::natives::client::set_vehicle_receives_ramp_damage as SetVehicleReceivesRampDamage;
pub use crate::natives::client::set_vehicle_reduce_grip as SetVehicleReduceGrip;
pub use crate::natives::client::set_vehicle_reduce_traction as SetVehicleReduceTraction;
pub use crate::natives::client::set_vehicle_rocket_boost_active as SetVehicleRocketBoostActive;
pub use crate::natives::client::set_vehicle_rocket_boost_percentage as SetVehicleRocketBoostPercentage;
pub use crate::natives::client::set_vehicle_rocket_boost_refill_time as SetVehicleRocketBoostRefillTime;
pub use crate::natives::client::set_vehicle_roll_bias as SetVehicleRollBias;
pub use crate::natives::client::set_vehicle_roof_livery as SetVehicleRoofLivery;
pub use crate::natives::client::set_vehicle_rudder_broken as SetVehicleRudderBroken;
pub use crate::natives::client::set_vehicle_searchlight as SetVehicleSearchlight;
pub use crate::natives::client::set_vehicle_shadow_effect as SetVehicleShadowEffect;
pub use crate::natives::client::set_vehicle_shoot_at_target as SetVehicleShootAtTarget;
pub use crate::natives::client::set_vehicle_silent as SetVehicleSilent;
pub use crate::natives::client::set_vehicle_siren as SetVehicleSiren;
pub use crate::natives::client::set_vehicle_st as SetVehicleSt;
pub use crate::natives::client::set_vehicle_startup_rev_sound as SetVehicleStartupRevSound;
pub use crate::natives::client::set_vehicle_steer_bias as SetVehicleSteerBias;
pub use crate::natives::client::set_vehicle_steering_angle as SetVehicleSteeringAngle;
pub use crate::natives::client::set_vehicle_steering_bias_scalar as SetVehicleSteeringBiasScalar;
pub use crate::natives::client::set_vehicle_steering_scale as SetVehicleSteeringScale;
pub use crate::natives::client::set_vehicle_strong as SetVehicleStrong;
pub use crate::natives::client::set_vehicle_suspension_height as SetVehicleSuspensionHeight;
pub use crate::natives::client::set_vehicle_tank_turret_position as SetVehicleTankTurretPosition;
pub use crate::natives::client::set_vehicle_timed_explosion as SetVehicleTimedExplosion;
pub use crate::natives::client::set_vehicle_tow_truck_arm_position as SetVehicleTowTruckArmPosition;
#[doc(hidden)]
pub use crate::natives::client::set_special_flight_mode_target_ratio as SetVehicleTransformState;
pub use crate::natives::client::set_vehicle_turbo_pressure as SetVehicleTurboPressure;
pub use crate::natives::client::set_vehicle_turret_speed_this_frame as SetVehicleTurretSpeedThisFrame;
pub use crate::natives::client::set_vehicle_turret_unk as SetVehicleTurretUnk;
pub use crate::natives::client::set_vehicle_tyre_burst as SetVehicleTyreBurst;
pub use crate::natives::client::set_vehicle_tyre_fixed as SetVehicleTyreFixed;
pub use crate::natives::client::set_vehicle_tyre_smoke_color as SetVehicleTyreSmokeColor;
pub use crate::natives::client::set_vehicle_tyres_can_burst as SetVehicleTyresCanBurst;
pub use crate::natives::client::set_vehicle_undriveable as SetVehicleUndriveable;
pub use crate::natives::client::set_vehicle_unk_damage_multiplier as SetVehicleUnkDamageMultiplier;
pub use crate::natives::client::set_vehicle_use_alternate_handling as SetVehicleUseAlternateHandling;
pub use crate::natives::client::set_vehicle_use_cutscene_wheel_compression as SetVehicleUseCutsceneWheelCompression;
pub use crate::natives::client::set_vehicle_use_horn_button_for_nitrous as SetVehicleUseHornButtonForNitrous;
pub use crate::natives::client::set_vehicle_use_player_light_settings as SetVehicleUsePlayerLightSettings;
pub use crate::natives::client::set_vehicle_uses_large_rear_ramp as SetVehicleUsesLargeRearRamp;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_weapon_restricted_ammo as SetVehicleWeaponCapacity;
pub use crate::natives::client::set_vehicle_weapon_restricted_ammo as SetVehicleWeaponRestrictedAmmo;
pub use crate::natives::client::set_vehicle_weapons_disabled as SetVehicleWeaponsDisabled;
pub use crate::natives::client::set_vehicle_wheel_brake_pressure as SetVehicleWheelBrakePressure;
pub use crate::natives::client::set_vehicle_wheel_flags as SetVehicleWheelFlags;
pub use crate::natives::client::set_vehicle_wheel_health as SetVehicleWheelHealth;
pub use crate::natives::client::set_vehicle_wheel_is_powered as SetVehicleWheelIsPowered;
pub use crate::natives::client::set_vehicle_wheel_power as SetVehicleWheelPower;
pub use crate::natives::client::set_vehicle_wheel_rim_collider_size as SetVehicleWheelRimColliderSize;
pub use crate::natives::client::set_vehicle_wheel_rotation_speed as SetVehicleWheelRotationSpeed;
pub use crate::natives::client::set_vehicle_wheel_size as SetVehicleWheelSize;
pub use crate::natives::client::set_vehicle_wheel_tire_collider_size as SetVehicleWheelTireColliderSize;
pub use crate::natives::client::set_vehicle_wheel_tire_collider_width as SetVehicleWheelTireColliderWidth;
pub use crate::natives::client::set_vehicle_wheel_traction_vector_length as SetVehicleWheelTractionVectorLength;
pub use crate::natives::client::set_vehicle_wheel_type as SetVehicleWheelType;
pub use crate::natives::client::set_vehicle_wheel_width as SetVehicleWheelWidth;
pub use crate::natives::client::set_vehicle_wheel_x_offset as SetVehicleWheelXOffset;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_wheel_y_rotation as SetVehicleWheelXrot;
pub use crate::natives::client::set_vehicle_wheel_y_rotation as SetVehicleWheelYRotation;
pub use crate::natives::client::set_vehicle_wheelie_state as SetVehicleWheelieState;
pub use crate::natives::client::set_vehicle_wheels_can_break as SetVehicleWheelsCanBreak;
pub use crate::natives::client::set_vehicle_wheels_can_break_off_when_blow_up as SetVehicleWheelsCanBreakOffWhenBlowUp;
pub use crate::natives::client::set_vehicle_wheels_deal_damage as SetVehicleWheelsDealDamage;
pub use crate::natives::client::set_vehicle_window_tint as SetVehicleWindowTint;
pub use crate::natives::client::set_vehicle_xenon_lights_color as SetVehicleXenonLightsColor;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_xenon_lights_color as SetVehicleXenonLightsColour;
pub use crate::natives::client::set_vehicle_xenon_lights_custom_color as SetVehicleXenonLightsCustomColor;
pub use crate::natives::client::set_vehicle_xmas_snow_factor as SetVehicleXmasSnowFactor;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_flight_nozzle_position_immediate as SetVerticalFlightPhase;
pub use crate::natives::client::set_visual_setting_float as SetVisualSettingFloat;
pub use crate::natives::client::set_wait_for_collisions_before_probe as SetWaitForCollisionsBeforeProbe;
pub use crate::natives::client::set_wanted_level_difficulty as SetWantedLevelDifficulty;
pub use crate::natives::client::set_wanted_level_hidden_evasion_time as SetWantedLevelHiddenEvasionTime;
pub use crate::natives::client::set_wanted_level_multiplier as SetWantedLevelMultiplier;
pub use crate::natives::client::set_warning_message as SetWarningMessage;
#[doc(hidden)]
pub use crate::natives::client::set_warning_message_option_items as SetWarningMessageListRow;
pub use crate::natives::client::set_warning_message_option_items as SetWarningMessageOptionItems;
pub use crate::natives::client::set_warning_message_with_alert as SetWarningMessageWithAlert;
pub use crate::natives::client::set_warning_message_with_header as SetWarningMessageWithHeader;
pub use crate::natives::client::set_warning_message_with_header_and_substring_flags as SetWarningMessageWithHeaderAndSubstringFlags;
pub use crate::natives::client::set_warning_message_with_header_extended as SetWarningMessageWithHeaderExtended;
#[doc(hidden)]
pub use crate::natives::client::set_warning_message_with_header_extended as SetWarningMessageWithHeaderUnk;
#[doc(hidden)]
pub use crate::natives::client::set_warning_message_with_header as SetWarningMessage_2;
#[doc(hidden)]
pub use crate::natives::client::set_warning_message_with_header_and_substring_flags as SetWarningMessage_3;
pub use crate::natives::client::set_water_area_clip_rect as SetWaterAreaClipRect;
pub use crate::natives::client::set_water_quad_alpha as SetWaterQuadAlpha;
pub use crate::natives::client::set_water_quad_bounds as SetWaterQuadBounds;
pub use crate::natives::client::set_water_quad_has_limited_depth as SetWaterQuadHasLimitedDepth;
pub use crate::natives::client::set_water_quad_is_invisible as SetWaterQuadIsInvisible;
pub use crate::natives::client::set_water_quad_level as SetWaterQuadLevel;
pub use crate::natives::client::set_water_quad_no_stencil as SetWaterQuadNoStencil;
pub use crate::natives::client::set_water_quad_type as SetWaterQuadType;
pub use crate::natives::client::set_wave_quad_amplitude as SetWaveQuadAmplitude;
pub use crate::natives::client::set_wave_quad_bounds as SetWaveQuadBounds;
pub use crate::natives::client::set_wave_quad_direction as SetWaveQuadDirection;
#[doc(hidden)]
pub use crate::natives::client::set_deep_ocean_scaler as SetWavesIntensity;
pub use crate::natives::client::set_waypoint_off as SetWaypointOff;
pub use crate::natives::client::set_weapon_accuracy_spread as SetWeaponAccuracySpread;
pub use crate::natives::client::set_weapon_animation_override as SetWeaponAnimationOverride;
pub use crate::natives::client::set_weapon_damage_modifier as SetWeaponDamageModifier;
#[doc(hidden)]
pub use crate::natives::client::set_weapon_damage_modifier as SetWeaponDamageModifierThisFrame;
pub use crate::natives::client::set_weapon_explosion_radius_multiplier as SetWeaponExplosionRadiusMultiplier;
pub use crate::natives::client::set_weapon_object_livery_color as SetWeaponObjectLiveryColor;
pub use crate::natives::client::set_weapon_object_tint_index as SetWeaponObjectTintIndex;
pub use crate::natives::client::set_weapon_recoil_shake_amplitude as SetWeaponRecoilShakeAmplitude;
#[doc(hidden)]
pub use crate::natives::client::is_flash_light_on as SetWeaponSmokegrenadeAssigned;
pub use crate::natives::client::set_weapons_no_aim_blocking as SetWeaponsNoAimBlocking;
pub use crate::natives::client::set_weapons_no_autoreload as SetWeaponsNoAutoreload;
pub use crate::natives::client::set_weapons_no_autoswap as SetWeaponsNoAutoswap;
pub use crate::natives::client::set_weather_cycle_entry as SetWeatherCycleEntry;
pub use crate::natives::client::set_weather_owned_by_network as SetWeatherOwnedByNetwork;
pub use crate::natives::client::set_weather_type_now as SetWeatherTypeNow;
pub use crate::natives::client::set_weather_type_now_persist as SetWeatherTypeNowPersist;
#[doc(hidden)]
pub use crate::natives::client::set_weather_type_overtime_persist as SetWeatherTypeOverTime;
pub use crate::natives::client::set_weather_type_overtime_persist as SetWeatherTypeOvertimePersist;
pub use crate::natives::client::set_weather_type_persist as SetWeatherTypePersist;
pub use crate::natives::client::set_weather_type_transition as SetWeatherTypeTransition;
pub use crate::natives::client::set_wet_cloth_pin_radius_scale as SetWetClothPinRadiusScale;
pub use crate::natives::client::set_widescreen_borders as SetWidescreenBorders;
pub use crate::natives::client::set_widescreen_format as SetWidescreenFormat;
pub use crate::natives::client::set_wind as SetWind;
pub use crate::natives::client::set_wind_direction as SetWindDirection;
pub use crate::natives::client::set_wind_speed as SetWindSpeed;
pub use crate::natives::client::set_zone_enabled as SetZoneEnabled;
#[doc(hidden)]
pub use crate::natives::client::set_script_gfx_draw_order as Set_2dLayer;
pub use crate::natives::client::settimera as Settimera;
pub use crate::natives::client::settimerb as Settimerb;
pub use crate::natives::client::setup_shop_ped_apparel_query as SetupShopPedApparelQuery;
pub use crate::natives::client::setup_shop_ped_apparel_query_tu as SetupShopPedApparelQueryTu;
pub use crate::natives::client::setup_shop_ped_outfit_query as SetupShopPedOutfitQuery;
pub use crate::natives::client::shake_cam as ShakeCam;
pub use crate::natives::client::shake_cinematic_cam as ShakeCinematicCam;
pub use crate::natives::client::shake_gameplay_cam as ShakeGameplayCam;
pub use crate::natives::client::shake_script_global as ShakeScriptGlobal;
#[doc(hidden)]
pub use crate::natives::client::release_script_guid_from_entity as ShapeTestResultEntity;
pub use crate::natives::client::shift_left as ShiftLeft;
pub use crate::natives::client::shift_right as ShiftRight;
pub use crate::natives::client::shoot_single_bullet_between_coords as ShootSingleBulletBetweenCoords;
pub use crate::natives::client::shoot_single_bullet_between_coords_ignore_entity as ShootSingleBulletBetweenCoordsIgnoreEntity;
pub use crate::natives::client::shoot_single_bullet_between_coords_ignore_entity_new as ShootSingleBulletBetweenCoordsIgnoreEntityNew;
#[doc(hidden)]
pub use crate::natives::client::shoot_single_bullet_between_coords_ignore_entity as ShootSingleBulletBetweenCoordsPresetParams;
#[doc(hidden)]
pub use crate::natives::client::shoot_single_bullet_between_coords_ignore_entity_new as ShootSingleBulletBetweenCoordsWithExtraParams;
pub use crate::natives::client::should_use_metric_measurements as ShouldUseMetricMeasurements;
pub use crate::natives::client::show_contact_instructional_button as ShowContactInstructionalButton;
pub use crate::natives::client::show_crew_indicator_on_blip as ShowCrewIndicatorOnBlip;
#[doc(hidden)]
pub use crate::natives::client::set_mouse_cursor_this_frame as ShowCursorThisFrame;
pub use crate::natives::client::show_friend_indicator_on_blip as ShowFriendIndicatorOnBlip;
pub use crate::natives::client::show_has_completed_indicator_on_blip as ShowHasCompletedIndicatorOnBlip;
pub use crate::natives::client::show_heading_indicator_on_blip as ShowHeadingIndicatorOnBlip;
pub use crate::natives::client::show_height_on_blip as ShowHeightOnBlip;
pub use crate::natives::client::show_hud_component_this_frame as ShowHudComponentThisFrame;
#[doc(hidden)]
pub use crate::natives::client::end_text_command_busyspinner_on as ShowLoadingPrompt;
pub use crate::natives::client::show_number_on_blip as ShowNumberOnBlip;
pub use crate::natives::client::show_outline_indicator_on_blip as ShowOutlineIndicatorOnBlip;
#[doc(hidden)]
pub use crate::natives::client::set_player_is_in_animal_form as ShowPedInPauseMenu;
pub use crate::natives::client::show_purchase_instructional_button as ShowPurchaseInstructionalButton;
pub use crate::natives::client::show_scripted_hud_component_this_frame as ShowScriptedHudComponentThisFrame;
pub use crate::natives::client::show_signin_ui as ShowSigninUi;
#[doc(hidden)]
pub use crate::natives::client::open_online_policies_menu as ShowSocialClubLegalScreen;
pub use crate::natives::client::show_start_mission_instructional_button as ShowStartMissionInstructionalButton;
pub use crate::natives::client::show_tick_on_blip as ShowTickOnBlip;
#[doc(hidden)]
pub use crate::natives::client::hud_force_weapon_wheel as ShowWeaponWheel;
pub use crate::natives::client::shutdown_and_launch_single_player_game as ShutdownAndLaunchSinglePlayerGame;
pub use crate::natives::client::shutdown_and_load_most_recent_save as ShutdownAndLoadMostRecentSave;
pub use crate::natives::client::shutdown_creator_budget as ShutdownCreatorBudget;
pub use crate::natives::client::shutdown_loading_screen as ShutdownLoadingScreen;
pub use crate::natives::client::shutdown_loading_screen_nui as ShutdownLoadingScreenNui;
pub use crate::natives::client::simulate_player_input_gait as SimulatePlayerInputGait;
pub use crate::natives::client::sin as Sin;
#[doc(hidden)]
pub use crate::natives::client::get_scaleform_movie_method_return_value_string as SittingTv;
pub use crate::natives::client::skip_radio_forward as SkipRadioForward;
pub use crate::natives::client::skip_time_in_playback_recorded_vehicle as SkipTimeInPlaybackRecordedVehicle;
pub use crate::natives::client::skip_to_end_and_stop_playback_recorded_vehicle as SkipToEndAndStopPlaybackRecordedVehicle;
pub use crate::natives::client::skip_to_next_scripted_conversation_line as SkipToNextScriptedConversationLine;
pub use crate::natives::client::slerp_near_quaternion as SlerpNearQuaternion;
pub use crate::natives::client::slide_object as SlideObject;
pub use crate::natives::client::smash_vehicle_window as SmashVehicleWindow;
pub use crate::natives::client::sound_vehicle_horn_this_frame as SoundVehicleHornThisFrame;
pub use crate::natives::client::spawnpoints_cancel_search as SpawnpointsCancelSearch;
pub use crate::natives::client::spawnpoints_get_num_search_results as SpawnpointsGetNumSearchResults;
pub use crate::natives::client::spawnpoints_get_search_result as SpawnpointsGetSearchResult;
pub use crate::natives::client::spawnpoints_get_search_result_flags as SpawnpointsGetSearchResultFlags;
pub use crate::natives::client::spawnpoints_is_search_active as SpawnpointsIsSearchActive;
pub use crate::natives::client::spawnpoints_is_search_complete as SpawnpointsIsSearchComplete;
pub use crate::natives::client::spawnpoints_is_search_failed as SpawnpointsIsSearchFailed;
pub use crate::natives::client::spawnpoints_start_search as SpawnpointsStartSearch;
pub use crate::natives::client::spawnpoints_start_search_in_angled_area as SpawnpointsStartSearchInAngledArea;
pub use crate::natives::client::special_ability_activate as SpecialAbilityActivate;
pub use crate::natives::client::special_ability_charge_absolute as SpecialAbilityChargeAbsolute;
pub use crate::natives::client::special_ability_charge_continuous as SpecialAbilityChargeContinuous;
pub use crate::natives::client::special_ability_charge_large as SpecialAbilityChargeLarge;
pub use crate::natives::client::special_ability_charge_medium as SpecialAbilityChargeMedium;
pub use crate::natives::client::special_ability_charge_normalized as SpecialAbilityChargeNormalized;
pub use crate::natives::client::special_ability_charge_on_mission_failed as SpecialAbilityChargeOnMissionFailed;
pub use crate::natives::client::special_ability_charge_small as SpecialAbilityChargeSmall;
pub use crate::natives::client::special_ability_deactivate as SpecialAbilityDeactivate;
pub use crate::natives::client::special_ability_deactivate_fast as SpecialAbilityDeactivateFast;
pub use crate::natives::client::special_ability_deplete as SpecialAbilityDeplete;
pub use crate::natives::client::special_ability_deplete_meter as SpecialAbilityDepleteMeter;
pub use crate::natives::client::special_ability_fill_meter as SpecialAbilityFillMeter;
pub use crate::natives::client::special_ability_lock as SpecialAbilityLock;
pub use crate::natives::client::special_ability_reset as SpecialAbilityReset;
pub use crate::natives::client::special_ability_unlock as SpecialAbilityUnlock;
#[doc(hidden)]
pub use crate::natives::client::play_stream_from_position as SpecialFrontendEqual;
pub use crate::natives::client::special_function_do_not_use as SpecialFunctionDoNotUse;
pub use crate::natives::client::sqrt as Sqrt;
pub use crate::natives::client::stabilise_entity_attached_to_heli as StabiliseEntityAttachedToHeli;
pub use crate::natives::client::start_alarm as StartAlarm;
pub use crate::natives::client::start_audio_scene as StartAudioScene;
pub use crate::natives::client::start_benchmark_recording as StartBenchmarkRecording;
pub use crate::natives::client::start_cutscene as StartCutscene;
pub use crate::natives::client::start_cutscene_at_coords as StartCutsceneAtCoords;
pub use crate::natives::client::start_entity_fire as StartEntityFire;
pub use crate::natives::client::start_expensive_synchronous_shape_test_los_probe as StartExpensiveSynchronousShapeTestLosProbe;
pub use crate::natives::client::start_find_external_kvp as StartFindExternalKvp;
pub use crate::natives::client::start_find_kvp as StartFindKvp;
pub use crate::natives::client::start_firing_amnesty as StartFiringAmnesty;
pub use crate::natives::client::start_gps_custom_route as StartGpsCustomRoute;
pub use crate::natives::client::start_gps_multi_route as StartGpsMultiRoute;
pub use crate::natives::client::start_networked_particle_fx_looped_on_entity as StartNetworkedParticleFxLoopedOnEntity;
pub use crate::natives::client::start_networked_particle_fx_looped_on_entity_bone as StartNetworkedParticleFxLoopedOnEntityBone;
pub use crate::natives::client::start_networked_particle_fx_non_looped_at_coord as StartNetworkedParticleFxNonLoopedAtCoord;
pub use crate::natives::client::start_networked_particle_fx_non_looped_on_entity as StartNetworkedParticleFxNonLoopedOnEntity;
pub use crate::natives::client::start_networked_particle_fx_non_looped_on_entity_bone as StartNetworkedParticleFxNonLoopedOnEntityBone;
pub use crate::natives::client::start_networked_particle_fx_non_looped_on_ped_bone as StartNetworkedParticleFxNonLoopedOnPedBone;
pub use crate::natives::client::start_new_script as StartNewScript;
pub use crate::natives::client::start_new_script_with_args as StartNewScriptWithArgs;
pub use crate::natives::client::start_new_script_with_name_hash as StartNewScriptWithNameHash;
pub use crate::natives::client::start_new_script_with_name_hash_and_args as StartNewScriptWithNameHashAndArgs;
#[doc(hidden)]
pub use crate::natives::client::start_new_script_with_name_hash as StartNewStreamedScript;
#[doc(hidden)]
pub use crate::natives::client::start_new_script_with_name_hash_and_args as StartNewStreamedScriptWithArgs;
pub use crate::natives::client::start_particle_fx_looped_at_coord as StartParticleFxLoopedAtCoord;
pub use crate::natives::client::start_particle_fx_looped_on_entity as StartParticleFxLoopedOnEntity;
pub use crate::natives::client::start_particle_fx_looped_on_entity_bone as StartParticleFxLoopedOnEntityBone;
#[doc(hidden)]
pub use crate::natives::client::start_networked_particle_fx_looped_on_entity_bone as StartParticleFxLoopedOnEntityBone_2;
#[doc(hidden)]
pub use crate::natives::client::start_networked_particle_fx_looped_on_entity as StartParticleFxLoopedOnEntity_2;
pub use crate::natives::client::start_particle_fx_looped_on_ped_bone as StartParticleFxLoopedOnPedBone;
pub use crate::natives::client::start_particle_fx_non_looped_at_coord as StartParticleFxNonLoopedAtCoord;
#[doc(hidden)]
pub use crate::natives::client::start_networked_particle_fx_non_looped_at_coord as StartParticleFxNonLoopedAtCoord_2;
pub use crate::natives::client::start_particle_fx_non_looped_on_entity as StartParticleFxNonLoopedOnEntity;
#[doc(hidden)]
pub use crate::natives::client::start_networked_particle_fx_non_looped_on_entity as StartParticleFxNonLoopedOnEntity_2;
pub use crate::natives::client::start_particle_fx_non_looped_on_ped_bone as StartParticleFxNonLoopedOnPedBone;
#[doc(hidden)]
pub use crate::natives::client::start_networked_particle_fx_non_looped_on_ped_bone as StartParticleFxNonLoopedOnPedBone_2;
pub use crate::natives::client::start_petrol_trail_decals as StartPetrolTrailDecals;
pub use crate::natives::client::start_playback_recorded_vehicle as StartPlaybackRecordedVehicle;
pub use crate::natives::client::start_playback_recorded_vehicle_using_ai as StartPlaybackRecordedVehicleUsingAi;
pub use crate::natives::client::start_playback_recorded_vehicle_with_flags as StartPlaybackRecordedVehicleWithFlags;
pub use crate::natives::client::start_player_switch as StartPlayerSwitch;
pub use crate::natives::client::start_player_teleport as StartPlayerTeleport;
pub use crate::natives::client::start_preloaded_conversation as StartPreloadedConversation;
pub use crate::natives::client::start_recording as StartRecording;
pub use crate::natives::client::start_rope_unwinding_front as StartRopeUnwindingFront;
pub use crate::natives::client::start_rope_winding as StartRopeWinding;
#[doc(hidden)]
pub use crate::natives::client::start_save_array_with_size as StartSaveArray;
pub use crate::natives::client::start_save_array_with_size as StartSaveArrayWithSize;
pub use crate::natives::client::start_save_data as StartSaveData;
#[doc(hidden)]
pub use crate::natives::client::start_save_struct_with_size as StartSaveStruct;
pub use crate::natives::client::start_save_struct_with_size as StartSaveStructWithSize;
#[doc(hidden)]
pub use crate::natives::client::animpostfx_play as StartScreenEffect;
pub use crate::natives::client::start_script_conversation as StartScriptConversation;
pub use crate::natives::client::start_script_fire as StartScriptFire;
pub use crate::natives::client::start_script_phone_conversation as StartScriptPhoneConversation;
pub use crate::natives::client::start_shape_test_bound as StartShapeTestBound;
pub use crate::natives::client::start_shape_test_bounding_box as StartShapeTestBoundingBox;
pub use crate::natives::client::start_shape_test_box as StartShapeTestBox;
pub use crate::natives::client::start_shape_test_capsule as StartShapeTestCapsule;
#[doc(hidden)]
pub use crate::natives::client::start_shape_test_swept_sphere as StartShapeTestCapsule_2;
pub use crate::natives::client::start_shape_test_los_probe as StartShapeTestLosProbe;
#[doc(hidden)]
pub use crate::natives::client::start_expensive_synchronous_shape_test_los_probe as StartShapeTestRay;
pub use crate::natives::client::start_shape_test_surrounding_coords as StartShapeTestSurroundingCoords;
pub use crate::natives::client::start_shape_test_swept_sphere as StartShapeTestSweptSphere;
pub use crate::natives::client::start_vehicle_alarm as StartVehicleAlarm;
pub use crate::natives::client::start_vehicle_horn as StartVehicleHorn;
pub use crate::natives::client::stat_clear_slot_for_reload as StatClearSlotForReload;
pub use crate::natives::client::stat_delete_slot as StatDeleteSlot;
pub use crate::natives::client::stat_get_bool as StatGetBool;
pub use crate::natives::client::stat_get_bool_masked as StatGetBoolMasked;
pub use crate::natives::client::stat_get_cancel_save_migration_status as StatGetCancelSaveMigrationStatus;
pub use crate::natives::client::stat_get_date as StatGetDate;
pub use crate::natives::client::stat_get_float as StatGetFloat;
pub use crate::natives::client::stat_get_int as StatGetInt;
pub use crate::natives::client::stat_get_license_plate as StatGetLicensePlate;
pub use crate::natives::client::stat_get_masked_int as StatGetMaskedInt;
pub use crate::natives::client::stat_get_number_of_days as StatGetNumberOfDays;
pub use crate::natives::client::stat_get_number_of_hours as StatGetNumberOfHours;
pub use crate::natives::client::stat_get_number_of_minutes as StatGetNumberOfMinutes;
pub use crate::natives::client::stat_get_number_of_seconds as StatGetNumberOfSeconds;
pub use crate::natives::client::stat_get_packed_bool_mask as StatGetPackedBoolMask;
pub use crate::natives::client::stat_get_packed_int_mask as StatGetPackedIntMask;
pub use crate::natives::client::stat_get_pos as StatGetPos;
pub use crate::natives::client::stat_get_save_migration_consume_content_unlock_status as StatGetSaveMigrationConsumeContentUnlockStatus;
pub use crate::natives::client::stat_get_save_migration_status as StatGetSaveMigrationStatus;
pub use crate::natives::client::stat_get_string as StatGetString;
pub use crate::natives::client::stat_get_user_id as StatGetUserId;
pub use crate::natives::client::stat_increment as StatIncrement;
pub use crate::natives::client::stat_load as StatLoad;
pub use crate::natives::client::stat_load_pending as StatLoadPending;
pub use crate::natives::client::stat_migrate_save as StatMigrateSave;
pub use crate::natives::client::stat_save as StatSave;
pub use crate::natives::client::stat_save_migration_cancel as StatSaveMigrationCancel;
pub use crate::natives::client::stat_save_migration_consume_content_unlock as StatSaveMigrationConsumeContentUnlock;
pub use crate::natives::client::stat_save_migration_status_start as StatSaveMigrationStatusStart;
pub use crate::natives::client::stat_save_pending as StatSavePending;
pub use crate::natives::client::stat_save_pending_or_requested as StatSavePendingOrRequested;
pub use crate::natives::client::stat_set_block_saves as StatSetBlockSaves;
pub use crate::natives::client::stat_set_bool as StatSetBool;
pub use crate::natives::client::stat_set_bool_masked as StatSetBoolMasked;
pub use crate::natives::client::stat_set_cheat_is_active as StatSetCheatIsActive;
pub use crate::natives::client::stat_set_current_posix_time as StatSetCurrentPosixTime;
pub use crate::natives::client::stat_set_date as StatSetDate;
pub use crate::natives::client::stat_set_float as StatSetFloat;
pub use crate::natives::client::stat_set_gxt_label as StatSetGxtLabel;
pub use crate::natives::client::stat_set_int as StatSetInt;
pub use crate::natives::client::stat_set_license_plate as StatSetLicensePlate;
pub use crate::natives::client::stat_set_masked_int as StatSetMaskedInt;
pub use crate::natives::client::stat_set_pos as StatSetPos;
#[doc(hidden)]
pub use crate::natives::client::stat_set_profile_setting_value as StatSetProfileSetting;
pub use crate::natives::client::stat_set_profile_setting_value as StatSetProfileSettingValue;
pub use crate::natives::client::stat_set_string as StatSetString;
pub use crate::natives::client::stat_set_user_id as StatSetUserId;
pub use crate::natives::client::stat_slot_is_loaded as StatSlotIsLoaded;
pub use crate::natives::client::state_bag_has_key as StateBagHasKey;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_is_racing as SteerUnlockBias;
pub use crate::natives::client::stop_alarm as StopAlarm;
pub use crate::natives::client::stop_all_alarms as StopAllAlarms;
pub use crate::natives::client::stop_all_garage_activity as StopAllGarageActivity;
#[doc(hidden)]
pub use crate::natives::client::animpostfx_stop_all as StopAllScreenEffects;
pub use crate::natives::client::stop_anim_playback as StopAnimPlayback;
pub use crate::natives::client::stop_anim_task as StopAnimTask;
pub use crate::natives::client::stop_any_ped_model_being_suppressed as StopAnyPedModelBeingSuppressed;
pub use crate::natives::client::stop_audio_scene as StopAudioScene;
pub use crate::natives::client::stop_audio_scenes as StopAudioScenes;
pub use crate::natives::client::stop_benchmark_recording as StopBenchmarkRecording;
pub use crate::natives::client::stop_bink_movie as StopBinkMovie;
pub use crate::natives::client::stop_bring_vehicle_to_halt as StopBringVehicleToHalt;
pub use crate::natives::client::stop_cam_pointing as StopCamPointing;
pub use crate::natives::client::stop_cam_shaking as StopCamShaking;
pub use crate::natives::client::stop_cinematic_cam_shaking as StopCinematicCamShaking;
pub use crate::natives::client::stop_cinematic_shot as StopCinematicShot;
pub use crate::natives::client::stop_current_playing_ambient_speech as StopCurrentPlayingAmbientSpeech;
pub use crate::natives::client::stop_current_playing_speech as StopCurrentPlayingSpeech;
pub use crate::natives::client::stop_cutscene as StopCutscene;
pub use crate::natives::client::stop_cutscene_audio as StopCutsceneAudio;
pub use crate::natives::client::stop_cutscene_cam_shaking as StopCutsceneCamShaking;
pub use crate::natives::client::stop_cutscene_immediately as StopCutsceneImmediately;
pub use crate::natives::client::stop_entity_anim as StopEntityAnim;
pub use crate::natives::client::stop_entity_fire as StopEntityFire;
pub use crate::natives::client::stop_fire_in_range as StopFireInRange;
pub use crate::natives::client::stop_gameplay_cam_shaking as StopGameplayCamShaking;
pub use crate::natives::client::stop_gameplay_hint as StopGameplayHint;
pub use crate::natives::client::stop_pad_shake as StopPadShake;
pub use crate::natives::client::stop_particle_fx_looped as StopParticleFxLooped;
pub use crate::natives::client::stop_ped_ringtone as StopPedRingtone;
pub use crate::natives::client::stop_ped_speaking as StopPedSpeaking;
pub use crate::natives::client::stop_ped_speaking_synced as StopPedSpeakingSynced;
pub use crate::natives::client::stop_ped_weapon_firing_when_dropped as StopPedWeaponFiringWhenDropped;
pub use crate::natives::client::stop_playback_recorded_vehicle as StopPlaybackRecordedVehicle;
pub use crate::natives::client::stop_player_switch as StopPlayerSwitch;
pub use crate::natives::client::stop_player_teleport as StopPlayerTeleport;
#[doc(hidden)]
pub use crate::natives::client::stop_recording_and_save_clip as StopRecording;
pub use crate::natives::client::stop_recording_and_discard_clip as StopRecordingAndDiscardClip;
pub use crate::natives::client::stop_recording_and_save_clip as StopRecordingAndSaveClip;
pub use crate::natives::client::stop_recording_this_frame as StopRecordingThisFrame;
pub use crate::natives::client::stop_rendering_script_cams_using_catch_up as StopRenderingScriptCamsUsingCatchUp;
pub use crate::natives::client::stop_rope_unwinding_front as StopRopeUnwindingFront;
pub use crate::natives::client::stop_rope_winding as StopRopeWinding;
pub use crate::natives::client::stop_save_array as StopSaveArray;
pub use crate::natives::client::stop_save_data as StopSaveData;
pub use crate::natives::client::stop_save_struct as StopSaveStruct;
#[doc(hidden)]
pub use crate::natives::client::animpostfx_stop as StopScreenEffect;
pub use crate::natives::client::stop_script_global_shaking as StopScriptGlobalShaking;
pub use crate::natives::client::stop_scripted_conversation as StopScriptedConversation;
pub use crate::natives::client::stop_smoke_grenade_explosion_sounds as StopSmokeGrenadeExplosionSounds;
pub use crate::natives::client::stop_sound as StopSound;
pub use crate::natives::client::stop_stream as StopStream;
pub use crate::natives::client::stop_synchronized_audio_event as StopSynchronizedAudioEvent;
pub use crate::natives::client::stop_synchronized_entity_anim as StopSynchronizedEntityAnim;
pub use crate::natives::client::stop_synchronized_map_entity_anim as StopSynchronizedMapEntityAnim;
pub use crate::natives::client::streamvol_create_frustum as StreamvolCreateFrustum;
pub use crate::natives::client::streamvol_create_line as StreamvolCreateLine;
pub use crate::natives::client::streamvol_create_sphere as StreamvolCreateSphere;
pub use crate::natives::client::streamvol_delete as StreamvolDelete;
pub use crate::natives::client::streamvol_has_loaded as StreamvolHasLoaded;
pub use crate::natives::client::streamvol_is_valid as StreamvolIsValid;
pub use crate::natives::client::string_to_int as StringToInt;
#[doc(hidden)]
pub use crate::natives::client::is_time_more_than as SubtractAFromBAndCheckIfNegative;
#[doc(hidden)]
pub use crate::natives::client::is_time_less_than as SubtractBFromAAndCheckIfNegative;
pub use crate::natives::client::suppress_agitation_events_next_frame as SuppressAgitationEventsNextFrame;
pub use crate::natives::client::suppress_crime_this_frame as SuppressCrimeThisFrame;
pub use crate::natives::client::suppress_frontend_rendering_this_frame as SuppressFrontendRenderingThisFrame;
pub use crate::natives::client::suppress_shocking_event_type_next_frame as SuppressShockingEventTypeNextFrame;
pub use crate::natives::client::suppress_shocking_events_next_frame as SuppressShockingEventsNextFrame;
pub use crate::natives::client::supress_random_event_this_frame as SupressRandomEventThisFrame;
#[doc(hidden)]
pub use crate::natives::client::suppress_crime_this_frame as SwitchCrimeType;
#[doc(hidden)]
pub use crate::natives::client::switch_to_multi_secondpart as SwitchInPlayer;
#[doc(hidden)]
pub use crate::natives::client::switch_to_multi_firstpart as SwitchOutPlayer;
pub use crate::natives::client::switch_to_input_mapping_scheme as SwitchToInputMappingScheme;
pub use crate::natives::client::switch_to_input_mapping_scheme_2 as SwitchToInputMappingScheme_2;
pub use crate::natives::client::switch_to_multi_firstpart as SwitchToMultiFirstpart;
pub use crate::natives::client::switch_to_multi_secondpart as SwitchToMultiSecondpart;
pub use crate::natives::client::switch_train_track as SwitchTrainTrack;
pub use crate::natives::client::take_control_of_frontend as TakeControlOfFrontend;
pub use crate::natives::client::take_ownership_of_synchronized_scene as TakeOwnershipOfSynchronizedScene;
pub use crate::natives::client::tan as Tan;
pub use crate::natives::client::task_achieve_heading as TaskAchieveHeading;
pub use crate::natives::client::task_agitated_action as TaskAgitatedAction;
pub use crate::natives::client::task_aim_gun_at_coord as TaskAimGunAtCoord;
pub use crate::natives::client::task_aim_gun_at_entity as TaskAimGunAtEntity;
pub use crate::natives::client::task_aim_gun_scripted as TaskAimGunScripted;
pub use crate::natives::client::task_aim_gun_scripted_with_target as TaskAimGunScriptedWithTarget;
pub use crate::natives::client::task_arrest_ped as TaskArrestPed;
pub use crate::natives::client::task_boat_mission as TaskBoatMission;
pub use crate::natives::client::task_chat_to_ped as TaskChatToPed;
pub use crate::natives::client::task_clear_defensive_area as TaskClearDefensiveArea;
pub use crate::natives::client::task_clear_look_at as TaskClearLookAt;
pub use crate::natives::client::task_climb as TaskClimb;
pub use crate::natives::client::task_climb_ladder as TaskClimbLadder;
pub use crate::natives::client::task_combat_hated_targets_around_ped as TaskCombatHatedTargetsAroundPed;
pub use crate::natives::client::task_combat_hated_targets_around_ped_timed as TaskCombatHatedTargetsAroundPedTimed;
pub use crate::natives::client::task_combat_hated_targets_in_area as TaskCombatHatedTargetsInArea;
pub use crate::natives::client::task_combat_ped as TaskCombatPed;
pub use crate::natives::client::task_combat_ped_timed as TaskCombatPedTimed;
pub use crate::natives::client::task_cower as TaskCower;
pub use crate::natives::client::task_drive_by as TaskDriveBy;
pub use crate::natives::client::task_enter_vehicle as TaskEnterVehicle;
pub use crate::natives::client::task_everyone_leave_vehicle as TaskEveryoneLeaveVehicle;
pub use crate::natives::client::task_exit_cover as TaskExitCover;
pub use crate::natives::client::task_extend_route as TaskExtendRoute;
pub use crate::natives::client::task_flush_route as TaskFlushRoute;
pub use crate::natives::client::task_follow_nav_mesh_to_coord as TaskFollowNavMeshToCoord;
pub use crate::natives::client::task_follow_nav_mesh_to_coord_advanced as TaskFollowNavMeshToCoordAdvanced;
pub use crate::natives::client::task_follow_point_route as TaskFollowPointRoute;
pub use crate::natives::client::task_follow_to_offset_of_entity as TaskFollowToOffsetOfEntity;
pub use crate::natives::client::task_follow_waypoint_recording as TaskFollowWaypointRecording;
pub use crate::natives::client::task_force_motion_state as TaskForceMotionState;
pub use crate::natives::client::task_get_off_boat as TaskGetOffBoat;
pub use crate::natives::client::task_go_straight_to_coord as TaskGoStraightToCoord;
pub use crate::natives::client::task_go_straight_to_coord_relative_to_entity as TaskGoStraightToCoordRelativeToEntity;
pub use crate::natives::client::task_go_to_coord_and_aim_at_hated_entities_near_coord as TaskGoToCoordAndAimAtHatedEntitiesNearCoord;
pub use crate::natives::client::task_go_to_coord_any_means as TaskGoToCoordAnyMeans;
pub use crate::natives::client::task_go_to_coord_any_means_extra_params as TaskGoToCoordAnyMeansExtraParams;
pub use crate::natives::client::task_go_to_coord_any_means_extra_params_with_cruise_speed as TaskGoToCoordAnyMeansExtraParamsWithCruiseSpeed;
pub use crate::natives::client::task_go_to_coord_while_aiming_at_coord as TaskGoToCoordWhileAimingAtCoord;
pub use crate::natives::client::task_go_to_coord_while_aiming_at_entity as TaskGoToCoordWhileAimingAtEntity;
pub use crate::natives::client::task_go_to_entity as TaskGoToEntity;
pub use crate::natives::client::task_go_to_entity_while_aiming_at_coord as TaskGoToEntityWhileAimingAtCoord;
pub use crate::natives::client::task_go_to_entity_while_aiming_at_entity as TaskGoToEntityWhileAimingAtEntity;
pub use crate::natives::client::task_goto_entity_aiming as TaskGotoEntityAiming;
pub use crate::natives::client::task_goto_entity_offset as TaskGotoEntityOffset;
pub use crate::natives::client::task_goto_entity_offset_xy as TaskGotoEntityOffsetXy;
pub use crate::natives::client::task_guard_assigned_defensive_area as TaskGuardAssignedDefensiveArea;
pub use crate::natives::client::task_guard_current_position as TaskGuardCurrentPosition;
pub use crate::natives::client::task_guard_sphere_defensive_area as TaskGuardSphereDefensiveArea;
pub use crate::natives::client::task_hands_up as TaskHandsUp;
pub use crate::natives::client::task_heli_chase as TaskHeliChase;
pub use crate::natives::client::task_heli_escort_heli as TaskHeliEscortHeli;
pub use crate::natives::client::task_heli_mission as TaskHeliMission;
pub use crate::natives::client::task_jump as TaskJump;
pub use crate::natives::client::task_leave_any_vehicle as TaskLeaveAnyVehicle;
pub use crate::natives::client::task_leave_vehicle as TaskLeaveVehicle;
pub use crate::natives::client::task_look_at_coord as TaskLookAtCoord;
pub use crate::natives::client::task_look_at_entity as TaskLookAtEntity;
#[doc(hidden)]
pub use crate::natives::client::task_move_network_by_name as TaskMoveNetwork;
#[doc(hidden)]
pub use crate::natives::client::task_move_network_advanced_by_name as TaskMoveNetworkAdvanced;
pub use crate::natives::client::task_move_network_advanced_by_name as TaskMoveNetworkAdvancedByName;
pub use crate::natives::client::task_move_network_by_name as TaskMoveNetworkByName;
pub use crate::natives::client::task_move_network_by_name_with_init_params as TaskMoveNetworkByNameWithInitParams;
#[doc(hidden)]
pub use crate::natives::client::task_move_network_by_name_with_init_params as TaskMoveNetworkScripted;
pub use crate::natives::client::task_open_vehicle_door as TaskOpenVehicleDoor;
pub use crate::natives::client::task_parachute as TaskParachute;
pub use crate::natives::client::task_parachute_to_target as TaskParachuteToTarget;
pub use crate::natives::client::task_patrol as TaskPatrol;
pub use crate::natives::client::task_pause as TaskPause;
pub use crate::natives::client::task_ped_slide_to_coord as TaskPedSlideToCoord;
pub use crate::natives::client::task_ped_slide_to_coord_hdg_rate as TaskPedSlideToCoordHdgRate;
pub use crate::natives::client::task_perform_sequence as TaskPerformSequence;
pub use crate::natives::client::task_perform_sequence_from_progress as TaskPerformSequenceFromProgress;
pub use crate::natives::client::task_perform_sequence_locally as TaskPerformSequenceLocally;
pub use crate::natives::client::task_plane_chase as TaskPlaneChase;
pub use crate::natives::client::task_plane_goto_precise_vtol as TaskPlaneGotoPreciseVtol;
pub use crate::natives::client::task_plane_land as TaskPlaneLand;
pub use crate::natives::client::task_plane_mission as TaskPlaneMission;
pub use crate::natives::client::task_plane_taxi as TaskPlaneTaxi;
pub use crate::natives::client::task_plant_bomb as TaskPlantBomb;
pub use crate::natives::client::task_play_anim as TaskPlayAnim;
pub use crate::natives::client::task_play_anim_advanced as TaskPlayAnimAdvanced;
pub use crate::natives::client::task_play_phone_gesture_animation as TaskPlayPhoneGestureAnimation;
pub use crate::natives::client::task_put_ped_directly_into_cover as TaskPutPedDirectlyIntoCover;
pub use crate::natives::client::task_put_ped_directly_into_melee as TaskPutPedDirectlyIntoMelee;
pub use crate::natives::client::task_rappel_down_wall as TaskRappelDownWall;
pub use crate::natives::client::task_rappel_from_heli as TaskRappelFromHeli;
pub use crate::natives::client::task_react_and_flee_ped as TaskReactAndFleePed;
pub use crate::natives::client::task_reload_weapon as TaskReloadWeapon;
pub use crate::natives::client::task_scripted_animation as TaskScriptedAnimation;
pub use crate::natives::client::task_seek_cover_from_ped as TaskSeekCoverFromPed;
pub use crate::natives::client::task_seek_cover_from_pos as TaskSeekCoverFromPos;
pub use crate::natives::client::task_seek_cover_to_coords as TaskSeekCoverToCoords;
pub use crate::natives::client::task_seek_cover_to_cover_point as TaskSeekCoverToCoverPoint;
pub use crate::natives::client::task_set_blocking_of_non_temporary_events as TaskSetBlockingOfNonTemporaryEvents;
pub use crate::natives::client::task_set_decision_maker as TaskSetDecisionMaker;
pub use crate::natives::client::task_set_sphere_defensive_area as TaskSetSphereDefensiveArea;
pub use crate::natives::client::task_shark_circle_coord as TaskSharkCircleCoord;
pub use crate::natives::client::task_shocking_event_react as TaskShockingEventReact;
pub use crate::natives::client::task_shoot_at_coord as TaskShootAtCoord;
pub use crate::natives::client::task_shoot_at_entity as TaskShootAtEntity;
pub use crate::natives::client::task_shuffle_to_next_vehicle_seat as TaskShuffleToNextVehicleSeat;
pub use crate::natives::client::task_sky_dive as TaskSkyDive;
pub use crate::natives::client::task_smart_flee_coord as TaskSmartFleeCoord;
pub use crate::natives::client::task_smart_flee_ped as TaskSmartFleePed;
pub use crate::natives::client::task_stand_guard as TaskStandGuard;
pub use crate::natives::client::task_stand_still as TaskStandStill;
pub use crate::natives::client::task_start_scenario_at_position as TaskStartScenarioAtPosition;
pub use crate::natives::client::task_start_scenario_in_place as TaskStartScenarioInPlace;
pub use crate::natives::client::task_stay_in_cover as TaskStayInCover;
pub use crate::natives::client::task_stealth_kill as TaskStealthKill;
pub use crate::natives::client::task_stop_phone_gesture_animation as TaskStopPhoneGestureAnimation;
pub use crate::natives::client::task_submarine_goto_and_stop as TaskSubmarineGotoAndStop;
pub use crate::natives::client::task_swap_weapon as TaskSwapWeapon;
pub use crate::natives::client::task_sweep_aim_entity as TaskSweepAimEntity;
pub use crate::natives::client::task_sweep_aim_position as TaskSweepAimPosition;
pub use crate::natives::client::task_synchronized_scene as TaskSynchronizedScene;
pub use crate::natives::client::task_throw_projectile as TaskThrowProjectile;
pub use crate::natives::client::task_toggle_duck as TaskToggleDuck;
pub use crate::natives::client::task_turn_ped_to_face_coord as TaskTurnPedToFaceCoord;
pub use crate::natives::client::task_turn_ped_to_face_entity as TaskTurnPedToFaceEntity;
pub use crate::natives::client::task_use_mobile_phone as TaskUseMobilePhone;
pub use crate::natives::client::task_use_mobile_phone_timed as TaskUseMobilePhoneTimed;
pub use crate::natives::client::task_use_nearest_scenario_chain_to_coord as TaskUseNearestScenarioChainToCoord;
pub use crate::natives::client::task_use_nearest_scenario_chain_to_coord_warp as TaskUseNearestScenarioChainToCoordWarp;
pub use crate::natives::client::task_use_nearest_scenario_to_coord as TaskUseNearestScenarioToCoord;
pub use crate::natives::client::task_use_nearest_scenario_to_coord_warp as TaskUseNearestScenarioToCoordWarp;
pub use crate::natives::client::task_vehicle_aim_at_coord as TaskVehicleAimAtCoord;
pub use crate::natives::client::task_vehicle_aim_at_ped as TaskVehicleAimAtPed;
pub use crate::natives::client::task_vehicle_chase as TaskVehicleChase;
pub use crate::natives::client::task_vehicle_drive_to_coord as TaskVehicleDriveToCoord;
pub use crate::natives::client::task_vehicle_drive_to_coord_longrange as TaskVehicleDriveToCoordLongrange;
pub use crate::natives::client::task_vehicle_drive_wander as TaskVehicleDriveWander;
pub use crate::natives::client::task_vehicle_escort as TaskVehicleEscort;
pub use crate::natives::client::task_vehicle_follow as TaskVehicleFollow;
pub use crate::natives::client::task_vehicle_follow_waypoint_recording as TaskVehicleFollowWaypointRecording;
pub use crate::natives::client::task_vehicle_goto_navmesh as TaskVehicleGotoNavmesh;
pub use crate::natives::client::task_vehicle_heli_protect as TaskVehicleHeliProtect;
pub use crate::natives::client::task_vehicle_mission as TaskVehicleMission;
pub use crate::natives::client::task_vehicle_mission_coors_target as TaskVehicleMissionCoorsTarget;
pub use crate::natives::client::task_vehicle_mission_ped_target as TaskVehicleMissionPedTarget;
pub use crate::natives::client::task_vehicle_park as TaskVehiclePark;
pub use crate::natives::client::task_vehicle_play_anim as TaskVehiclePlayAnim;
pub use crate::natives::client::task_vehicle_shoot_at_coord as TaskVehicleShootAtCoord;
pub use crate::natives::client::task_vehicle_shoot_at_ped as TaskVehicleShootAtPed;
pub use crate::natives::client::task_vehicle_temp_action as TaskVehicleTempAction;
pub use crate::natives::client::task_wander_in_area as TaskWanderInArea;
pub use crate::natives::client::task_wander_specific as TaskWanderSpecific;
pub use crate::natives::client::task_wander_standard as TaskWanderStandard;
pub use crate::natives::client::task_warp_ped_directly_into_cover as TaskWarpPedDirectlyIntoCover;
pub use crate::natives::client::task_warp_ped_into_vehicle as TaskWarpPedIntoVehicle;
pub use crate::natives::client::task_writhe as TaskWrithe;
pub use crate::natives::client::terminate_all_scripts_with_this_name as TerminateAllScriptsWithThisName;
pub use crate::natives::client::terminate_this_thread as TerminateThisThread;
pub use crate::natives::client::terminate_thread as TerminateThread;
pub use crate::natives::client::terraingrid_activate as TerraingridActivate;
pub use crate::natives::client::terraingrid_set_colours as TerraingridSetColours;
pub use crate::natives::client::terraingrid_set_params as TerraingridSetParams;
pub use crate::natives::client::test_probe_against_all_water as TestProbeAgainstAllWater;
pub use crate::natives::client::test_probe_against_water as TestProbeAgainstWater;
pub use crate::natives::client::test_vertical_probe_against_all_water as TestVerticalProbeAgainstAllWater;
pub use crate::natives::client::texture_download_get_name as TextureDownloadGetName;
pub use crate::natives::client::texture_download_has_failed as TextureDownloadHasFailed;
pub use crate::natives::client::texture_download_release as TextureDownloadRelease;
pub use crate::natives::client::texture_download_request as TextureDownloadRequest;
#[doc(hidden)]
pub use crate::natives::client::thefeed_update_item_texture as ThefeedAddTxdRef;
pub use crate::natives::client::thefeed_auto_post_gametips_off as ThefeedAutoPostGametipsOff;
pub use crate::natives::client::thefeed_auto_post_gametips_on as ThefeedAutoPostGametipsOn;
#[doc(hidden)]
pub use crate::natives::client::thefeed_reset_all_parameters as ThefeedClearAnimpostfx;
pub use crate::natives::client::thefeed_clear_frozen_post as ThefeedClearFrozenPost;
#[doc(hidden)]
pub use crate::natives::client::thefeed_auto_post_gametips_off as ThefeedCommentTeleportPoolOff;
#[doc(hidden)]
pub use crate::natives::client::thefeed_auto_post_gametips_on as ThefeedCommentTeleportPoolOn;
#[doc(hidden)]
pub use crate::natives::client::thefeed_disable_loading_screen_tips as ThefeedDisable;
#[doc(hidden)]
pub use crate::natives::client::thefeed_sps_extend_widescreen_off as ThefeedDisableBaselineOffset;
pub use crate::natives::client::thefeed_disable_loading_screen_tips as ThefeedDisableLoadingScreenTips;
pub use crate::natives::client::thefeed_display_loading_screen_tips as ThefeedDisplayLoadingScreenTips;
#[doc(hidden)]
pub use crate::natives::client::thefeed_display_loading_screen_tips as ThefeedEnable;
#[doc(hidden)]
pub use crate::natives::client::thefeed_sps_extend_widescreen_on as ThefeedEnableBaselineOffset;
#[doc(hidden)]
pub use crate::natives::client::thefeed_clear_frozen_post as ThefeedFlushPersistent;
pub use crate::natives::client::thefeed_flush_queue as ThefeedFlushQueue;
pub use crate::natives::client::thefeed_force_render_off as ThefeedForceRenderOff;
pub use crate::natives::client::thefeed_force_render_on as ThefeedForceRenderOn;
pub use crate::natives::client::thefeed_freeze_next_post as ThefeedFreezeNextPost;
#[doc(hidden)]
pub use crate::natives::client::thefeed_get_first_visible_delete_remaining as ThefeedGetCurrentNotification;
pub use crate::natives::client::thefeed_get_first_visible_delete_remaining as ThefeedGetFirstVisibleDeleteRemaining;
#[doc(hidden)]
pub use crate::natives::client::thefeed_force_render_off as ThefeedHideGtaoTooltips;
pub use crate::natives::client::thefeed_hide_this_frame as ThefeedHideThisFrame;
pub use crate::natives::client::thefeed_is_paused as ThefeedIsPaused;
#[doc(hidden)]
pub use crate::natives::client::thefeed_set_next_post_background_color as ThefeedNextPostBackgroundColor;
pub use crate::natives::client::thefeed_only_show_tooltips as ThefeedOnlyShowTooltips;
pub use crate::natives::client::thefeed_pause as ThefeedPause;
pub use crate::natives::client::thefeed_remove_item as ThefeedRemoveItem;
pub use crate::natives::client::thefeed_reset_all_parameters as ThefeedResetAllParameters;
pub use crate::natives::client::thefeed_resume as ThefeedResume;
pub use crate::natives::client::thefeed_set_animpostfx_color as ThefeedSetAnimpostfxColor;
pub use crate::natives::client::thefeed_set_animpostfx_count as ThefeedSetAnimpostfxCount;
pub use crate::natives::client::thefeed_set_animpostfx_sound as ThefeedSetAnimpostfxSound;
pub use crate::natives::client::thefeed_set_flush_animpostfx as ThefeedSetFlushAnimpostfx;
pub use crate::natives::client::thefeed_set_next_post_background_color as ThefeedSetNextPostBackgroundColor;
#[doc(hidden)]
pub use crate::natives::client::thefeed_freeze_next_post as ThefeedSetNextPostPersistent;
pub use crate::natives::client::thefeed_set_scripted_menu_height as ThefeedSetScriptedMenuHeight;
#[doc(hidden)]
pub use crate::natives::client::thefeed_auto_post_gametips_off as ThefeedShowGtaoTooltips;
pub use crate::natives::client::thefeed_sps_extend_widescreen_off as ThefeedSpsExtendWidescreenOff;
pub use crate::natives::client::thefeed_sps_extend_widescreen_on as ThefeedSpsExtendWidescreenOn;
pub use crate::natives::client::thefeed_update_item_texture as ThefeedUpdateItemTexture;
pub use crate::natives::client::timera as Timera;
pub use crate::natives::client::timerb as Timerb;
pub use crate::natives::client::timestep as Timestep;
pub use crate::natives::client::title_texture_download_request as TitleTextureDownloadRequest;
pub use crate::natives::client::to_float as ToFloat;
pub use crate::natives::client::toggle_paused_renderphases as TogglePausedRenderphases;
pub use crate::natives::client::toggle_show_optional_stunt_jump_camera as ToggleShowOptionalStuntJumpCamera;
pub use crate::natives::client::toggle_stealth_radar as ToggleStealthRadar;
pub use crate::natives::client::toggle_use_pickups_for_player as ToggleUsePickupsForPlayer;
pub use crate::natives::client::toggle_vehicle_mod as ToggleVehicleMod;
pub use crate::natives::client::track_object_visibility as TrackObjectVisibility;
pub use crate::natives::client::track_vehicle_visibility as TrackVehicleVisibility;
#[doc(hidden)]
pub use crate::natives::client::transform_to_car as TransformStormbergToRoadVehicle;
#[doc(hidden)]
pub use crate::natives::client::transform_to_submarine as TransformStormbergToWaterVehicle;
#[doc(hidden)]
pub use crate::natives::client::transform_to_car as TransformSubmarineToVehicle;
pub use crate::natives::client::transform_to_car as TransformToCar;
pub use crate::natives::client::transform_to_submarine as TransformToSubmarine;
#[doc(hidden)]
pub use crate::natives::client::transform_to_submarine as TransformVehicleToSubmarine;
#[doc(hidden)]
pub use crate::natives::client::trigger_screenblur_fade_out as TransitionFromBlurred;
#[doc(hidden)]
pub use crate::natives::client::trigger_screenblur_fade_in as TransitionToBlurred;
pub use crate::natives::client::trigger_event_internal as TriggerEventInternal;
pub use crate::natives::client::trigger_latent_server_event_internal as TriggerLatentServerEventInternal;
pub use crate::natives::client::trigger_music_event as TriggerMusicEvent;
pub use crate::natives::client::trigger_screenblur_fade_in as TriggerScreenblurFadeIn;
pub use crate::natives::client::trigger_screenblur_fade_out as TriggerScreenblurFadeOut;
pub use crate::natives::client::trigger_script_crc_check_on_player as TriggerScriptCrcCheckOnPlayer;
pub use crate::natives::client::trigger_script_event as TriggerScriptEvent;
pub use crate::natives::client::trigger_script_event_2 as TriggerScriptEvent_2;
pub use crate::natives::client::trigger_server_event_internal as TriggerServerEventInternal;
pub use crate::natives::client::trigger_siren as TriggerSiren;
pub use crate::natives::client::trigger_sonar_blip as TriggerSonarBlip;
pub use crate::natives::client::trigger_vehicle_weapon_reload as TriggerVehicleWeaponReload;
pub use crate::natives::client::ugc_cancel_query as UgcCancelQuery;
pub use crate::natives::client::ugc_clear_create_result as UgcClearCreateResult;
pub use crate::natives::client::ugc_clear_modify_result as UgcClearModifyResult;
pub use crate::natives::client::ugc_clear_offline_query as UgcClearOfflineQuery;
pub use crate::natives::client::ugc_clear_query_results as UgcClearQueryResults;
pub use crate::natives::client::ugc_copy_content as UgcCopyContent;
pub use crate::natives::client::ugc_create_content as UgcCreateContent;
pub use crate::natives::client::ugc_create_mission as UgcCreateMission;
pub use crate::natives::client::ugc_did_get_succeed as UgcDidGetSucceed;
pub use crate::natives::client::ugc_get_bookmarked_content as UgcGetBookmarkedContent;
pub use crate::natives::client::ugc_get_cached_description as UgcGetCachedDescription;
#[doc(hidden)]
pub use crate::natives::client::ugc_get_content_path as UgcGetCloudPath;
pub use crate::natives::client::ugc_get_content_category as UgcGetContentCategory;
pub use crate::natives::client::ugc_get_content_description_hash as UgcGetContentDescriptionHash;
pub use crate::natives::client::ugc_get_content_file_version as UgcGetContentFileVersion;
pub use crate::natives::client::ugc_get_content_has_player_bookmarked as UgcGetContentHasPlayerBookmarked;
pub use crate::natives::client::ugc_get_content_has_player_record as UgcGetContentHasPlayerRecord;
pub use crate::natives::client::ugc_get_content_hash as UgcGetContentHash;
pub use crate::natives::client::ugc_get_content_id as UgcGetContentId;
pub use crate::natives::client::ugc_get_content_is_published as UgcGetContentIsPublished;
pub use crate::natives::client::ugc_get_content_is_verified as UgcGetContentIsVerified;
pub use crate::natives::client::ugc_get_content_language as UgcGetContentLanguage;
pub use crate::natives::client::ugc_get_content_name as UgcGetContentName;
pub use crate::natives::client::ugc_get_content_num as UgcGetContentNum;
pub use crate::natives::client::ugc_get_content_path as UgcGetContentPath;
pub use crate::natives::client::ugc_get_content_rating as UgcGetContentRating;
pub use crate::natives::client::ugc_get_content_rating_count as UgcGetContentRatingCount;
pub use crate::natives::client::ugc_get_content_rating_negative_count as UgcGetContentRatingNegativeCount;
pub use crate::natives::client::ugc_get_content_rating_positive_count as UgcGetContentRatingPositiveCount;
pub use crate::natives::client::ugc_get_content_total as UgcGetContentTotal;
pub use crate::natives::client::ugc_get_content_updated_date as UgcGetContentUpdatedDate;
pub use crate::natives::client::ugc_get_content_user_id as UgcGetContentUserId;
pub use crate::natives::client::ugc_get_content_user_name as UgcGetContentUserName;
pub use crate::natives::client::ugc_get_create_content_id as UgcGetCreateContentId;
pub use crate::natives::client::ugc_get_create_result as UgcGetCreateResult;
pub use crate::natives::client::ugc_get_creator_num as UgcGetCreatorNum;
pub use crate::natives::client::ugc_get_crew_content as UgcGetCrewContent;
pub use crate::natives::client::ugc_get_friend_content as UgcGetFriendContent;
pub use crate::natives::client::ugc_get_get_by_category as UgcGetGetByCategory;
pub use crate::natives::client::ugc_get_modify_result as UgcGetModifyResult;
pub use crate::natives::client::ugc_get_my_content as UgcGetMyContent;
pub use crate::natives::client::ugc_get_query_result as UgcGetQueryResult;
pub use crate::natives::client::ugc_get_root_content_id as UgcGetRootContentId;
pub use crate::natives::client::ugc_has_create_finished as UgcHasCreateFinished;
pub use crate::natives::client::ugc_has_get_finished as UgcHasGetFinished;
pub use crate::natives::client::ugc_has_modify_finished as UgcHasModifyFinished;
pub use crate::natives::client::ugc_is_getting as UgcIsGetting;
pub use crate::natives::client::ugc_is_language_supported as UgcIsLanguageSupported;
pub use crate::natives::client::ugc_policies_make_private as UgcPoliciesMakePrivate;
pub use crate::natives::client::ugc_publish as UgcPublish;
pub use crate::natives::client::ugc_query_by_content_id as UgcQueryByContentId;
pub use crate::natives::client::ugc_query_by_content_ids as UgcQueryByContentIds;
pub use crate::natives::client::ugc_query_my_content as UgcQueryMyContent;
pub use crate::natives::client::ugc_query_recently_created_content as UgcQueryRecentlyCreatedContent;
pub use crate::natives::client::ugc_request_cached_description as UgcRequestCachedDescription;
pub use crate::natives::client::ugc_request_content_data_from_index as UgcRequestContentDataFromIndex;
pub use crate::natives::client::ugc_request_content_data_from_params as UgcRequestContentDataFromParams;
pub use crate::natives::client::ugc_set_bookmarked as UgcSetBookmarked;
pub use crate::natives::client::ugc_set_deleted as UgcSetDeleted;
pub use crate::natives::client::ugc_set_player_data as UgcSetPlayerData;
pub use crate::natives::client::ugc_set_query_data_from_offline as UgcSetQueryDataFromOffline;
pub use crate::natives::client::ugc_texture_download_request as UgcTextureDownloadRequest;
pub use crate::natives::client::ugc_update_content as UgcUpdateContent;
pub use crate::natives::client::ugc_update_mission as UgcUpdateMission;
pub use crate::natives::client::ui3dscene_is_available as Ui3dsceneIsAvailable;
pub use crate::natives::client::ui3dscene_push_preset as Ui3dscenePushPreset;
#[doc(hidden)]
pub use crate::natives::client::ui_started_end_user_benchmark as UiIsSingleplayerPauseMenuActive;
pub use crate::natives::client::ui_started_end_user_benchmark as UiStartedEndUserBenchmark;
pub use crate::natives::client::unblock_decision_maker_event as UnblockDecisionMakerEvent;
pub use crate::natives::client::unblock_speech_context_group as UnblockSpeechContextGroup;
pub use crate::natives::client::uncuff_ped as UncuffPed;
#[doc(hidden)]
pub use crate::natives::client::unpatch_decal_diffuse_map as UndoDecalTextureOverride;
pub use crate::natives::client::unfreeze_radio_station as UnfreezeRadioStation;
#[doc(hidden)]
pub use crate::natives::client::get_interior_at_coords_with_typehash as UnkGetInteriorAtCoords;
pub use crate::natives::client::unload_cloud_hat as UnloadCloudHat;
pub use crate::natives::client::unload_content_change_set_group as UnloadContentChangeSetGroup;
pub use crate::natives::client::unlock_minimap_angle as UnlockMinimapAngle;
pub use crate::natives::client::unlock_minimap_position as UnlockMinimapPosition;
pub use crate::natives::client::unlock_mission_news_story as UnlockMissionNewsStory;
pub use crate::natives::client::unlock_radio_station_track_list as UnlockRadioStationTrackList;
pub use crate::natives::client::unpatch_decal_diffuse_map as UnpatchDecalDiffuseMap;
pub use crate::natives::client::unpause_playback_recorded_vehicle as UnpausePlaybackRecordedVehicle;
pub use crate::natives::client::unpin_interior as UnpinInterior;
pub use crate::natives::client::unpin_rope_vertex as UnpinRopeVertex;
pub use crate::natives::client::unregister_pedheadshot as UnregisterPedheadshot;
pub use crate::natives::client::unregister_raw_nui_callback as UnregisterRawNuiCallback;
pub use crate::natives::client::unregister_script_with_audio as UnregisterScriptWithAudio;
pub use crate::natives::client::unrequest_tennis_banks as UnrequestTennisBanks;
pub use crate::natives::client::update_lights_on_entity as UpdateLightsOnEntity;
#[doc(hidden)]
pub use crate::natives::client::update_unlockable_dj_radio_tracks as UpdateLsur;
pub use crate::natives::client::update_mapdata_entity as UpdateMapdataEntity;
pub use crate::natives::client::update_navmesh_blocking_object as UpdateNavmeshBlockingObject;
pub use crate::natives::client::update_onscreen_keyboard as UpdateOnscreenKeyboard;
pub use crate::natives::client::update_ped_head_blend_data as UpdatePedHeadBlendData;
pub use crate::natives::client::update_player_teleport as UpdatePlayerTeleport;
pub use crate::natives::client::update_sound_coord as UpdateSoundCoord;
#[doc(hidden)]
pub use crate::natives::client::presence_event_updatestat_float as UpdateStatFloat;
#[doc(hidden)]
pub use crate::natives::client::presence_event_updatestat_int as UpdateStatInt;
pub use crate::natives::client::update_task_aim_gun_scripted_target as UpdateTaskAimGunScriptedTarget;
pub use crate::natives::client::update_task_hands_up_duration as UpdateTaskHandsUpDuration;
pub use crate::natives::client::update_task_sweep_aim_entity as UpdateTaskSweepAimEntity;
pub use crate::natives::client::update_task_sweep_aim_position as UpdateTaskSweepAimPosition;
pub use crate::natives::client::update_unlockable_dj_radio_tracks as UpdateUnlockableDjRadioTracks;
pub use crate::natives::client::use_fake_mp_cash as UseFakeMpCash;
pub use crate::natives::client::use_footstep_script_sweeteners as UseFootstepScriptSweeteners;
#[doc(hidden)]
pub use crate::natives::client::set_instance_priority_mode as UseFreemodeMapBehavior;
pub use crate::natives::client::use_particle_fx_asset as UseParticleFxAsset;
#[doc(hidden)]
pub use crate::natives::client::use_particle_fx_asset as UseParticleFxAssetNextCall;
pub use crate::natives::client::use_player_colour_instead_of_team_colour as UsePlayerColourInsteadOfTeamColour;
pub use crate::natives::client::use_script_cam_for_ambient_population_origin_this_frame as UseScriptCamForAmbientPopulationOriginThisFrame;
pub use crate::natives::client::use_siren_as_horn as UseSirenAsHorn;
#[doc(hidden)]
pub use crate::natives::client::use_vehicle_cam_stunt_settings_this_update as UseStuntCameraThisFrame;
pub use crate::natives::client::use_vehicle_cam_stunt_settings_this_update as UseVehicleCamStuntSettingsThisUpdate;
pub use crate::natives::client::use_waypoint_recording_as_assisted_movement_route as UseWaypointRecordingAsAssistedMovementRoute;
pub use crate::natives::client::using_mission_creator as UsingMissionCreator;
#[doc(hidden)]
pub use crate::natives::client::refresh_player_list_stats as UsingNetworkWeapontype;
pub use crate::natives::client::vdist as Vdist;
pub use crate::natives::client::vdist2 as Vdist2;
pub use crate::natives::client::veh_to_net as VehToNet;
#[doc(hidden)]
pub use crate::natives::client::is_plane_landing_gear_intact as VehicleHasLandingGear;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_parachute_model as VehicleSetCustomParachuteModel;
#[doc(hidden)]
pub use crate::natives::client::set_vehicle_parachute_texture_variation as VehicleSetCustomParachuteTexture;
pub use crate::natives::client::vehicle_waypoint_playback_override_speed as VehicleWaypointPlaybackOverrideSpeed;
pub use crate::natives::client::vehicle_waypoint_playback_pause as VehicleWaypointPlaybackPause;
pub use crate::natives::client::vehicle_waypoint_playback_resume as VehicleWaypointPlaybackResume;
pub use crate::natives::client::vehicle_waypoint_playback_use_default_speed as VehicleWaypointPlaybackUseDefaultSpeed;
pub use crate::natives::client::vmag as Vmag;
pub use crate::natives::client::vmag2 as Vmag2;
pub use crate::natives::client::wait as Wait;
#[doc(hidden)]
pub use crate::natives::client::set_heli_tail_boom_can_break_off as WasCounterActivated;
pub use crate::natives::client::was_cutscene_skipped as WasCutsceneSkipped;
pub use crate::natives::client::was_event_canceled as WasEventCanceled;
pub use crate::natives::client::was_ped_killed_by_stealth as WasPedKilledByStealth;
pub use crate::natives::client::was_ped_killed_by_takedown as WasPedKilledByTakedown;
pub use crate::natives::client::was_ped_knocked_out as WasPedKnockedOut;
pub use crate::natives::client::was_ped_skeleton_updated as WasPedSkeletonUpdated;
pub use crate::natives::client::wash_decals_from_vehicle as WashDecalsFromVehicle;
pub use crate::natives::client::wash_decals_in_range as WashDecalsInRange;
pub use crate::natives::client::water_override_fade_in as WaterOverrideFadeIn;
pub use crate::natives::client::water_override_fade_out as WaterOverrideFadeOut;
pub use crate::natives::client::water_override_set_oceannoiseminamplitude as WaterOverrideSetOceannoiseminamplitude;
pub use crate::natives::client::water_override_set_oceanwaveamplitude as WaterOverrideSetOceanwaveamplitude;
pub use crate::natives::client::water_override_set_oceanwavemaxamplitude as WaterOverrideSetOceanwavemaxamplitude;
pub use crate::natives::client::water_override_set_oceanwaveminamplitude as WaterOverrideSetOceanwaveminamplitude;
pub use crate::natives::client::water_override_set_ripplebumpiness as WaterOverrideSetRipplebumpiness;
pub use crate::natives::client::water_override_set_rippledisturb as WaterOverrideSetRippledisturb;
pub use crate::natives::client::water_override_set_ripplemaxbumpiness as WaterOverrideSetRipplemaxbumpiness;
pub use crate::natives::client::water_override_set_rippleminbumpiness as WaterOverrideSetRippleminbumpiness;
pub use crate::natives::client::water_override_set_shorewaveamplitude as WaterOverrideSetShorewaveamplitude;
pub use crate::natives::client::water_override_set_shorewavemaxamplitude as WaterOverrideSetShorewavemaxamplitude;
pub use crate::natives::client::water_override_set_shorewaveminamplitude as WaterOverrideSetShorewaveminamplitude;
pub use crate::natives::client::water_override_set_strength as WaterOverrideSetStrength;
pub use crate::natives::client::waypoint_playback_get_is_paused as WaypointPlaybackGetIsPaused;
pub use crate::natives::client::waypoint_playback_override_speed as WaypointPlaybackOverrideSpeed;
pub use crate::natives::client::waypoint_playback_pause as WaypointPlaybackPause;
pub use crate::natives::client::waypoint_playback_resume as WaypointPlaybackResume;
pub use crate::natives::client::waypoint_playback_start_aiming_at_coord as WaypointPlaybackStartAimingAtCoord;
pub use crate::natives::client::waypoint_playback_start_aiming_at_ped as WaypointPlaybackStartAimingAtPed;
pub use crate::natives::client::waypoint_playback_start_shooting_at_coord as WaypointPlaybackStartShootingAtCoord;
pub use crate::natives::client::waypoint_playback_start_shooting_at_ped as WaypointPlaybackStartShootingAtPed;
pub use crate::natives::client::waypoint_playback_stop_aiming_or_shooting as WaypointPlaybackStopAimingOrShooting;
pub use crate::natives::client::waypoint_playback_use_default_speed as WaypointPlaybackUseDefaultSpeed;
pub use crate::natives::client::waypoint_recording_get_closest_waypoint as WaypointRecordingGetClosestWaypoint;
pub use crate::natives::client::waypoint_recording_get_coord as WaypointRecordingGetCoord;
pub use crate::natives::client::waypoint_recording_get_num_points as WaypointRecordingGetNumPoints;
pub use crate::natives::client::waypoint_recording_get_speed_at_point as WaypointRecordingGetSpeedAtPoint;
pub use crate::natives::client::withdraw_vc as WithdrawVc;
#[doc(hidden)]
pub use crate::natives::client::get_screen_coord_from_world_coord as World3dToScreen2d;
pub use crate::natives::client::would_entity_be_occluded as WouldEntityBeOccluded;
