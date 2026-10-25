use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::SGActionController>() == 40);
  assert!(align_of::<crate::native::client::layout_engine::group::SGActionController>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::SGActionController,
      virtual_table
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::SGActionController, owner) == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::SGActionController,
      animation_type
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::SGActionController,
      speed_factor
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::SGClockActionController>() == 128);
  assert!(align_of::<crate::native::client::layout_engine::group::SGClockActionController>() == 8);
  assert!(crate::native::client::layout_engine::group::SGClockActionController::SG_ACTION_CONTROLLER_OFFSET == 0);
  assert!(crate::native::client::layout_engine::group::SGClockActionController::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::group::SGClockActionController::INSTANCE1_OFFSET == 40);
  assert!(crate::native::client::layout_engine::group::SGClockActionController::INSTANCE2_OFFSET == 48);
  assert!(crate::native::client::layout_engine::group::SGClockActionController::ROTATION_BASE1_OFFSET == 64);
  assert!(crate::native::client::layout_engine::group::SGClockActionController::ROTATION_BASE2_OFFSET == 80);
  assert!(crate::native::client::layout_engine::group::SGClockActionController::ROTATION1_OFFSET == 96);
  assert!(crate::native::client::layout_engine::group::SGClockActionController::ROTATION2_OFFSET == 112);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::SGMovePathActionController>() == 256);
  assert!(align_of::<crate::native::client::layout_engine::group::SGMovePathActionController>() == 8);
  assert!(crate::native::client::layout_engine::group::SGMovePathActionController::SG_ACTION_CONTROLLER_OFFSET == 0);
  assert!(crate::native::client::layout_engine::group::SGMovePathActionController::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::group::SGMovePathActionController::PROGRESS_OFFSET == 48);
  assert!(crate::native::client::layout_engine::group::SGMovePathActionController::DURATION_SECONDS_OFFSET == 52);
  assert!(crate::native::client::layout_engine::group::SGMovePathActionController::PROGRESS_SECONDS_OFFSET == 64);
  assert!(crate::native::client::layout_engine::group::SGMovePathActionController::TRANSFORM_BASE_OFFSET == 80);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::SGRotationActionController>() == 224);
  assert!(align_of::<crate::native::client::layout_engine::group::SGRotationActionController>() == 8);
  assert!(crate::native::client::layout_engine::group::SGRotationActionController::SG_ACTION_CONTROLLER_OFFSET == 0);
  assert!(crate::native::client::layout_engine::group::SGRotationActionController::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::group::SGRotationActionController::HAS_CHILD1_OFFSET == 65);
  assert!(crate::native::client::layout_engine::group::SGRotationActionController::HAS_CHILD2_OFFSET == 66);
  assert!(crate::native::client::layout_engine::group::SGRotationActionController::CHILD_GROUP_OFFSET == 72);
  assert!(crate::native::client::layout_engine::group::SGRotationActionController::CHILD1_OFFSET == 80);
  assert!(crate::native::client::layout_engine::group::SGRotationActionController::CHILD2_OFFSET == 88);
  assert!(crate::native::client::layout_engine::group::SGRotationActionController::GROUP_ROTATION_OFFSET == 128);
  assert!(crate::native::client::layout_engine::group::SGRotationActionController::CHILD_ROTATION1_OFFSET == 144);
  assert!(crate::native::client::layout_engine::group::SGRotationActionController::CHILD_ROTATION2_OFFSET == 160);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::SGTransformActionController>() == 560);
  assert!(align_of::<crate::native::client::layout_engine::group::SGTransformActionController>() == 8);
  assert!(crate::native::client::layout_engine::group::SGTransformActionController::SG_ACTION_CONTROLLER_OFFSET == 0);
  assert!(crate::native::client::layout_engine::group::SGTransformActionController::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::group::SGTransformActionController::INVERTED_OFFSET == 41);
  assert!(crate::native::client::layout_engine::group::SGTransformActionController::_OBJECTS_OFFSET == 48);
  assert!(crate::native::client::layout_engine::group::SGTransformActionController::NUM_OBJECTS_OFFSET == 304);
  assert!(crate::native::client::layout_engine::group::SGTransformActionController::TRANSLATION_TIMER_OFFSET == 320);
  assert!(crate::native::client::layout_engine::group::SGTransformActionController::ROTATION_TIMER_OFFSET == 384);
  assert!(crate::native::client::layout_engine::group::SGTransformActionController::SCALE_TIMER_OFFSET == 448);
  assert!(crate::native::client::layout_engine::group::SGTransformActionController::CURRENT_TRANSFORM_OFFSET == 512);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::SharedGroupLayoutInstance>() == 416);
  assert!(align_of::<crate::native::client::layout_engine::group::SharedGroupLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::RESOURCE_EVENT_LISTENER_OFFSET == 48);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::RESOURCE_HANDLE_OFFSET == 56);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::TIMELINE_OBJECT_OFFSET == 64);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::TRANSFORM_OFFSET == 80);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::INSTANCES_OFFSET == 128);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::TIME_LINE_CONTAINER_OFFSET == 208);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::STAIN_INFO_OFFSET == 248);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::ACTION_CONTROLLER1_OFFSET == 272);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::ACTION_CONTROLLER2_OFFSET == 280);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::PREFAB_FLAGS1_OFFSET == 288);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::PREFAB_FLAGS2_OFFSET == 300);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::_TIMELINE_INDICES_OFFSET == 340);
  assert!(crate::native::client::layout_engine::group::SharedGroupLayoutInstance::PLAYING_TIMELINE_INDEX_OFFSET == 365);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::SharedGroupStainInfo>() == 224);
  assert!(align_of::<crate::native::client::layout_engine::group::SharedGroupStainInfo>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::SharedGroupStainInfo,
      default_stain_index
    ) == 1
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::SharedGroupStainInfo,
      chosen_stain_index
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::SharedGroupStainInfo,
      child_node_container
    ) == 24
  );
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::SharedGroupStainInfo, flags) == 196);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::TimeLineContainer>() == 32);
  assert!(align_of::<crate::native::client::layout_engine::group::TimeLineContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::TimeLineContainer,
      instances
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::TimeLineLayoutInstance>() == 96);
  assert!(align_of::<crate::native::client::layout_engine::group::TimeLineLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::group::TimeLineLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::group::TimeLineLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::group::TimeLineLayoutInstance::SCHEDULER_OBJECT_OFFSET == 48);
  assert!(crate::native::client::layout_engine::group::TimeLineLayoutInstance::PARENT_OFFSET == 56);
  assert!(crate::native::client::layout_engine::group::TimeLineLayoutInstance::PATH_CRC_OFFSET == 64);
  assert!(crate::native::client::layout_engine::group::TimeLineLayoutInstance::DATA_PTR_OFFSET == 72);
  assert!(crate::native::client::layout_engine::group::TimeLineLayoutInstance::TIMELINE_OBJECT_OFFSET == 80);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::layout_engine::group::sg_action_controller_members::SGActionControllerVirtualTable>(
    ) == 96
  );
  assert!(
    align_of::<crate::native::client::layout_engine::group::sg_action_controller_members::SGActionControllerVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::sg_action_controller_members::SGActionControllerVirtualTable,
      tick
    ) == 88
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::sg_clock_action_controller_members::SGClockActionControllerVirtualTable>() == 96);
  assert!(align_of::<crate::native::client::layout_engine::group::sg_clock_action_controller_members::SGClockActionControllerVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::sg_clock_action_controller_members::SGClockActionControllerVirtualTable, tick) == 88);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::sg_door_action_controller_members::SGDoorActionControllerVirtualTable>() == 96);
  assert!(align_of::<crate::native::client::layout_engine::group::sg_door_action_controller_members::SGDoorActionControllerVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::sg_door_action_controller_members::SGDoorActionControllerVirtualTable, tick) == 88);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::sg_move_path_action_controller_members::SGMovePathActionControllerVirtualTable>() == 96);
  assert!(align_of::<crate::native::client::layout_engine::group::sg_move_path_action_controller_members::SGMovePathActionControllerVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::sg_move_path_action_controller_members::SGMovePathActionControllerVirtualTable, tick) == 88);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::sg_rotation_action_controller_members::SGRotationActionControllerVirtualTable>() == 96);
  assert!(align_of::<crate::native::client::layout_engine::group::sg_rotation_action_controller_members::SGRotationActionControllerVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::sg_rotation_action_controller_members::SGRotationActionControllerVirtualTable, tick) == 88);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::layout_engine::group::sg_transform_action_controller_members::Object>() == 16
  );
  assert!(
    align_of::<crate::native::client::layout_engine::group::sg_transform_action_controller_members::Object>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::sg_transform_action_controller_members::Object,
      instance
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::sg_transform_action_controller_members::Object,
      transform
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::sg_transform_action_controller_members::SGTransformActionControllerVirtualTable>() == 96);
  assert!(align_of::<crate::native::client::layout_engine::group::sg_transform_action_controller_members::SGTransformActionControllerVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::sg_transform_action_controller_members::SGTransformActionControllerVirtualTable, tick) == 88);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer>() == 64
  );
  assert!(
    align_of::<crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer>() == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer,
      flags1
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer,
      flags2
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer,
      elapsed
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer,
      period1
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer,
      period2
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer,
      start
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::group::sg_transform_action_controller_members::Timer,
      end
    ) == 48
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable>() == 600);
  assert!(align_of::<crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::shared_group_layout_instance_members::SharedGroupLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable>() == 600);
  assert!(align_of::<crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::group::time_line_layout_instance_members::TimeLineLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::housing::HousingEventListener>() == 8);
  assert!(align_of::<crate::native::client::layout_engine::housing::HousingEventListener>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable>() == 600
  );
  assert!(
    align_of::<crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      init
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      deinit
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      set_properties
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      set_layer
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_size_of
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_primary_path
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_sphere_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_translation
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_rotation
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_scale
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      set_transform
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      have_primary
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      is_primary_loaded
    ) == 176
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_graphics
    ) == 184
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_graphics2
    ) == 192
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      set_graphics
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      create_primary
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      destroy_primary
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      have_secondary
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      is_collider_loaded
    ) == 240
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_secondary_path
    ) == 248
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      create_secondary
    ) == 256
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      destroy_secondary
    ) == 264
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_collider
    ) == 272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_collider2
    ) == 280
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      is_collider_active
    ) == 288
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      set_collider_active
    ) == 296
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      update_collider
    ) == 304
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_color
    ) == 360
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      set_color
    ) == 368
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      want_to_be_active
    ) == 440
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      apply_stain
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      set_active
    ) == 504
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_translation_impl
    ) == 512
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      set_translation_impl
    ) == 520
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_rotation_impl
    ) == 528
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      set_rotation_impl
    ) == 536
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_scale_impl
    ) == 544
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      set_scale_impl
    ) == 552
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_transform_impl
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      set_transform_impl
    ) == 568
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_bounding_sphere_impl
    ) == 576
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_axis_aligned_bounds_impl
    ) == 584
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
      get_oriented_bounds_impl
    ) == 592
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::i_layout_instance_members::Identifier>() == 8);
  assert!(align_of::<crate::native::client::layout_engine::i_layout_instance_members::Identifier>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::Identifier,
      u0
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::Identifier,
      type_
    ) == 1
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::Identifier,
      layer_key
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_layout_instance_members::Identifier,
      instance_key
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::i_manager_base_members::IManagerBaseVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::layout_engine::i_manager_base_members::IManagerBaseVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_manager_base_members::IManagerBaseVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_manager_base_members::IManagerBaseVirtualTable,
      initialize
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_manager_base_members::IManagerBaseVirtualTable,
      deinitialize
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::i_manager_base_members::IManagerBaseVirtualTable,
      update
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::AetheryteLayoutInstance>() == 160);
  assert!(align_of::<crate::native::client::layout_engine::layer::AetheryteLayoutInstance>() == 8);
  assert!(
    crate::native::client::layout_engine::layer::AetheryteLayoutInstance::GAME_OBJECT_LAYOUT_INSTANCE_OFFSET == 0
  );
  assert!(crate::native::client::layout_engine::layer::AetheryteLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::BattleNpcLayoutInstance>() == 128);
  assert!(align_of::<crate::native::client::layout_engine::layer::BattleNpcLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::BattleNpcLayoutInstance::CHARACTER_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::BattleNpcLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::BgPartsLayoutInstance>() == 104);
  assert!(align_of::<crate::native::client::layout_engine::layer::BgPartsLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::BgPartsLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::BgPartsLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::BgPartsLayoutInstance::GRAPHICS_OBJECT_OFFSET == 48);
  assert!(crate::native::client::layout_engine::layer::BgPartsLayoutInstance::COLLIDER_OFFSET == 56);
  assert!(crate::native::client::layout_engine::layer::BgPartsLayoutInstance::COLLISION_MESH_PATH_CRC_OFFSET == 64);
  assert!(crate::native::client::layout_engine::layer::BgPartsLayoutInstance::ANALYTIC_SHAPE_DATA_CRC_OFFSET == 68);
  assert!(crate::native::client::layout_engine::layer::BgPartsLayoutInstance::COLLISION_MATERIAL_ID_LOW_OFFSET == 72);
  assert!(crate::native::client::layout_engine::layer::BgPartsLayoutInstance::COLLISION_MATERIAL_MASK_LOW_OFFSET == 76);
  assert!(crate::native::client::layout_engine::layer::BgPartsLayoutInstance::COLLISION_MATERIAL_ID_HIGH_OFFSET == 80);
  assert!(
    crate::native::client::layout_engine::layer::BgPartsLayoutInstance::COLLISION_MATERIAL_MASK_HIGH_OFFSET == 84
  );
  assert!(crate::native::client::layout_engine::layer::BgPartsLayoutInstance::BOUNDING_SPHERE_SIZE_OFFSET == 88);
  assert!(crate::native::client::layout_engine::layer::BgPartsLayoutInstance::COLLISION_UPDATE_LISTENER_OFFSET == 96);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::ChairMarkerLayoutInstance>() == 128);
  assert!(align_of::<crate::native::client::layout_engine::layer::ChairMarkerLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::ChairMarkerLayoutInstance::MARKER_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::ChairMarkerLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::ChairMarkerLayoutInstance::ENABLE_FLAGS_OFFSET == 112);
  assert!(crate::native::client::layout_engine::layer::ChairMarkerLayoutInstance::OBJECT_TYPE_OFFSET == 116);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::CharacterLayoutInstance>() == 128);
  assert!(align_of::<crate::native::client::layout_engine::layer::CharacterLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::CharacterLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::CharacterLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::CharacterLayoutInstance::CHARACTER_OFFSET == 48);
  assert!(crate::native::client::layout_engine::layer::CharacterLayoutInstance::QUANTIZED_POSITION_OFFSET == 56);
  assert!(crate::native::client::layout_engine::layer::CharacterLayoutInstance::TRANSFORM_OFFSET == 64);
  assert!(crate::native::client::layout_engine::layer::CharacterLayoutInstance::BASE_ID_OFFSET == 112);
  assert!(crate::native::client::layout_engine::layer::CharacterLayoutInstance::NAME_ID_OFFSET == 116);
  assert!(crate::native::client::layout_engine::layer::CharacterLayoutInstance::UNK78_OFFSET == 120);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::ClickableRangeLayoutInstance>() == 112);
  assert!(align_of::<crate::native::client::layout_engine::layer::ClickableRangeLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::ClickableRangeLayoutInstance::RANGE_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::ClickableRangeLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::ClientPathLayoutInstance>() == 2608);
  assert!(align_of::<crate::native::client::layout_engine::layer::ClientPathLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::ClientPathLayoutInstance::PATH_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::ClientPathLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::ClientPathLayoutInstance::UNK_A00_OFFSET == 2560);
  assert!(crate::native::client::layout_engine::layer::ClientPathLayoutInstance::UNK_A20_OFFSET == 2592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::CollisionBoxLayoutInstance>() == 160);
  assert!(align_of::<crate::native::client::layout_engine::layer::CollisionBoxLayoutInstance>() == 8);
  assert!(
    crate::native::client::layout_engine::layer::CollisionBoxLayoutInstance::TRIGGER_BOX_LAYOUT_INSTANCE_OFFSET == 0
  );
  assert!(crate::native::client::layout_engine::layer::CollisionBoxLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::CollisionBoxLayoutInstance::MATERIAL_ID_LOW_OFFSET == 128);
  assert!(crate::native::client::layout_engine::layer::CollisionBoxLayoutInstance::MATERIAL_MASK_LOW_OFFSET == 132);
  assert!(crate::native::client::layout_engine::layer::CollisionBoxLayoutInstance::MATERIAL_ID_HIGH_OFFSET == 136);
  assert!(crate::native::client::layout_engine::layer::CollisionBoxLayoutInstance::MATERIAL_MASK_HIGH_OFFSET == 140);
  assert!(crate::native::client::layout_engine::layer::CollisionBoxLayoutInstance::PCB_PATH_CRC_OFFSET == 144);
  assert!(crate::native::client::layout_engine::layer::CollisionBoxLayoutInstance::LAYER_MASK_IS43H_OFFSET == 148);
  assert!(
    crate::native::client::layout_engine::layer::CollisionBoxLayoutInstance::COLLISION_UPDATE_LISTENER_OFFSET == 152
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::CullingBoxLayoutInstance>() == 64);
  assert!(align_of::<crate::native::client::layout_engine::layer::CullingBoxLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::CullingBoxLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::CullingBoxLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::CullingBoxLayoutInstance::UNK30_OFFSET == 48);
  assert!(crate::native::client::layout_engine::layer::CullingBoxLayoutInstance::GRAPHICS_OBJECT_OFFSET == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::DecalLayoutInstance>() == 56);
  assert!(align_of::<crate::native::client::layout_engine::layer::DecalLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::DecalLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::DecalLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::DecalLayoutInstance::GRAPHICS_OBJECT_OFFSET == 48);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::DoorRangeLayoutInstance>() == 112);
  assert!(align_of::<crate::native::client::layout_engine::layer::DoorRangeLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::DoorRangeLayoutInstance::RANGE_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::DoorRangeLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::EnvLocationLayoutInstance>() == 72);
  assert!(align_of::<crate::native::client::layout_engine::layer::EnvLocationLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::EnvLocationLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::EnvLocationLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::EnvLocationLayoutInstance::GRAPHICS_OBJECT_OFFSET == 48);
  assert!(crate::native::client::layout_engine::layer::EnvLocationLayoutInstance::UNK38_OFFSET == 56);
  assert!(crate::native::client::layout_engine::layer::EnvLocationLayoutInstance::UNK40_OFFSET == 64);
  assert!(crate::native::client::layout_engine::layer::EnvLocationLayoutInstance::UNK44_OFFSET == 68);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::EnvSpaceLayoutInstance>() == 64);
  assert!(align_of::<crate::native::client::layout_engine::layer::EnvSpaceLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::EnvSpaceLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::EnvSpaceLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::EnvSpaceLayoutInstance::GRAPHICS_OBJECT_OFFSET == 48);
  assert!(crate::native::client::layout_engine::layer::EnvSpaceLayoutInstance::BOUND_INSTANCE_ID_OFFSET == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::EventEffectRangeLayoutInstance>() == 4720);
  assert!(align_of::<crate::native::client::layout_engine::layer::EventEffectRangeLayoutInstance>() == 8);
  assert!(
    crate::native::client::layout_engine::layer::EventEffectRangeLayoutInstance::TRIGGER_BOX_LAYOUT_INSTANCE_OFFSET ==
      0
  );
  assert!(crate::native::client::layout_engine::layer::EventEffectRangeLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::EventEffectRangeLayoutInstance::ACTIVE_OFFSET == 144);
  assert!(
    crate::native::client::layout_engine::layer::EventEffectRangeLayoutInstance::EFFECT_POINT_SPACING_OFFSET == 148
  );
  assert!(
    crate::native::client::layout_engine::layer::EventEffectRangeLayoutInstance::EFFECT_FAR_CLIP_BEGIN_OFFSET == 152
  );
  assert!(
    crate::native::client::layout_engine::layer::EventEffectRangeLayoutInstance::EFFECT_FAR_CLIP_END_OFFSET == 156
  );
  assert!(
    crate::native::client::layout_engine::layer::EventEffectRangeLayoutInstance::EFFECT_BOUNDS_CENTER_OFFSET == 160
  );
  assert!(
    crate::native::client::layout_engine::layer::EventEffectRangeLayoutInstance::EFFECT_BOUNDS_RADIUS_OFFSET == 172
  );
  assert!(crate::native::client::layout_engine::layer::EventEffectRangeLayoutInstance::EFFECTS_ENABLED_OFFSET == 176);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::EventNpcLayoutInstance>() == 144);
  assert!(align_of::<crate::native::client::layout_engine::layer::EventNpcLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::EventNpcLayoutInstance::CHARACTER_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::EventNpcLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::EventNpcLayoutInstance::UNK80_OFFSET == 128);
  assert!(crate::native::client::layout_engine::layer::EventNpcLayoutInstance::UNK81_OFFSET == 129);
  assert!(crate::native::client::layout_engine::layer::EventNpcLayoutInstance::UNK82_OFFSET == 130);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::EventObjectLayoutInstance>() == 176);
  assert!(align_of::<crate::native::client::layout_engine::layer::EventObjectLayoutInstance>() == 8);
  assert!(
    crate::native::client::layout_engine::layer::EventObjectLayoutInstance::GAME_OBJECT_LAYOUT_INSTANCE_OFFSET == 0
  );
  assert!(crate::native::client::layout_engine::layer::EventObjectLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::ExitRangeLayoutInstance>() == 160);
  assert!(align_of::<crate::native::client::layout_engine::layer::ExitRangeLayoutInstance>() == 8);
  assert!(
    crate::native::client::layout_engine::layer::ExitRangeLayoutInstance::TRIGGER_BOX_LAYOUT_INSTANCE_OFFSET == 0
  );
  assert!(crate::native::client::layout_engine::layer::ExitRangeLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::ExitRangeLayoutInstance::EXIT_TYPE_OFFSET == 128);
  assert!(crate::native::client::layout_engine::layer::ExitRangeLayoutInstance::ZONE_ID_OFFSET == 132);
  assert!(crate::native::client::layout_engine::layer::ExitRangeLayoutInstance::TERRITORY_TYPE_OFFSET == 134);
  assert!(crate::native::client::layout_engine::layer::ExitRangeLayoutInstance::INDEX_OFFSET == 136);
  assert!(crate::native::client::layout_engine::layer::ExitRangeLayoutInstance::DEST_INSTANCE_ID_OFFSET == 140);
  assert!(crate::native::client::layout_engine::layer::ExitRangeLayoutInstance::RETURN_INSTANCE_ID_OFFSET == 144);
  assert!(crate::native::client::layout_engine::layer::ExitRangeLayoutInstance::PLAYER_RUNNING_DIRECTION_OFFSET == 148);
  assert!(crate::native::client::layout_engine::layer::ExitRangeLayoutInstance::UNK_INSTANCE_ID_OFFSET == 152);
  assert!(crate::native::client::layout_engine::layer::ExitRangeLayoutInstance::UNK9C_OFFSET == 156);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::FateRangeLayoutInstance>() == 128);
  assert!(align_of::<crate::native::client::layout_engine::layer::FateRangeLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::FateRangeLayoutInstance::RANGE_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::FateRangeLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::FateRangeLayoutInstance::FATE_LAYOUT_LABEL_ID_OFFSET == 112);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::GameContentsRangeLayoutInstance>() == 160);
  assert!(align_of::<crate::native::client::layout_engine::layer::GameContentsRangeLayoutInstance>() == 8);
  assert!(
    crate::native::client::layout_engine::layer::GameContentsRangeLayoutInstance::TRIGGER_BOX_LAYOUT_INSTANCE_OFFSET ==
      0
  );
  assert!(crate::native::client::layout_engine::layer::GameContentsRangeLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::GameContentsRangeLayoutInstance::ACTIVE_OFFSET == 144);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::GameObjectLayoutInstance>() == 160);
  assert!(align_of::<crate::native::client::layout_engine::layer::GameObjectLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::GameObjectLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::GameObjectLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::GameObjectLayoutInstance::BASE_ID_OFFSET == 48);
  assert!(crate::native::client::layout_engine::layer::GameObjectLayoutInstance::BOUND_INSTANCE_ID_OFFSET == 52);
  assert!(crate::native::client::layout_engine::layer::GameObjectLayoutInstance::OBJECT_INDEX_OFFSET == 56);
  assert!(crate::native::client::layout_engine::layer::GameObjectLayoutInstance::TRANSFORM_OFFSET == 64);
  assert!(crate::native::client::layout_engine::layer::GameObjectLayoutInstance::TRANSLATION_OFFSET == 112);
  assert!(crate::native::client::layout_engine::layer::GameObjectLayoutInstance::ROTATION_OFFSET == 128);
  assert!(crate::native::client::layout_engine::layer::GameObjectLayoutInstance::SCALE_OFFSET == 144);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::GatheringLayoutInstance>() == 160);
  assert!(align_of::<crate::native::client::layout_engine::layer::GatheringLayoutInstance>() == 8);
  assert!(
    crate::native::client::layout_engine::layer::GatheringLayoutInstance::GAME_OBJECT_LAYOUT_INSTANCE_OFFSET == 0
  );
  assert!(crate::native::client::layout_engine::layer::GatheringLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::LayerManager>() == 56);
  assert!(align_of::<crate::native::client::layout_engine::layer::LayerManager>() == 8);
  assert!(crate::native::client::layout_engine::layer::LayerManager::I_MANAGER_BASE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::LayerManager::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::LayerManager::LAYER_GROUP_ID_OFFSET == 24);
  assert!(crate::native::client::layout_engine::layer::LayerManager::FESTIVAL_ID_OFFSET == 26);
  assert!(crate::native::client::layout_engine::layer::LayerManager::FESTIVAL_SUB_ID_OFFSET == 28);
  assert!(crate::native::client::layout_engine::layer::LayerManager::FLAGS_OFFSET == 30);
  assert!(crate::native::client::layout_engine::layer::LayerManager::INSTANCES_OFFSET == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::LightLayoutInstance>() == 80);
  assert!(align_of::<crate::native::client::layout_engine::layer::LightLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::LightLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::LightLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::LightLayoutInstance::GRAPHICS_OBJECT_OFFSET == 48);
  assert!(crate::native::client::layout_engine::layer::LightLayoutInstance::LIGHT_TYPE_OFFSET == 56);
  assert!(crate::native::client::layout_engine::layer::LightLayoutInstance::COLOR_OFFSET == 60);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::LineVfxLayoutInstance>() == 160);
  assert!(align_of::<crate::native::client::layout_engine::layer::LineVfxLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::LineVfxLayoutInstance::RANGE_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::LineVfxLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::LineVfxLayoutInstance::LINE_STYLE_OFFSET == 112);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::MapRangeLayoutInstance>() == 160);
  assert!(align_of::<crate::native::client::layout_engine::layer::MapRangeLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::MapRangeLayoutInstance::TRIGGER_BOX_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::MapRangeLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::MapRangeLayoutInstance::MAP_OFFSET == 128);
  assert!(crate::native::client::layout_engine::layer::MapRangeLayoutInstance::PLACE_NAME_BLOCK_OFFSET == 132);
  assert!(crate::native::client::layout_engine::layer::MapRangeLayoutInstance::PLACE_NAME_SPOT_OFFSET == 136);
  assert!(crate::native::client::layout_engine::layer::MapRangeLayoutInstance::BGM_OFFSET == 140);
  assert!(crate::native::client::layout_engine::layer::MapRangeLayoutInstance::WEATHER_OFFSET == 144);
  assert!(crate::native::client::layout_engine::layer::MapRangeLayoutInstance::DISCOVERY_ID_OFFSET == 148);
  assert!(crate::native::client::layout_engine::layer::MapRangeLayoutInstance::HOUSING_BLOCK_ID_OFFSET == 149);
  assert!(crate::native::client::layout_engine::layer::MapRangeLayoutInstance::MAP_RANGE_FLAGS1_OFFSET == 150);
  assert!(crate::native::client::layout_engine::layer::MapRangeLayoutInstance::MAP_RANGE_FLAGS2_OFFSET == 151);
  assert!(crate::native::client::layout_engine::layer::MapRangeLayoutInstance::MAP_RANGE_FLAGS3_OFFSET == 152);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::MarkerLayoutInstance>() == 112);
  assert!(align_of::<crate::native::client::layout_engine::layer::MarkerLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::MarkerLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::MarkerLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::MarkerLayoutInstance::TRANSFORM_OFFSET == 48);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::PathLayoutInstance>() == 112);
  assert!(align_of::<crate::native::client::layout_engine::layer::PathLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::PathLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::PathLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::PathLayoutInstance::TRANSFORM_OFFSET == 48);
  assert!(crate::native::client::layout_engine::layer::PathLayoutInstance::DATA_OFFSET == 96);
  assert!(crate::native::client::layout_engine::layer::PathLayoutInstance::UNK68_OFFSET == 104);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::PositionMarkerLayoutInstance>() == 128);
  assert!(align_of::<crate::native::client::layout_engine::layer::PositionMarkerLayoutInstance>() == 8);
  assert!(
    crate::native::client::layout_engine::layer::PositionMarkerLayoutInstance::MARKER_LAYOUT_INSTANCE_OFFSET == 0
  );
  assert!(crate::native::client::layout_engine::layer::PositionMarkerLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::PositionMarkerLayoutInstance::UNK70_OFFSET == 112);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::PrefetchRangeLayoutInstance>() == 144);
  assert!(align_of::<crate::native::client::layout_engine::layer::PrefetchRangeLayoutInstance>() == 8);
  assert!(
    crate::native::client::layout_engine::layer::PrefetchRangeLayoutInstance::TRIGGER_BOX_LAYOUT_INSTANCE_OFFSET == 0
  );
  assert!(crate::native::client::layout_engine::layer::PrefetchRangeLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::PrefetchRangeLayoutInstance::BOUND_INSTANCE_ID_OFFSET == 128);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::QuantizedCharacterPosition>() == 8);
  assert!(align_of::<crate::native::client::layout_engine::layer::QuantizedCharacterPosition>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::QuantizedCharacterPosition,
      translation
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::QuantizedCharacterPosition,
      rotation
    ) == 6
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::QuestMarkerLayoutInstance>() == 128);
  assert!(align_of::<crate::native::client::layout_engine::layer::QuestMarkerLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::QuestMarkerLayoutInstance::MARKER_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::QuestMarkerLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::QuestMarkerLayoutInstance::UNK70_OFFSET == 112);
  assert!(crate::native::client::layout_engine::layer::QuestMarkerLayoutInstance::UNK74_OFFSET == 116);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::RangeLayoutInstance>() == 112);
  assert!(align_of::<crate::native::client::layout_engine::layer::RangeLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::RangeLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::RangeLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::RangeLayoutInstance::TRANSFORM_OFFSET == 48);
  assert!(crate::native::client::layout_engine::layer::RangeLayoutInstance::TYPE__OFFSET == 96);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::ServerPathLayoutInstance>() == 112);
  assert!(align_of::<crate::native::client::layout_engine::layer::ServerPathLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::ServerPathLayoutInstance::PATH_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::ServerPathLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::ShowHideRangeLayoutInstance>() == 160);
  assert!(align_of::<crate::native::client::layout_engine::layer::ShowHideRangeLayoutInstance>() == 8);
  assert!(
    crate::native::client::layout_engine::layer::ShowHideRangeLayoutInstance::TRIGGER_BOX_LAYOUT_INSTANCE_OFFSET == 0
  );
  assert!(crate::native::client::layout_engine::layer::ShowHideRangeLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(
    crate::native::client::layout_engine::layer::ShowHideRangeLayoutInstance::LAYER_SET_REFERENCE_COUNT_OFFSET == 128
  );
  assert!(crate::native::client::layout_engine::layer::ShowHideRangeLayoutInstance::LAYER_SET_REFERENCES_OFFSET == 136);
  assert!(crate::native::client::layout_engine::layer::ShowHideRangeLayoutInstance::ACTIVE_OFFSET == 144);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::SoundLayoutInstance>() == 224);
  assert!(align_of::<crate::native::client::layout_engine::layer::SoundLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::RESOURCE_EVENT_LISTENER_OFFSET == 48);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::SOUND_DATA_OFFSET == 56);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::PATH_CRC_OFFSET == 64);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::HANDLE_OFFSET == 72);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::RESOURCE_HANDLE_OFFSET == 72);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::TRANSFORM_OFFSET == 80);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::TRANSLATION_OFFSET == 80);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::ROTATION_OFFSET == 96);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::SCALE_OFFSET == 112);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::QUANTIZED_TRANSFORM_OFFSET == 128);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::SOUND_LAYOUT_OPTIONS_OFFSET == 152);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::SOUND_DATA_SIZE_OFFSET == 160);
  assert!(crate::native::client::layout_engine::layer::SoundLayoutInstance::INSTANCES_OFFSET == 176);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::SphereCastRangeLayoutInstance>() == 112);
  assert!(align_of::<crate::native::client::layout_engine::layer::SphereCastRangeLayoutInstance>() == 8);
  assert!(
    crate::native::client::layout_engine::layer::SphereCastRangeLayoutInstance::RANGE_LAYOUT_INSTANCE_OFFSET == 0
  );
  assert!(crate::native::client::layout_engine::layer::SphereCastRangeLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::TargetMarkerLayoutInstance>() == 128);
  assert!(align_of::<crate::native::client::layout_engine::layer::TargetMarkerLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::TargetMarkerLayoutInstance::MARKER_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::TargetMarkerLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::TargetMarkerLayoutInstance::UNK70_OFFSET == 112);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::TreasureLayoutInstance>() == 160);
  assert!(align_of::<crate::native::client::layout_engine::layer::TreasureLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::TreasureLayoutInstance::GAME_OBJECT_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::TreasureLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance>() == 128);
  assert!(align_of::<crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance::COLLIDER_OFFSET == 48);
  assert!(crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance::TRANSFORM_OFFSET == 64);
  assert!(crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance::PRIORITY_OFFSET == 112);
  assert!(crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance::FLAGS_TYPE_OFFSET == 116);
  assert!(crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance::FLAGS_ACTIVE_OFFSET == 120);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::VfxLayoutInstance>() == 176);
  assert!(align_of::<crate::native::client::layout_engine::layer::VfxLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::GRAPHICS_OBJECT_OFFSET == 48);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::TRANSFORM_OFFSET == 64);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::PATH_CRC_OFFSET == 112);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::FADE_NEAR_START_OFFSET == 116);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::FADE_NEAR_END_OFFSET == 120);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::FADE_FAR_START_OFFSET == 124);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::UNK80_OFFSET == 128);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::FADE_FAR_END_OFFSET == 132);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::Z_CORRECT_OFFSET == 136);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::SOFT_PARTICLE_FADE_RANGE_OFFSET == 140);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::COLOR_OFFSET == 144);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::UNK94_OFFSET == 148);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::UNK98_OFFSET == 152);
  assert!(crate::native::client::layout_engine::layer::VfxLayoutInstance::FLAGS_OFFSET == 156);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::VolumetricCloudLayoutInstance>() == 128);
  assert!(align_of::<crate::native::client::layout_engine::layer::VolumetricCloudLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::VolumetricCloudLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::VolumetricCloudLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::VolumetricCloudLayoutInstance::COLOR_OFFSET == 56);
  assert!(crate::native::client::layout_engine::layer::VolumetricCloudLayoutInstance::TRANSFORM_OFFSET == 80);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::WaterRangeLayoutInstance>() == 144);
  assert!(align_of::<crate::native::client::layout_engine::layer::WaterRangeLayoutInstance>() == 8);
  assert!(
    crate::native::client::layout_engine::layer::WaterRangeLayoutInstance::TRIGGER_BOX_LAYOUT_INSTANCE_OFFSET == 0
  );
  assert!(crate::native::client::layout_engine::layer::WaterRangeLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::WaterRangeLayoutInstance::UNK80_OFFSET == 128);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::WeaponLayoutInstance>() == 56);
  assert!(align_of::<crate::native::client::layout_engine::layer::WeaponLayoutInstance>() == 8);
  assert!(crate::native::client::layout_engine::layer::WeaponLayoutInstance::I_LAYOUT_INSTANCE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::WeaponLayoutInstance::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::layout_engine::layer::WeaponLayoutInstance::GRAPHICS_OBJECT_OFFSET == 48);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable>() == 600);
  assert!(align_of::<crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::aetheryte_layout_instance_members::AetheryteLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable>() == 664);
  assert!(align_of::<crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_quantized_position) == 624);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_base_id) == 632);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_name_id) == 640);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_object_index) == 648);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::battle_npc_layout_instance_members::BattleNpcLayoutInstanceVirtualTable, get_character) == 656);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable
    >() ==
      600
  );
  assert!(
    align_of::<
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      init
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      deinit
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      set_properties
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      set_layer
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_size_of
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_primary_path
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_sphere_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_translation
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_rotation
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_scale
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      set_transform
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      have_primary
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      is_primary_loaded
    ) == 176
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_graphics
    ) == 184
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_graphics2
    ) == 192
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      set_graphics
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      create_primary
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      destroy_primary
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      have_secondary
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      is_collider_loaded
    ) == 240
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_secondary_path
    ) == 248
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      create_secondary
    ) == 256
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      destroy_secondary
    ) == 264
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_collider
    ) == 272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_collider2
    ) == 280
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      is_collider_active
    ) == 288
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      set_collider_active
    ) == 296
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      update_collider
    ) == 304
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_color
    ) == 360
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      set_color
    ) == 368
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      want_to_be_active
    ) == 440
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      apply_stain
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      set_active
    ) == 504
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_translation_impl
    ) == 512
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      set_translation_impl
    ) == 520
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_rotation_impl
    ) == 528
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      set_rotation_impl
    ) == 536
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_scale_impl
    ) == 544
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      set_scale_impl
    ) == 552
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_transform_impl
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      set_transform_impl
    ) == 568
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_bounding_sphere_impl
    ) == 576
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_axis_aligned_bounds_impl
    ) == 584
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable,
      get_oriented_bounds_impl
    ) == 592
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable>() == 600);
  assert!(align_of::<crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable>() == 664);
  assert!(align_of::<crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_quantized_position) == 624);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_base_id) == 632);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_name_id) == 640);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_object_index) == 648);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable, get_character) == 656);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable>() == 600);
  assert!(align_of::<crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::clickable_range_layout_instance_members::ClickableRangeLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable>() == 600);
  assert!(align_of::<crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable>() == 632);
  assert!(align_of::<crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable, get_layer_mask) == 624);
};
