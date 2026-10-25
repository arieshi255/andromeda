use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader>() == 104);
  assert!(align_of::<crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      _magic
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      version
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      operating_system_type
    ) == 14
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      game_build_revision
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      timestamp
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      total_ms
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      displayed_ms
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      content_finder_condition_id
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      flags
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      local_content_id
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      _job_ids
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      player_index
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      replay_length
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYHeader,
      _b_npc_names
    ) == 78
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::ActionTimelineSequencer>() == 496);
  assert!(align_of::<crate::native::client::game::control::ActionTimelineSequencer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::ActionTimelineSequencer,
      _scheduler_timelines
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::ActionTimelineSequencer,
      _timeline_ids
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::ActionTimelineSequencer,
      _timeline_ids2
    ) == 252
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::ActionTimelineSequencer,
      _timeline_ids3
    ) == 280
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::ActionTimelineSequencer,
      _timeline_ids4
    ) == 308
  );
  assert!(core::mem::offset_of!(crate::native::client::game::control::ActionTimelineSequencer, _unk150) == 336);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::ActionTimelineSequencer,
      _timeline_speeds
    ) == 340
  );
  assert!(core::mem::offset_of!(crate::native::client::game::control::ActionTimelineSequencer, parent) == 456);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::CameraManager>() == 400);
  assert!(align_of::<crate::native::client::game::control::CameraManager>() == 8);
  assert!(crate::native::client::game::control::CameraManager::CAMERA_OFFSET == 0);
  assert!(crate::native::client::game::control::CameraManager::_CAMERAS_OFFSET == 0);
  assert!(crate::native::client::game::control::CameraManager::LOW_CUT_CAMERA_OFFSET == 8);
  assert!(crate::native::client::game::control::CameraManager::LOBBY_CAMERA_OFFSET == 16);
  assert!(crate::native::client::game::control::CameraManager::SPECTATOR_CAMERA_OFFSET == 24);
  assert!(crate::native::client::game::control::CameraManager::AIMING_CAMERA_OFFSET == 32);
  assert!(crate::native::client::game::control::CameraManager::ACTIVE_CAMERA_INDEX_OFFSET == 72);
  assert!(crate::native::client::game::control::CameraManager::PREVIOUS_CAMERA_INDEX_OFFSET == 76);
  assert!(crate::native::client::game::control::CameraManager::UNK_CAMERA_OFFSET == 96);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::CharacterLookAtControlParam>() == 480);
  assert!(align_of::<crate::native::client::game::control::CharacterLookAtControlParam>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::CharacterLookAtControlParam,
      virtual_table
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::CharacterLookAtControlParam,
      target_param
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::CharacterLookAtController>() == 2960);
  assert!(align_of::<crate::native::client::game::control::CharacterLookAtController>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::CharacterLookAtController,
      virtual_table
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::CharacterLookAtController,
      owner_object
    ) == 16
  );
  assert!(core::mem::offset_of!(crate::native::client::game::control::CharacterLookAtController, _params) == 32);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::CharacterLookAtController,
      param_count
    ) == 2916
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::CharacterLookAtTargetParam>() == 40);
  assert!(align_of::<crate::native::client::game::control::CharacterLookAtTargetParam>() == 8);
  assert!(crate::native::client::game::control::CharacterLookAtTargetParam::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::control::CharacterLookAtTargetParam::TYPE__OFFSET == 8);
  assert!(crate::native::client::game::control::CharacterLookAtTargetParam::TARGET_ID_OFFSET == 16);
  assert!(crate::native::client::game::control::CharacterLookAtTargetParam::UNK10_OFFSET == 16);
  assert!(crate::native::client::game::control::CharacterLookAtTargetParam::UNK20_OFFSET == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::Control>() == 30448);
  assert!(align_of::<crate::native::client::game::control::Control>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::control::Control, camera_manager) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::control::Control, target_system) == 400);
  assert!(core::mem::offset_of!(crate::native::client::game::control::Control, is_walking_during_autorun) == 29976);
  assert!(core::mem::offset_of!(crate::native::client::game::control::Control, is_walking) == 30263);
  assert!(core::mem::offset_of!(crate::native::client::game::control::Control, spectator_system) == 30344);
  assert!(core::mem::offset_of!(crate::native::client::game::control::Control, local_player_entity_id) == 30360);
  assert!(core::mem::offset_of!(crate::native::client::game::control::Control, local_player) == 30368);
  assert!(core::mem::offset_of!(crate::native::client::game::control::Control, view_projection_matrix) == 30384);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::EmoteController>() == 64);
  assert!(align_of::<crate::native::client::game::control::EmoteController>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::control::EmoteController, owner_object) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::control::EmoteController, emote_id) == 20);
  assert!(core::mem::offset_of!(crate::native::client::game::control::EmoteController, stance) == 22);
  assert!(core::mem::offset_of!(crate::native::client::game::control::EmoteController, unk17) == 23);
  assert!(core::mem::offset_of!(crate::native::client::game::control::EmoteController, target) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::control::EmoteController, current_pose_type) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::control::EmoteController, c_pose_state) == 33);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::EmoteManager>() == 64);
  assert!(align_of::<crate::native::client::game::control::EmoteManager>() == 8);
  assert!(crate::native::client::game::control::EmoteManager::CHANGE_EVENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::control::EmoteManager::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::control::EmoteManager::IDLE_POSE_COUNTDOWN_OFFSET == 48);
  assert!(crate::native::client::game::control::EmoteManager::IDLE_POSE_TYPE_OFFSET == 60);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::GameObjectArray>() == 6560);
  assert!(align_of::<crate::native::client::game::control::GameObjectArray>() == 4);
  assert!(crate::native::client::game::control::GameObjectArray::LENGTH_OFFSET == 0);
  assert!(crate::native::client::game::control::GameObjectArray::_OBJECTS_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::InputManager>() == 96);
  assert!(align_of::<crate::native::client::game::control::InputManager>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::InputManager,
      mouse_button_hold_state_raw
    ) == 40
  );
  assert!(core::mem::offset_of!(crate::native::client::game::control::InputManager, mouse_drag_distance) == 44);
  assert!(core::mem::offset_of!(crate::native::client::game::control::InputManager, mouse_drag_delta_x) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::control::InputManager, mouse_drag_delta_y) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::control::InputManager, mouse_drag_start_x) == 56);
  assert!(core::mem::offset_of!(crate::native::client::game::control::InputManager, mouse_drag_start_y) == 60);
  assert!(core::mem::offset_of!(crate::native::client::game::control::InputManager, mouse_drag_active) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::control::InputManager, cursor_rect_active) == 72);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::SpectatorSystem>() == 208);
  assert!(align_of::<crate::native::client::game::control::SpectatorSystem>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::control::SpectatorSystem, _spectator_spots) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::control::SpectatorSystem, focus_object_id) == 172);
  assert!(core::mem::offset_of!(crate::native::client::game::control::SpectatorSystem, focus_spot_index) == 176);
  assert!(core::mem::offset_of!(crate::native::client::game::control::SpectatorSystem, focus_x) == 180);
  assert!(core::mem::offset_of!(crate::native::client::game::control::SpectatorSystem, focus_y) == 184);
  assert!(core::mem::offset_of!(crate::native::client::game::control::SpectatorSystem, focus_z) == 188);
  assert!(core::mem::offset_of!(crate::native::client::game::control::SpectatorSystem, focus_dir_h) == 192);
  assert!(core::mem::offset_of!(crate::native::client::game::control::SpectatorSystem, focus_dir_v) == 196);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::TargetSystem>() == 28400);
  assert!(align_of::<crate::native::client::game::control::TargetSystem>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::TargetSystem,
      target_circle_manager
    ) == 32
  );
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, target_outline_info) == 112);
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, target) == 128);
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, soft_target) == 136);
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, g_pose_target) == 152);
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, idle_cam_target) == 160);
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, mouse_over_target) == 208);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::TargetSystem,
      mouse_over_nameplate_target
    ) == 224
  );
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, focus_target) == 248);
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, previous_target) == 272);
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, target_object_id) == 320);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::TargetSystem,
      targetable_objects_on_screen
    ) == 328
  );
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, object_filter_array1) == 8568);
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, object_filter_array2) == 15128);
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, object_filter_array3) == 21688);
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, _target_modes) == 28256);
  assert!(core::mem::offset_of!(crate::native::client::game::control::TargetSystem, target_mode_index) == 28288);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::TimelineTransitController>() == 192);
  assert!(align_of::<crate::native::client::game::control::TimelineTransitController>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::character_look_at_control_param_members::CharacterLookAtControlParamVirtualTable>() == 1);
  assert!(align_of::<crate::native::client::game::control::character_look_at_control_param_members::CharacterLookAtControlParamVirtualTable>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::client::game::control::character_look_at_controller_members::CharacterLookAtControllerVirtualTable
    >() ==
      1
  );
  assert!(
    align_of::<
      crate::native::client::game::control::character_look_at_controller_members::CharacterLookAtControllerVirtualTable
    >() ==
      1
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::character_look_at_target_param_members::CharacterLookAtTargetParamVirtualTable>() == 1);
  assert!(align_of::<crate::native::client::game::control::character_look_at_target_param_members::CharacterLookAtTargetParamVirtualTable>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes>() == 33);
  assert!(align_of::<crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes>() == 1);
  assert!(crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::NAME_OFFSET == 0);
  assert!(crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::UNLOCK_LINK_OFFSET == 8);
  assert!(crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::TEXT_COMMAND_OFFSET == 12);
  assert!(crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::ICON_OFFSET == 16);
  assert!(crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::ORDER_OFFSET == 20);
  assert!(
    crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::EMOTE_CATEGORY_OFFSET == 22
  );
  assert!(
    crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::SITTING_ON_GROUND_OFFSET == 23
  );
  assert!(
    crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::SITTING_IN_CHAIR_OFFSET == 24
  );
  assert!(crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::MOUNTED_OFFSET == 25);
  assert!(crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::FISHING_OFFSET == 26);
  assert!(crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::STANDING_OFFSET == 27);
  assert!(crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::SWIMMING_OFFSET == 28);
  assert!(crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::DIVING_OFFSET == 29);
  assert!(
    crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::HOLDING_TORCH_OFFSET == 30
  );
  assert!(
    crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::WEARING_FASHION_ACCESSORY_OFFSET ==
      31
  );
  assert!(
    crate::native::client::game::control::emote_controller_members::EmoteDetailsBytes::HOLDING_UMBRELLA_OFFSET == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::emote_controller_members::PlayEmoteOption>() == 32);
  assert!(align_of::<crate::native::client::game::control::emote_controller_members::PlayEmoteOption>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::emote_controller_members::PlayEmoteOption,
      virtual_table
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::emote_controller_members::PlayEmoteOption,
      target_id
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::emote_controller_members::PlayEmoteOption,
      flags
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::emote_controller_members::PlayEmoteOption,
      disable_sit_down_animation
    ) == 17
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::emote_controller_members::PlayEmoteOption,
      layout
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::emote_controller_members::play_emote_option_members::PlayEmoteOptionVirtualTable>() == 1);
  assert!(align_of::<crate::native::client::game::control::emote_controller_members::play_emote_option_members::PlayEmoteOptionVirtualTable>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::emote_manager_members::EmoteManagerVirtualTable>() == 16);
  assert!(align_of::<crate::native::client::game::control::emote_manager_members::EmoteManagerVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::emote_manager_members::EmoteManagerVirtualTable,
      on_config_change
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::move_control::MoveController>() == 1088);
  assert!(align_of::<crate::native::client::game::control::move_control::MoveController>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::move_control::MoveController,
      owner_object
    ) == 992
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::move_control::MoveController,
      movement_state
    ) == 1040
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::move_control::MoveController,
      flags438
    ) == 1080
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::spectator_system_members::SpectatorSpot>() == 20);
  assert!(align_of::<crate::native::client::game::control::spectator_system_members::SpectatorSpot>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::spectator_system_members::SpectatorSpot,
      x
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::spectator_system_members::SpectatorSpot,
      y
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::spectator_system_members::SpectatorSpot,
      z
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::spectator_system_members::SpectatorSpot,
      dir_h
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::spectator_system_members::SpectatorSpot,
      dir_v
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::target_system_members::CircleManager>() == 56);
  assert!(align_of::<crate::native::client::game::control::target_system_members::CircleManager>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::target_system_members::CircleManager,
      i_filter_command
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::target_system_members::CircleManager,
      weapon_drawn
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::target_system_members::CircleManager,
      framework
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::target_system_members::CircleManager,
      filter_group_index
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::target_system_members::CircleManager,
      filter_group_index2
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::target_system_members::CircleManager,
      cycling_enabled
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::target_system_members::CircleManager,
      custom_filter_enabled
    ) == 33
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::target_system_members::CircleManager,
      _custom_filters
    ) == 34
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::target_system_members::CircleManager,
      _target_filters
    ) == 38
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::control::target_system_members::OutlineInfo>() == 16);
  assert!(align_of::<crate::native::client::game::control::target_system_members::OutlineInfo>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::target_system_members::OutlineInfo,
      mouse_over_target
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::control::target_system_members::OutlineInfo,
      soft_target
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::cs_bonus_manager_members::CSBonusManagerVirtualTable>() == 16);
  assert!(align_of::<crate::native::client::game::cs_bonus_manager_members::CSBonusManagerVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::cs_bonus_manager_members::CSBonusManagerVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::cs_bonus_manager_members::CSBonusManagerVirtualTable,
      on_receive_packet
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::currency_manager_members::ContentCurrencyItem>() == 32);
  assert!(align_of::<crate::native::client::game::currency_manager_members::ContentCurrencyItem>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::currency_manager_members::ContentCurrencyItem,
      max_count
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::currency_manager_members::ContentCurrencyItem,
      count
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::currency_manager_members::ContentCurrencyItem,
      is_unlimited
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::currency_manager_members::CurrencyItem>() == 32);
  assert!(align_of::<crate::native::client::game::currency_manager_members::CurrencyItem>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::currency_manager_members::CurrencyItem,
      max_count
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::currency_manager_members::CurrencyItem,
      count
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::currency_manager_members::CurrencyItem,
      is_unlimited
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::currency_manager_members::SpecialCurrencyItem>() == 32);
  assert!(align_of::<crate::native::client::game::currency_manager_members::SpecialCurrencyItem>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::currency_manager_members::SpecialCurrencyItem,
      special_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::currency_manager_members::SpecialCurrencyItem,
      max_count
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::currency_manager_members::SpecialCurrencyItem,
      count
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::doman_enclave_manager_members::DomanEnclaveState>() == 8);
  assert!(align_of::<crate::native::client::game::doman_enclave_manager_members::DomanEnclaveState>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::doman_enclave_manager_members::DomanEnclaveState,
      donated
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::doman_enclave_manager_members::DomanEnclaveState,
      current_milestone
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::doman_enclave_manager_members::DomanEnclaveState,
      is_accepting_donations
    ) == 3
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::doman_enclave_manager_members::DomanEnclaveState,
      factor
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::doman_enclave_manager_members::DomanEnclaveState,
      allowance
    ) == 6
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::emj::Board>() == 3320);
  assert!(align_of::<crate::native::client::game::emj::Board>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::Board, _meld_lists) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::Board, _discard_piles) == 1376);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::Board, round_state) == 2448);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::emj::ClientTable>() == 5152);
  assert!(align_of::<crate::native::client::game::emj::ClientTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::ClientTable, table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::ClientTable, local_seat) == 5144);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::emj::EmjEngine>() == 16);
  assert!(align_of::<crate::native::client::game::emj::EmjEngine>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::EmjEngine, core) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::emj::EmjEngineCore>() == 1248);
  assert!(align_of::<crate::native::client::game::emj::EmjEngineCore>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::EmjEngineCore, table) == 1128);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::emj::Meld>() == 84);
  assert!(align_of::<crate::native::client::game::emj::Meld>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::Meld, type_) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::Meld, _tiles) == 20);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::emj::MeldList>() == 344);
  assert!(align_of::<crate::native::client::game::emj::MeldList>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::MeldList, count) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::MeldList, _melds) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::emj::Player>() == 904);
  assert!(align_of::<crate::native::client::game::emj::Player>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::Player, seat) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::Player, hand_tile_count) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::Player, _hand_tiles) == 284);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::Player, can_riichi) == 400);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::emj::RoundState>() == 872);
  assert!(align_of::<crate::native::client::game::emj::RoundState>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::RoundState, _points) == 40);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::RoundState, round_wind) == 60);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::RoundState, dealer) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::RoundState, honba) == 68);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::RoundState, riichi_sticks) == 76);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::RoundState, _is_riichi) == 180);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::RoundState, wall_tiles_remaining) == 232);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::RoundState, dora_indicator_count) == 240);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::RoundState, _dora_indicators) == 244);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::RoundState, start_seat_offset) == 788);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::emj::Table>() == 5144);
  assert!(align_of::<crate::native::client::game::emj::Table>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::Table, _players) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::Table, board) == 4800);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::Table, drawn_tile) == 4944);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::Table, last_discard) == 4972);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::emj::TileInfo>() == 28);
  assert!(align_of::<crate::native::client::game::emj::TileInfo>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::TileInfo, seat) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::TileInfo, tile) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::TileInfo, flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::emj::board_members::DiscardPile>() == 252);
  assert!(align_of::<crate::native::client::game::emj::board_members::DiscardPile>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::board_members::DiscardPile, count) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::board_members::DiscardPile, _tiles) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::emj::board_members::DiscardPile, _flags) == 128);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::ActionTimelineCallback>() == 16);
  assert!(align_of::<crate::native::client::game::event::ActionTimelineCallback>() == 8);
  assert!(crate::native::client::game::event::ActionTimelineCallback::ACTION_TIMELINE_CALLBACK_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::event::ActionTimelineCallback::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::ActionTimelineCallback::HANDLER_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::ActionTimelineCallbackInterface>() == 8);
  assert!(align_of::<crate::native::client::game::event::ActionTimelineCallbackInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::ActionTimelineCallbackInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::AetheryteEventHandler>() == 1056);
  assert!(align_of::<crate::native::client::game::event::AetheryteEventHandler>() == 8);
  assert!(crate::native::client::game::event::AetheryteEventHandler::LUA_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::AetheryteEventHandler::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::BattleLeveDirector>() == 1680);
  assert!(align_of::<crate::native::client::game::event::BattleLeveDirector>() == 8);
  assert!(crate::native::client::game::event::BattleLeveDirector::LEVE_DIRECTOR_OFFSET == 0);
  assert!(crate::native::client::game::event::BattleLeveDirector::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::BattleLeveDirector::_TIME_OFFSET == 1216);
  assert!(crate::native::client::game::event::BattleLeveDirector::_LEVE_DATA_OFFSET == 1232);
  assert!(crate::native::client::game::event::BattleLeveDirector::_TO_DO_SEQUENCE_OFFSET == 1616);
  assert!(crate::native::client::game::event::BattleLeveDirector::RULE_OFFSET == 1624);
  assert!(crate::native::client::game::event::BattleLeveDirector::_OBJECTIVE_IDS_OFFSET == 1628);
  assert!(crate::native::client::game::event::BattleLeveDirector::_HELP_OFFSET == 1634);
  assert!(crate::native::client::game::event::BattleLeveDirector::VARIANT_OFFSET == 1638);
  assert!(crate::native::client::game::event::BattleLeveDirector::RECOMMENDED_LEVEL_OFFSET == 1648);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::CraftEventHandler>() == 1600);
  assert!(align_of::<crate::native::client::game::event::CraftEventHandler>() == 8);
  assert!(crate::native::client::game::event::CraftEventHandler::EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::CraftEventHandler::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::CraftEventHandler::REQUIRED_QUALITY_OFFSET == 440);
  assert!(crate::native::client::game::event::CraftEventHandler::QUEST_OFFSET == 444);
  assert!(crate::native::client::game::event::CraftEventHandler::NUMBER_OFFSET == 448);
  assert!(crate::native::client::game::event::CraftEventHandler::CRAFT_TYPE_OFFSET == 452);
  assert!(crate::native::client::game::event::CraftEventHandler::ITEM_RESULT_OFFSET == 456);
  assert!(crate::native::client::game::event::CraftEventHandler::_INGREDIENT_OFFSET == 460);
  assert!(crate::native::client::game::event::CraftEventHandler::STATUS_REQUIRED_OFFSET == 492);
  assert!(crate::native::client::game::event::CraftEventHandler::ITEM_REQUIRED_OFFSET == 496);
  assert!(crate::native::client::game::event::CraftEventHandler::RECIPE_LEVEL_TABLE_OFFSET == 500);
  assert!(crate::native::client::game::event::CraftEventHandler::MAX_ADJUSTABLE_JOB_LEVEL_OFFSET == 502);
  assert!(crate::native::client::game::event::CraftEventHandler::RECIPE_NOTEBOOK_LIST_OFFSET == 504);
  assert!(crate::native::client::game::event::CraftEventHandler::DISPLAY_PRIORITY_OFFSET == 506);
  assert!(crate::native::client::game::event::CraftEventHandler::DIFFICULTY_FACTOR_OFFSET == 508);
  assert!(crate::native::client::game::event::CraftEventHandler::QUALITY_FACTOR_OFFSET == 510);
  assert!(crate::native::client::game::event::CraftEventHandler::DURABILITY_FACTOR_OFFSET == 512);
  assert!(crate::native::client::game::event::CraftEventHandler::REQUIRED_CRAFTSMANSHIP_OFFSET == 514);
  assert!(crate::native::client::game::event::CraftEventHandler::REQUIRED_CONTROL_OFFSET == 516);
  assert!(crate::native::client::game::event::CraftEventHandler::QUICK_SYNTH_CRAFTSMANSHIP_OFFSET == 518);
  assert!(crate::native::client::game::event::CraftEventHandler::QUICK_SYNTH_CONTROL_OFFSET == 520);
  assert!(crate::native::client::game::event::CraftEventHandler::SECRET_RECIPE_BOOK_OFFSET == 522);
  assert!(crate::native::client::game::event::CraftEventHandler::COLLECTABLE_METADATA_OFFSET == 524);
  assert!(crate::native::client::game::event::CraftEventHandler::PATCH_NUMBER_OFFSET == 526);
  assert!(crate::native::client::game::event::CraftEventHandler::AMOUNT_RESULT_OFFSET == 528);
  assert!(crate::native::client::game::event::CraftEventHandler::_AMOUNT_INGREDIENT_OFFSET == 529);
  assert!(crate::native::client::game::event::CraftEventHandler::MATERIAL_QUALITY_FACTOR_OFFSET == 537);
  assert!(crate::native::client::game::event::CraftEventHandler::COLLECTABLE_METADATA_KEY_OFFSET == 538);
  assert!(crate::native::client::game::event::CraftEventHandler::BIT_FIELD63_OFFSET == 539);
  assert!(crate::native::client::game::event::CraftEventHandler::RECIPE_NAME_OFFSET == 704);
  assert!(crate::native::client::game::event::CraftEventHandler::QUALITY_OFFSET == 808);
  assert!(crate::native::client::game::event::CraftEventHandler::SUGGESTED_CRAFTSMANSHIP_OFFSET == 812);
  assert!(crate::native::client::game::event::CraftEventHandler::DIFFICULTY_OFFSET == 814);
  assert!(crate::native::client::game::event::CraftEventHandler::DURABILITY_OFFSET == 816);
  assert!(crate::native::client::game::event::CraftEventHandler::CONDITIONS_FLAG_OFFSET == 818);
  assert!(crate::native::client::game::event::CraftEventHandler::CLASS_JOB_LEVEL_OFFSET == 820);
  assert!(crate::native::client::game::event::CraftEventHandler::STARS_OFFSET == 821);
  assert!(crate::native::client::game::event::CraftEventHandler::PROGRESS_DIVIDER_OFFSET == 822);
  assert!(crate::native::client::game::event::CraftEventHandler::QUALITY_DIVIDER_OFFSET == 823);
  assert!(crate::native::client::game::event::CraftEventHandler::PROGRESS_MODIFIER_OFFSET == 824);
  assert!(crate::native::client::game::event::CraftEventHandler::QUALITY_MODIFIER_OFFSET == 825);
  assert!(crate::native::client::game::event::CraftEventHandler::RECIPE_SHEET1_OFFSET == 928);
  assert!(crate::native::client::game::event::CraftEventHandler::RECIPE_SHEET2_OFFSET == 944);
  assert!(crate::native::client::game::event::CraftEventHandler::RECIPE_SHEET3_OFFSET == 960);
  assert!(crate::native::client::game::event::CraftEventHandler::ITEM_SHEET_OFFSET == 968);
  assert!(crate::native::client::game::event::CraftEventHandler::DATA_SOURCE_OFFSET == 1032);
  assert!(crate::native::client::game::event::CraftEventHandler::STATE_FLAGS_OFFSET == 1036);
  assert!(crate::native::client::game::event::CraftEventHandler::RECIPE_ID_OFFSET == 1044);
  assert!(crate::native::client::game::event::CraftEventHandler::STEP_NUMBER_OFFSET == 1046);
  assert!(crate::native::client::game::event::CraftEventHandler::CONDITION_OFFSET == 1063);
  assert!(crate::native::client::game::event::CraftEventHandler::CRAFT_FLAGS_OFFSET == 1064);
  assert!(crate::native::client::game::event::CraftEventHandler::_WKS_CLASS_LEVELS_OFFSET == 1066);
  assert!(crate::native::client::game::event::CraftEventHandler::_WKS_CLASS_JOBS_OFFSET == 1070);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::CraftLeveClientEventHandler>() == 1256);
  assert!(align_of::<crate::native::client::game::event::CraftLeveClientEventHandler>() == 8);
  assert!(crate::native::client::game::event::CraftLeveClientEventHandler::LUA_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::CraftLeveClientEventHandler::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::CustomTalkEventHandler>() == 1128);
  assert!(align_of::<crate::native::client::game::event::CustomTalkEventHandler>() == 8);
  assert!(crate::native::client::game::event::CustomTalkEventHandler::LUA_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::CustomTalkEventHandler::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::CustomTalkResidentEventHandler>() == 1128);
  assert!(align_of::<crate::native::client::game::event::CustomTalkResidentEventHandler>() == 8);
  assert!(crate::native::client::game::event::CustomTalkResidentEventHandler::LUA_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::CustomTalkResidentEventHandler::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::DailyQuestMap>() == 16);
  assert!(align_of::<crate::native::client::game::event::DailyQuestMap>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::DailyQuestMap, entries) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::Director>() == 1120);
  assert!(align_of::<crate::native::client::game::event::Director>() == 8);
  assert!(crate::native::client::game::event::Director::LUA_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::Director::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::Director::EVENT_HANDLER_INFO_OFFSET == 728);
  assert!(crate::native::client::game::event::Director::CONTENT_ID_OFFSET == 736);
  assert!(crate::native::client::game::event::Director::CONTENT_FLAGS_OFFSET == 740);
  assert!(crate::native::client::game::event::Director::SEQUENCE_OFFSET == 744);
  assert!(crate::native::client::game::event::Director::UNK2E9_OFFSET == 745);
  assert!(crate::native::client::game::event::Director::_UNION_DATA_OFFSET == 746);
  assert!(crate::native::client::game::event::Director::TITLE_OFFSET == 760);
  assert!(crate::native::client::game::event::Director::OBJECTIVE_OFFSET == 864);
  assert!(crate::native::client::game::event::Director::RELIEF_TEXT_OFFSET == 968);
  assert!(crate::native::client::game::event::Director::DIRECTOR_START_TIMESTAMP_OFFSET == 1072);
  assert!(crate::native::client::game::event::Director::DIRECTOR_END_TIMESTAMP_OFFSET == 1080);
  assert!(crate::native::client::game::event::Director::DIRECTOR_TODOS_OFFSET == 1088);
  assert!(crate::native::client::game::event::Director::EVENT_ITEM_ID_OFFSET == 1112);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::DirectorModule>() == 160);
  assert!(align_of::<crate::native::client::game::event::DirectorModule>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::DirectorModule, module_base) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::event::DirectorModule, director_list) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::event::DirectorModule, director_factories) == 88);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::DirectorModule,
      active_content_director
    ) == 152
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::DirectorTodo>() == 352);
  assert!(align_of::<crate::native::client::game::event::DirectorTodo>() == 8);
  assert!(crate::native::client::game::event::DirectorTodo::ENABLED_OFFSET == 0);
  assert!(crate::native::client::game::event::DirectorTodo::TYPE__OFFSET == 4);
  assert!(crate::native::client::game::event::DirectorTodo::TEXT_OFFSET == 8);
  assert!(crate::native::client::game::event::DirectorTodo::COMPLETE_OFFSET == 112);
  assert!(crate::native::client::game::event::DirectorTodo::CHECK_ON_COMPLETION_OFFSET == 113);
  assert!(crate::native::client::game::event::DirectorTodo::CURRENT_COUNT_OFFSET == 120);
  assert!(crate::native::client::game::event::DirectorTodo::CURRENT_PERCENTAGE_OFFSET == 120);
  assert!(crate::native::client::game::event::DirectorTodo::ICON_ID_OFFSET == 120);
  assert!(crate::native::client::game::event::DirectorTodo::JOIN_BUTTON_TYPE_OFFSET == 120);
  assert!(crate::native::client::game::event::DirectorTodo::START_TIMESTAMP_OFFSET == 120);
  assert!(crate::native::client::game::event::DirectorTodo::BAR_COLOR_OFFSET == 124);
  assert!(crate::native::client::game::event::DirectorTodo::NEEDED_COUNT_OFFSET == 124);
  assert!(crate::native::client::game::event::DirectorTodo::NEEDED_PERCENTAGE_OFFSET == 124);
  assert!(crate::native::client::game::event::DirectorTodo::END_TIMESTAMP_OFFSET == 128);
  assert!(crate::native::client::game::event::DirectorTodo::DURATION_OFFSET == 136);
  assert!(crate::native::client::game::event::DirectorTodo::MAP_ROW_ID_OFFSET == 136);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventFramework>() == 18432);
  assert!(align_of::<crate::native::client::game::event::EventFramework>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, event_handler_module) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, director_module) == 192);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, lua_actor_module) == 352);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, event_scene_module) == 432);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, load_state) == 16152);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, lua_state) == 16160);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, lua_thread) == 16168);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, event_state1) == 16256);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, event_state2) == 16352);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, scene_game_object_id) == 16400);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, scene) == 16408);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, scene_flags) == 16416);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, scene_data) == 16424);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventFramework,
      queued_format_string_callbacks
    ) == 17512
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventFramework,
      queued_action_timeline_callbacks
    ) == 17528
  );
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, daily_quests) == 17880);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, daily_select_title) == 17896);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventFramework,
      daily_select_sub_title
    ) == 18000
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventFramework,
      daily_select_allowance
    ) == 18104
  );
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventFramework, _festivals) == 18282);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventGPoseController>() == 13712);
  assert!(align_of::<crate::native::client::game::event::EventGPoseController>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventHandler>() == 440);
  assert!(align_of::<crate::native::client::game::event::EventHandler>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, event_objects) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, event_scene_module) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, info) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, icon_id) == 92);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, event_type) == 100);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, event_param) == 104);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, event_unk20) == 108);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, event_game_object) == 112);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, scene) == 120);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, scene_game_object) == 128);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, scene_flags) == 136);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, lua_status) == 148);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandler,
      unk_excel_sheet_waiter1
    ) == 152
  );
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, unk_excel_sheet1) == 160);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandler,
      unk_excel_sheet_waiter2
    ) == 168
  );
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, unk_excel_sheet2) == 176);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandler,
      custom_define_sheet_waiter
    ) == 184
  );
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, custom_define_sheet) == 192);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandler,
      custom_define_sheet_name
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandler,
      custom_define_sheet_row_count
    ) == 328
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandler,
      unk_excel_sheet_waiter4
    ) == 344
  );
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandler, unk_excel_sheet4) == 352);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventHandlerInfo>() == 56);
  assert!(align_of::<crate::native::client::game::event::EventHandlerInfo>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandlerInfo, event_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandlerInfo, flags) == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandlerInfo,
      format_string_callback
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandlerInfo,
      action_timeline_callback
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandlerInfo,
      listen_item_callback
    ) == 40
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventHandlerModule>() == 192);
  assert!(align_of::<crate::native::client::game::event::EventHandlerModule>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventHandlerModule, module_base) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandlerModule,
      event_handler_map
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandlerModule,
      event_handler_factories
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandlerModule,
      craft_event_handler
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandlerModule,
      craft_leve_client_event_handler
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandlerModule,
      fishing_event_handler
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandlerModule,
      exit_range_event_handler
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandlerModule,
      triple_triad_event_handler
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandlerModule,
      group_pose_event_handler
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventHandlerModule,
      idle_camera_event_handler
    ) == 144
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventHandlerSelector>() == 1064);
  assert!(align_of::<crate::native::client::game::event::EventHandlerSelector>() == 8);
  assert!(crate::native::client::game::event::EventHandlerSelector::ATK_EVENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::event::EventHandlerSelector::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::EventHandlerSelector::TARGET_OFFSET == 16);
  assert!(crate::native::client::game::event::EventHandlerSelector::_OPTIONS_OFFSET == 24);
  assert!(crate::native::client::game::event::EventHandlerSelector::OPTIONS_COUNT_OFFSET == 1048);
  assert!(crate::native::client::game::event::EventHandlerSelector::ADDON_ID_OFFSET == 1052);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventId>() == 4);
  assert!(align_of::<crate::native::client::game::event::EventId>() == 4);
  assert!(crate::native::client::game::event::EventId::ENTRY_ID_OFFSET == 0);
  assert!(crate::native::client::game::event::EventId::ID_OFFSET == 0);
  assert!(crate::native::client::game::event::EventId::CONTENT_ID_OFFSET == 2);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventIdleCamController>() == 56);
  assert!(align_of::<crate::native::client::game::event::EventIdleCamController>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventIdleCamController, object_index) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventIdleCamController,
      current_target_object_id
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventIdleCamController,
      locked_target_object_id
    ) == 16
  );
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventIdleCamController, unk18) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventIdleCamController, unk20) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventIdleCamController, emote_id) == 36);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventIdleCamController,
      emote_countdown
    ) == 40
  );
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventIdleCamController, flags) == 52);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventSceneModule>() == 15584);
  assert!(align_of::<crate::native::client::game::event::EventSceneModule>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventSceneModule,
      event_scene_module_usual_impl
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventSceneModule,
      event_scene_module_impl_base
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventSceneModule,
      event_scene_module_impl
    ) == 56
  );
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventSceneModule, task_manager) == 152);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventSceneModule,
      event_g_pose_controller
    ) == 512
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventSceneModule,
      event_idle_cam_controller
    ) == 14224
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventSceneModuleImplBase>() == 16);
  assert!(align_of::<crate::native::client::game::event::EventSceneModuleImplBase>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventSceneModuleImplBase,
      event_scene_module
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventSceneModuleTaskManager>() == 56);
  assert!(align_of::<crate::native::client::game::event::EventSceneModuleTaskManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventSceneModuleTaskManager, tasks) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventSceneModuleTaskManager,
      group_pose_tasks
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventSceneModuleUsualImpl>() == 16);
  assert!(align_of::<crate::native::client::game::event::EventSceneModuleUsualImpl>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::EventSceneModuleUsualImpl,
      event_scene_module_impl_base
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventSceneTaskInterface>() == 16);
  assert!(align_of::<crate::native::client::game::event::EventSceneTaskInterface>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventSceneTaskInterface, type_) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventSceneTaskInterface, flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::EventState>() == 48);
  assert!(align_of::<crate::native::client::game::event::EventState>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventState, event_id) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventState, object_id) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventState, current_event) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventState, current_event_param) == 28);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventState, unk20) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventState, occupied_condition_id) == 36);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventState, unk28) == 40);
  assert!(core::mem::offset_of!(crate::native::client::game::event::EventState, flags) == 44);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::ExitRangeEventHandler>() == 736);
  assert!(align_of::<crate::native::client::game::event::ExitRangeEventHandler>() == 8);
  assert!(crate::native::client::game::event::ExitRangeEventHandler::LUA_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::ExitRangeEventHandler::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::FishingEventHandler>() == 560);
  assert!(align_of::<crate::native::client::game::event::FishingEventHandler>() == 8);
  assert!(crate::native::client::game::event::FishingEventHandler::EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::FishingEventHandler::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::FishingEventHandler::ATK_EVENT_INTERFACE_OFFSET == 440);
  assert!(crate::native::client::game::event::FishingEventHandler::UNK220_OFFSET == 448);
  assert!(crate::native::client::game::event::FishingEventHandler::STATE_OFFSET == 456);
  assert!(crate::native::client::game::event::FishingEventHandler::UNK22C_OFFSET == 460);
  assert!(crate::native::client::game::event::FishingEventHandler::CAN_FISH_OFFSET == 464);
  assert!(crate::native::client::game::event::FishingEventHandler::CAN_MOOCH_PREVIOUS_CATCH_OFFSET == 465);
  assert!(crate::native::client::game::event::FishingEventHandler::CAN_MOOCH2_PREVIOUS_CATCH_OFFSET == 466);
  assert!(crate::native::client::game::event::FishingEventHandler::CAN_RELEASE_PREVIOUS_CATCH_OFFSET == 467);
  assert!(crate::native::client::game::event::FishingEventHandler::CHANGING_POSITION_OFFSET == 468);
  assert!(crate::native::client::game::event::FishingEventHandler::CAN_IDENTICAL_CAST_PREVIOUS_CATCH_OFFSET == 469);
  assert!(crate::native::client::game::event::FishingEventHandler::CAN_SURFACE_SLAP_PREVIOUS_CATCH_OFFSET == 470);
  assert!(crate::native::client::game::event::FishingEventHandler::UNK237_OFFSET == 471);
  assert!(crate::native::client::game::event::FishingEventHandler::CURRENT_CAST_BAIT_FLAGS_OFFSET == 472);
  assert!(crate::native::client::game::event::FishingEventHandler::CURRENT_SELECTED_SWIM_BAIT_OFFSET == 476);
  assert!(crate::native::client::game::event::FishingEventHandler::_SWIM_BAIT_ITEM_IDS_OFFSET == 480);
  assert!(crate::native::client::game::event::FishingEventHandler::UNK24C_OFFSET == 492);
  assert!(crate::native::client::game::event::FishingEventHandler::MOOCH_OPPORTUNITY_EXPIRATION_TIME_OFFSET == 496);
  assert!(crate::native::client::game::event::FishingEventHandler::CATCH_ACTION_EXPIRATION_TIME_OFFSET == 504);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::FormatStringCallback>() == 16);
  assert!(align_of::<crate::native::client::game::event::FormatStringCallback>() == 8);
  assert!(crate::native::client::game::event::FormatStringCallback::FORMAT_STRING_CALLBACK_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::event::FormatStringCallback::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::FormatStringCallback::HANDLER_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::FormatStringCallbackInterface>() == 8);
  assert!(align_of::<crate::native::client::game::event::FormatStringCallbackInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::FormatStringCallbackInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::GatheringEventHandler>() == 1064);
  assert!(align_of::<crate::native::client::game::event::GatheringEventHandler>() == 8);
  assert!(crate::native::client::game::event::GatheringEventHandler::EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::GatheringEventHandler::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::GatheringEventHandler::ICON_OFFSET == 712);
  assert!(crate::native::client::game::event::GatheringEventHandler::ROW_ID_OFFSET == 744);
  assert!(crate::native::client::game::event::GatheringEventHandler::BASE_ROW_ID_OFFSET == 748);
  assert!(crate::native::client::game::event::GatheringEventHandler::GATHERING_POINT_BONUS0_OFFSET == 752);
  assert!(crate::native::client::game::event::GatheringEventHandler::GATHERING_POINT_BONUS1_OFFSET == 754);
  assert!(crate::native::client::game::event::GatheringEventHandler::GATHERING_TYPE_OFFSET == 774);
  assert!(crate::native::client::game::event::GatheringEventHandler::TYPE__OFFSET == 775);
  assert!(crate::native::client::game::event::GatheringEventHandler::UNKNOWN0_OFFSET == 776);
  assert!(crate::native::client::game::event::GatheringEventHandler::GATHERING_LEVEL_OFFSET == 777);
  assert!(crate::native::client::game::event::GatheringEventHandler::REMAINING_COUNT_OFFSET == 778);
  assert!(crate::native::client::game::event::GatheringEventHandler::COUNT_OFFSET == 779);
  assert!(crate::native::client::game::event::GatheringEventHandler::GATHERING_SUB_CATEGORY_OFFSET == 782);
  assert!(crate::native::client::game::event::GatheringEventHandler::FLAGS_OFFSET == 784);
  assert!(crate::native::client::game::event::GatheringEventHandler::UNKNOWN1_OFFSET == 785);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::GatheringPointEventHandler>() == 1096);
  assert!(align_of::<crate::native::client::game::event::GatheringPointEventHandler>() == 8);
  assert!(crate::native::client::game::event::GatheringPointEventHandler::GATHERING_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::GatheringPointEventHandler::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::GatheringPointEventHandler::QUICK_GATHERING_ENABLED_OFFSET == 1093);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler>() == 1416);
  assert!(align_of::<crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler>() == 8);
  assert!(
    crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::GOLD_SAUCER_EVENT_HANDLER_OFFSET == 0
  );
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::ATK_EVENT_INTERFACE_OFFSET == 456);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::UNK1D0_OFFSET == 464);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::EVENT_CONTEXT_OFFSET == 472);
  assert!(
    crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::_EVENT_SCENE_TASK_I_DS_OFFSET == 744
  );
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::DIRECTOR_TODOS_OFFSET == 760);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::STATE_OFFSET == 784);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::UI_STATE_OFFSET == 788);
  assert!(
    crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::START_ACTION_TIMELINE_ID_OFFSET == 792
  );
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::_RESULT_PRESENTATIONS_OFFSET == 796);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::EXCEL_SHEET_WAITER_OFFSET == 832);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::NAME_OFFSET == 928);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::CURRENT_DESCRIPTION_OFFSET == 1032);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::PAYOUT_EXPLANATION_OFFSET == 1040);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::DESCRIPTION_OFFSET == 1144);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::TOTAL_PAYOUT_TEXT_OFFSET == 1248);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::TIMEOUT_SECONDS_OFFSET == 1352);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::TIME_LIMIT_OFFSET == 1356);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::END_TIMESTAMP_OFFSET == 1360);
  assert!(
    crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::PAUSED_TIME_REMAINING_OFFSET == 1364
  );
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::BALLOON_MESSAGE_ID_OFFSET == 1368);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::FAIL_IMAGE_ID_OFFSET == 1372);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::CURRENT_PAYOUT_OFFSET == 1376);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::POTENTIAL_PAYOUT_OFFSET == 1380);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::LOG_MESSAGE_ID_OFFSET == 1384);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::PROGRESS_OFFSET == 1388);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::ENTRY_FEE_OFFSET == 1390);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::HAS_MULTIPLE_ROUNDS_OFFSET == 1392);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::MACHINE_TYPE_OFFSET == 1393);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::PLAYER_OFFSET_X_OFFSET == 1394);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::PLAYER_OFFSET_Y_OFFSET == 1395);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::PLAYER_OFFSET_Z_OFFSET == 1396);
  assert!(
    crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::RESULT_UPDATE_DELAY_TENTHS_OFFSET == 1397
  );
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::BALLOON_OFFSET_X_OFFSET == 1398);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::BALLOON_OFFSET_Y_OFFSET == 1399);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::BALLOON_OFFSET_Z_OFFSET == 1400);
  assert!(
    crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::ROUND_TRANSITION_DELAY_TENTHS_OFFSET ==
      1401
  );
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::MAX_PROGRESS_OFFSET == 1402);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::ROUNDS_PLAYED_OFFSET == 1403);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::ROUND_COUNT_OFFSET == 1404);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::CURRENT_ROUND_OFFSET == 1405);
  assert!(crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler::FLAGS_OFFSET == 1408);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::GoldSaucerDirector>() == 1568);
  assert!(align_of::<crate::native::client::game::event::GoldSaucerDirector>() == 8);
  assert!(crate::native::client::game::event::GoldSaucerDirector::DIRECTOR_OFFSET == 0);
  assert!(crate::native::client::game::event::GoldSaucerDirector::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::GoldSaucerEventHandler>() == 456);
  assert!(align_of::<crate::native::client::game::event::GoldSaucerEventHandler>() == 8);
  assert!(crate::native::client::game::event::GoldSaucerEventHandler::EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::GoldSaucerEventHandler::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::GoldSaucerEventHandler::CONTEXT_OFFSET == 440);
  assert!(crate::native::client::game::event::GoldSaucerEventHandler::CONTEXT_SCENE_OFFSET == 448);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::GroupPoseEventHandler>() == 1128);
  assert!(align_of::<crate::native::client::game::event::GroupPoseEventHandler>() == 8);
  assert!(crate::native::client::game::event::GroupPoseEventHandler::CUSTOM_TALK_RESIDENT_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::GroupPoseEventHandler::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::GuildleveAssignmentEventHandler>() == 1896);
  assert!(align_of::<crate::native::client::game::event::GuildleveAssignmentEventHandler>() == 8);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::LUA_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::TYPE__OFFSET == 728);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::CURRENT_LEVE_TYPE_OFFSET == 832);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::_CATEGORY_SELECTION_OFFSET == 836);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::_LIST_LEVE_ID_OFFSET == 860);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::TYPE_STRING_OFFSET_OFFSET == 872);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::ASSIGNMENT_TALK_OFFSET == 876);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::QUEST0_OFFSET == 880);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::QUEST1_OFFSET == 884);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::UNKNOWN0_OFFSET == 888);
  assert!(
    crate::native::client::game::event::GuildleveAssignmentEventHandler::REQUIRED_GRAND_COMPANY_RANK_OFFSET == 889
  );
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::PACKED_BOOL12_OFFSET == 890);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::ASSIGNMENT_TALK_ROW_OFFSET == 896);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::EVENT_ICON_TYPE_ROW_OFFSET == 904);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::SELECTED_CRAFT_LEVE_ROW_OFFSET == 912);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::UNK398_OFFSET == 920);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::_REWARD_ITEMS_OFFSET == 928);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::UNK6A0_OFFSET == 1696);
  assert!(
    crate::native::client::game::event::GuildleveAssignmentEventHandler::SELECTED_GATHERING_LEVE_ROW_OFFSET == 1704
  );
  assert!(
    crate::native::client::game::event::GuildleveAssignmentEventHandler::SELECTED_GATHERING_LEVE_ID_OFFSET == 1712
  );
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::SELECTED_LEVE_ID_OFFSET == 1714);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::UNK6B4_OFFSET == 1716);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::SELECTED_LEVE_ENTRY_OFFSET == 1720);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::ASSIGNMENT_LISTS_OFFSET == 1728);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::PENDING_LEVE_IDS_OFFSET == 1768);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::PENDING_LEVE_CURSOR_OFFSET == 1792);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::PENDING_SHEET_OFFSET == 1800);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::SHEET_WAITER_OFFSET == 1808);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::REWARD_LEVE_IDS_OFFSET == 1816);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::REWARD_ITEM_MAP_OFFSET == 1840);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::DIFFICULTY_LABELS_OFFSET == 1856);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::UNK758_OFFSET == 1880);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::UNK75C_OFFSET == 1884);
  assert!(crate::native::client::game::event::GuildleveAssignmentEventHandler::UNK75D_OFFSET == 1885);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::HwdDevEventHandler>() == 712);
  assert!(align_of::<crate::native::client::game::event::HwdDevEventHandler>() == 8);
  assert!(crate::native::client::game::event::HwdDevEventHandler::EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::HwdDevEventHandler::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::HwdDevEventHandler::DEVELOPMENT_LEVEL_OFFSET == 440);
  assert!(crate::native::client::game::event::HwdDevEventHandler::NEXT_TIMESTAMP_OFFSET == 448);
  assert!(crate::native::client::game::event::HwdDevEventHandler::IS_IN_PROGRESS_OFFSET == 452);
  assert!(crate::native::client::game::event::HwdDevEventHandler::IS_COMPLETE_OFFSET == 453);
  assert!(crate::native::client::game::event::HwdDevEventHandler::OBJECTIVES_OFFSET == 456);
  assert!(crate::native::client::game::event::HwdDevEventHandler::TO_DO_DESCRIPTION2_OFFSET == 488);
  assert!(crate::native::client::game::event::HwdDevEventHandler::TO_DO_DESCRIPTION_OFFSET == 592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::IdleCameraEventHandler>() == 1128);
  assert!(align_of::<crate::native::client::game::event::IdleCameraEventHandler>() == 8);
  assert!(crate::native::client::game::event::IdleCameraEventHandler::CUSTOM_TALK_RESIDENT_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::IdleCameraEventHandler::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LeveDirector>() == 1200);
  assert!(align_of::<crate::native::client::game::event::LeveDirector>() == 8);
  assert!(crate::native::client::game::event::LeveDirector::DIRECTOR_OFFSET == 0);
  assert!(crate::native::client::game::event::LeveDirector::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::LeveDirector::LEVE_ID_OFFSET == 1120);
  assert!(crate::native::client::game::event::LeveDirector::ICON_VFX_OFFSET == 1124);
  assert!(crate::native::client::game::event::LeveDirector::ICON_VFX_FRAME_OFFSET == 1128);
  assert!(crate::native::client::game::event::LeveDirector::ICON_CITY_STATE_OFFSET == 1132);
  assert!(crate::native::client::game::event::LeveDirector::CLASS_JOB_LEVEL_OFFSET == 1136);
  assert!(crate::native::client::game::event::LeveDirector::MAX_DIFFICULTY_OFFSET == 1144);
  assert!(crate::native::client::game::event::LeveDirector::LEVE_VFX_ID_OFFSET == 1148);
  assert!(crate::native::client::game::event::LeveDirector::LEVE_VFX_FRAME_ID_OFFSET == 1152);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::ListenItemCallback>() == 16);
  assert!(align_of::<crate::native::client::game::event::ListenItemCallback>() == 8);
  assert!(crate::native::client::game::event::ListenItemCallback::LISTEN_ITEM_CALLBACK_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::event::ListenItemCallback::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::ListenItemCallback::HANDLER_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::ListenItemCallbackInterface>() == 8);
  assert!(align_of::<crate::native::client::game::event::ListenItemCallbackInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::ListenItemCallbackInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaActor>() == 128);
  assert!(align_of::<crate::native::client::game::event::LuaActor>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaActor, object) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaActor, lua_string) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaActor, lua_state) == 120);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaActorModule>() == 80);
  assert!(align_of::<crate::native::client::game::event::LuaActorModule>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaActorModule, module_base) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaActorModule, actor_map) == 64);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaAetheryte>() == 136);
  assert!(align_of::<crate::native::client::game::event::LuaAetheryte>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaAetheryte, lua_actor) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaBattleNpc>() == 136);
  assert!(align_of::<crate::native::client::game::event::LuaBattleNpc>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaBattleNpc, lua_npc) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaCharacter>() == 136);
  assert!(align_of::<crate::native::client::game::event::LuaCharacter>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaCharacter, lua_actor) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaCompanion>() == 144);
  assert!(align_of::<crate::native::client::game::event::LuaCompanion>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaCompanion, lua_actor) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaEventHandler>() == 728);
  assert!(align_of::<crate::native::client::game::event::LuaEventHandler>() == 8);
  assert!(crate::native::client::game::event::LuaEventHandler::EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::LuaEventHandler::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::LuaEventHandler::LUA_STATE_OFFSET == 440);
  assert!(crate::native::client::game::event::LuaEventHandler::LUA_SCRIPT_LOADER_OFFSET == 448);
  assert!(crate::native::client::game::event::LuaEventHandler::LUA_CLASS_OFFSET == 488);
  assert!(crate::native::client::game::event::LuaEventHandler::LUA_KEY_OFFSET == 592);
  assert!(crate::native::client::game::event::LuaEventHandler::LUA_TEXTS_OFFSET == 696);
  assert!(crate::native::client::game::event::LuaEventHandler::LUA_THREAD_OFFSET == 712);
  assert!(crate::native::client::game::event::LuaEventHandler::LUA_SCRIPT_VERSION_OFFSET == 720);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaEventHandlerLuaText>() == 208);
  assert!(align_of::<crate::native::client::game::event::LuaEventHandlerLuaText>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaEventHandlerLuaText, key) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaEventHandlerLuaText, value) == 104);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaEventNpc>() == 136);
  assert!(align_of::<crate::native::client::game::event::LuaEventNpc>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaEventNpc, lua_npc) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaEventObject>() == 136);
  assert!(align_of::<crate::native::client::game::event::LuaEventObject>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaEventObject, lua_actor) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaHousingEventObject>() == 136);
  assert!(align_of::<crate::native::client::game::event::LuaHousingEventObject>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaHousingEventObject, lua_actor) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaNpc>() == 136);
  assert!(align_of::<crate::native::client::game::event::LuaNpc>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaNpc, lua_character) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaPc>() == 136);
  assert!(align_of::<crate::native::client::game::event::LuaPc>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaPc, lua_character) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaRetainer>() == 144);
  assert!(align_of::<crate::native::client::game::event::LuaRetainer>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::LuaRetainer, lua_character) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::LuaScriptLoader_223100ee>() == 8);
  assert!(align_of::<crate::native::client::game::event::LuaScriptLoader_223100ee>() == 8);
  assert!(crate::native::client::game::event::LuaScriptLoader_223100ee::RESOURCE_EVENT_LISTENER_OFFSET == 0);
  assert!(crate::native::client::game::event::LuaScriptLoader_223100ee::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler
    >() ==
      40
  );
  assert!(
    align_of::<
      crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler,
      loader
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler,
      lua_state
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler,
      parent
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler,
      handles
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_modulebase>(
    ) == 40
  );
  assert!(
    align_of::<
      crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_modulebase
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_modulebase,
      loader
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_modulebase,
      lua_state
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_modulebase,
      parent
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_modulebase,
      handles
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::MassivePcContentTodo>() == 360);
  assert!(align_of::<crate::native::client::game::event::MassivePcContentTodo>() == 8);
  assert!(crate::native::client::game::event::MassivePcContentTodo::ENABLED_OFFSET == 0);
  assert!(crate::native::client::game::event::MassivePcContentTodo::TYPE__OFFSET == 4);
  assert!(crate::native::client::game::event::MassivePcContentTodo::TEXT_OFFSET == 8);
  assert!(crate::native::client::game::event::MassivePcContentTodo::COMPLETE_OFFSET == 112);
  assert!(crate::native::client::game::event::MassivePcContentTodo::CHECK_ON_COMPLETION_OFFSET == 113);
  assert!(crate::native::client::game::event::MassivePcContentTodo::CURRENT_COUNT_OFFSET == 120);
  assert!(crate::native::client::game::event::MassivePcContentTodo::CURRENT_PERCENTAGE_OFFSET == 120);
  assert!(crate::native::client::game::event::MassivePcContentTodo::ICON_ID_OFFSET == 120);
  assert!(crate::native::client::game::event::MassivePcContentTodo::JOIN_BUTTON_TYPE_OFFSET == 120);
  assert!(crate::native::client::game::event::MassivePcContentTodo::START_TIMESTAMP_OFFSET == 120);
  assert!(crate::native::client::game::event::MassivePcContentTodo::BAR_COLOR_OFFSET == 124);
  assert!(crate::native::client::game::event::MassivePcContentTodo::NEEDED_COUNT_OFFSET == 124);
  assert!(crate::native::client::game::event::MassivePcContentTodo::NEEDED_PERCENTAGE_OFFSET == 124);
  assert!(crate::native::client::game::event::MassivePcContentTodo::END_TIMESTAMP_OFFSET == 128);
  assert!(crate::native::client::game::event::MassivePcContentTodo::DURATION_OFFSET == 136);
  assert!(crate::native::client::game::event::MassivePcContentTodo::UNK160_OFFSET == 352);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::ModuleBase>() == 64);
  assert!(align_of::<crate::native::client::game::event::ModuleBase>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::ModuleBase, lua_state) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::event::ModuleBase, lua_script_loader) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::NpcRepairCallback>() == 48);
  assert!(align_of::<crate::native::client::game::event::NpcRepairCallback>() == 8);
  assert!(crate::native::client::game::event::NpcRepairCallback::ATK_EVENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::event::NpcRepairCallback::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::NpcRepairCallback::EVENT_HANDLER_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::PlayCutSceneTask>() == 144);
  assert!(align_of::<crate::native::client::game::event::PlayCutSceneTask>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::PlayCutSceneTask,
      event_scene_task_interface
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::game::event::PlayCutSceneTask, cutscene_path) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::event::PlayCutSceneTask, cutscene_id) == 120);
  assert!(core::mem::offset_of!(crate::native::client::game::event::PlayCutSceneTask, _cutscene_args) == 124);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::PlayCutSceneTask,
      is_cut_scene_controller_created
    ) == 140
  );
  assert!(core::mem::offset_of!(crate::native::client::game::event::PlayCutSceneTask, has_playback_begun) == 141);
  assert!(core::mem::offset_of!(crate::native::client::game::event::PlayCutSceneTask, unk8f) == 143);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::PlayStaffRollTask>() == 32);
  assert!(align_of::<crate::native::client::game::event::PlayStaffRollTask>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::event::PlayStaffRollTask,
      event_scene_task_interface
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::game::event::PlayStaffRollTask, staff_roll_type) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::event::PlayStaffRollTask, mode) == 20);
  assert!(core::mem::offset_of!(crate::native::client::game::event::PlayStaffRollTask, staff_roll_flags) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::event::PlayStaffRollTask, start_wait_time) == 28);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::QuestEventHandler>() == 1480);
  assert!(align_of::<crate::native::client::game::event::QuestEventHandler>() == 8);
  assert!(crate::native::client::game::event::QuestEventHandler::LUA_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::QuestEventHandler::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::QuestEventHandler::SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET == 728);
  assert!(crate::native::client::game::event::QuestEventHandler::QUEST_ID_OFFSET == 736);
  assert!(crate::native::client::game::event::QuestEventHandler::TITLE_OFFSET == 744);
  assert!(crate::native::client::game::event::QuestEventHandler::SCRIPT_ID_OFFSET == 848);
  assert!(crate::native::client::game::event::QuestEventHandler::SCRIPT_PATH_OFFSET == 952);
  assert!(crate::native::client::game::event::QuestEventHandler::PREVIOUS_QUEST_JOIN_OFFSET == 1056);
  assert!(crate::native::client::game::event::QuestEventHandler::_PREVIOUS_QUESTS_OFFSET == 1058);
  assert!(crate::native::client::game::event::QuestEventHandler::QUEST_LOCK_JOIN_OFFSET == 1065);
  assert!(crate::native::client::game::event::QuestEventHandler::_QUEST_LOCKS_OFFSET == 1066);
  assert!(crate::native::client::game::event::QuestEventHandler::INSTANCE_CONTENT_JOIN_OFFSET == 1124);
  assert!(crate::native::client::game::event::QuestEventHandler::_INSTANCE_CONTENTS_OFFSET == 1128);
  assert!(crate::native::client::game::event::QuestEventHandler::FESTIVAL_OFFSET == 1140);
  assert!(crate::native::client::game::event::QuestEventHandler::FESTIVAL_BEGIN_OFFSET == 1142);
  assert!(crate::native::client::game::event::QuestEventHandler::FESTIVAL_END_OFFSET == 1144);
  assert!(crate::native::client::game::event::QuestEventHandler::REPEAT_INTERVAL_TYPE_OFFSET == 1146);
  assert!(crate::native::client::game::event::QuestEventHandler::QUEST_REPEAT_FLAG_OFFSET == 1147);
  assert!(crate::native::client::game::event::QuestEventHandler::BELL_START_OFFSET == 1148);
  assert!(crate::native::client::game::event::QuestEventHandler::BELL_END_OFFSET == 1150);
  assert!(crate::native::client::game::event::QuestEventHandler::BEAST_TRIBE_ID_OFFSET == 1152);
  assert!(crate::native::client::game::event::QuestEventHandler::BEAST_TRIBE_RANK_OFFSET == 1153);
  assert!(crate::native::client::game::event::QuestEventHandler::BEAST_REPUTATION_VALUE_OFFSET == 1154);
  assert!(crate::native::client::game::event::QuestEventHandler::MOUNT_REQUIRED_OFFSET == 1156);
  assert!(crate::native::client::game::event::QuestEventHandler::SATISFACTION_NPC_OFFSET == 1158);
  assert!(crate::native::client::game::event::QuestEventHandler::SATISFACTION_LEVEL_OFFSET == 1159);
  assert!(crate::native::client::game::event::QuestEventHandler::ISSUER_START_OFFSET == 1160);
  assert!(crate::native::client::game::event::QuestEventHandler::TARGET_END_OFFSET == 1164);
  assert!(crate::native::client::game::event::QuestEventHandler::JOURNAL_GENRE_OFFSET == 1168);
  assert!(crate::native::client::game::event::QuestEventHandler::ICON_SPECIAL_OFFSET == 1172);
  assert!(crate::native::client::game::event::QuestEventHandler::DAILY_QUEST_POOL_OFFSET == 1176);
  assert!(crate::native::client::game::event::QuestEventHandler::_CUSTOM_TODO_VALUES_OFFSET == 1458);
  assert!(crate::native::client::game::event::QuestEventHandler::CUSTOM_TODO_MAXED_VALUE_COUNT_OFFSET == 1472);
  assert!(crate::native::client::game::event::QuestEventHandler::CUSTOM_TODO_VALUES_LOADED_OFFSET == 1473);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::RacingChocoboNameResolver>() == 184);
  assert!(align_of::<crate::native::client::game::event::RacingChocoboNameResolver>() == 8);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::EXCEL_SHEET_WAITER_OFFSET == 0);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::UNK30_OFFSET == 48);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::WAITER_CALLBACK_THIS_ARG_OFFSET == 56);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::WAITER_CALLBACK_OFFSET == 64);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::SHEET_OFFSET == 72);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::WAITER_CALLBACK_CALLED_OFFSET == 80);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::HAS_COMPOSED_NAME_OFFSET == 88);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::FIRST_NAME_ID_OFFSET == 90);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::LAST_NAME_ID_OFFSET == 92);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::_FULL_NAME_OFFSET == 94);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::CALLBACK_OFFSET == 160);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::CALLBACK_THIS_ARG_OFFSET == 168);
  assert!(crate::native::client::game::event::RacingChocoboNameResolver::CALLBACK_ARG_OFFSET == 176);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::RetainerBuybackEventHandler>() == 472);
  assert!(align_of::<crate::native::client::game::event::RetainerBuybackEventHandler>() == 8);
  assert!(crate::native::client::game::event::RetainerBuybackEventHandler::EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::event::RetainerBuybackEventHandler::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::event::RetainerBuybackEventHandler::AGENT_CONTEXT_UPDATE_CHECKER_OFFSET == 440);
  assert!(
    crate::native::client::game::event::RetainerBuybackEventHandler::RETAINER_BUYBACK_EVENT_HANDLER_UI_LISTENER_OFFSET ==
      448
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::RetainerBuybackEventHandlerUIListener>() == 24);
  assert!(align_of::<crate::native::client::game::event::RetainerBuybackEventHandlerUIListener>() == 8);
  assert!(crate::native::client::game::event::RetainerBuybackEventHandlerUIListener::ATK_EVENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::event::RetainerBuybackEventHandlerUIListener::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::event::SceneData>() == 1024);
  assert!(align_of::<crate::native::client::game::event::SceneData>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::event::SceneData, _values) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::event::SceneData, count) == 1020);
};
