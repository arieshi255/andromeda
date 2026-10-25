use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::hkaAnimationContainer>() == 96);
  assert!(align_of::<crate::native::havok::animation::hkaAnimationContainer>() == 8);
  assert!(crate::native::havok::animation::hkaAnimationContainer::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::animation::hkaAnimationContainer::HK_REFERENCED_OBJECT_OFFSET == 0);
  assert!(crate::native::havok::animation::hkaAnimationContainer::SKELETONS_OFFSET == 16);
  assert!(crate::native::havok::animation::hkaAnimationContainer::ANIMATIONS_OFFSET == 32);
  assert!(crate::native::havok::animation::hkaAnimationContainer::BINDINGS_OFFSET == 48);
  assert!(crate::native::havok::animation::hkaAnimationContainer::ATTACHMENTS_OFFSET == 64);
  assert!(crate::native::havok::animation::hkaAnimationContainer::SKINS_OFFSET == 80);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::havok::animation::hka_animation_container_members::hkaAnimationContainerVirtualTable>() ==
      8
  );
  assert!(
    align_of::<crate::native::havok::animation::hka_animation_container_members::hkaAnimationContainerVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::hka_animation_container_members::hkaAnimationContainerVirtualTable,
      virt_dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::mapper::hkaSkeletonMapper>() == 184);
  assert!(align_of::<crate::native::havok::animation::mapper::hkaSkeletonMapper>() == 8);
  assert!(crate::native::havok::animation::mapper::hkaSkeletonMapper::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::animation::mapper::hkaSkeletonMapper::HK_REFERENCED_OBJECT_OFFSET == 0);
  assert!(crate::native::havok::animation::mapper::hkaSkeletonMapper::MAPPING_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::mapper::hkaSkeletonMapperData>() == 168);
  assert!(align_of::<crate::native::havok::animation::mapper::hkaSkeletonMapperData>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hkaSkeletonMapperData,
      skeleton_a
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hkaSkeletonMapperData,
      skeleton_b
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hkaSkeletonMapperData,
      partition_map
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hkaSkeletonMapperData,
      simple_mapping_partition_ranges
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hkaSkeletonMapperData,
      chain_mapping_partition_ranges
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hkaSkeletonMapperData,
      simple_mappings
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hkaSkeletonMapperData,
      chain_mappings
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hkaSkeletonMapperData,
      unmapped_bones
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hkaSkeletonMapperData,
      extracted_motion_mapping
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hkaSkeletonMapperData,
      keep_unmapped_local
    ) == 160
  );
  assert!(core::mem::offset_of!(crate::native::havok::animation::mapper::hkaSkeletonMapperData, type_) == 164);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::ChainMapping>() == 104);
  assert!(align_of::<crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::ChainMapping>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::ChainMapping,
      start_bone_a
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::ChainMapping,
      end_bone_a
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::ChainMapping,
      start_bone_b
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::ChainMapping,
      end_bone_b
    ) == 6
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::ChainMapping,
      start_a_from_b_transform
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::ChainMapping,
      end_a_from_b_transform
    ) == 56
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::PartitionMappingRange>() == 8
  );
  assert!(
    align_of::<crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::PartitionMappingRange>() == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::PartitionMappingRange,
      start_mapping_index
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::PartitionMappingRange,
      num_mappings
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::SimpleMapping>() == 52);
  assert!(align_of::<crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::SimpleMapping>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::SimpleMapping,
      bone_a
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::SimpleMapping,
      bone_b
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hka_skeleton_mapper_data_members::SimpleMapping,
      a_from_b_transform
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::havok::animation::mapper::hka_skeleton_mapper_members::hkaSkeletonMapperVirtualTable>() ==
      8
  );
  assert!(
    align_of::<crate::native::havok::animation::mapper::hka_skeleton_mapper_members::hkaSkeletonMapperVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::mapper::hka_skeleton_mapper_members::hkaSkeletonMapperVirtualTable,
      virt_dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::motion::hkaAnimatedReferenceFrame>() == 24);
  assert!(align_of::<crate::native::havok::animation::motion::hkaAnimatedReferenceFrame>() == 8);
  assert!(crate::native::havok::animation::motion::hkaAnimatedReferenceFrame::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::animation::motion::hkaAnimatedReferenceFrame::HK_REFERENCED_OBJECT_OFFSET == 0);
  assert!(crate::native::havok::animation::motion::hkaAnimatedReferenceFrame::FRAME_TYPE_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::motion::hka_animated_reference_frame_members::hkaAnimatedReferenceFrameVirtualTable>() == 8);
  assert!(align_of::<crate::native::havok::animation::motion::hka_animated_reference_frame_members::hkaAnimatedReferenceFrameVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::animation::motion::hka_animated_reference_frame_members::hkaAnimatedReferenceFrameVirtualTable, virt_dtor) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl>() == 192);
  assert!(align_of::<crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl>() == 8);
  assert!(
    crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::VIRTUAL_TABLE_OFFSET == 0
  );
  assert!(crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::HKA_ANIMATION_CONTROL_OFFSET == 0);
  assert!(
    crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::MASTER_WEIGHT_OFFSET == 88
  );
  assert!(
    crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::PLAYBACK_SPEED_OFFSET ==
      92
  );
  assert!(
    crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::OVERFLOW_COUNT_OFFSET ==
      96
  );
  assert!(
    crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::UNDERFLOW_COUNT_OFFSET ==
      100
  );
  assert!(
    crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::MAX_CYCLES_OFFSET == 104
  );
  assert!(
    crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::EASE_IN_CURVE_OFFSET ==
      112
  );
  assert!(
    crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::EASE_OUT_CURVE_OFFSET ==
      128
  );
  assert!(
    crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::EASE_INV_DURATION_OFFSET ==
      144
  );
  assert!(
    crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::EASE_T_OFFSET == 148
  );
  assert!(
    crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::EASE_STATUS_OFFSET == 152
  );
  assert!(crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::CROP_START_AMOUNT_LOCAL_TIME_OFFSET == 156);
  assert!(crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::CROP_END_AMOUNT_LOCAL_TIME_OFFSET == 160);
  assert!(
    crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::DEFAULT_LISTENERS_OFFSET ==
      168
  );
  assert!(
    crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl::MAPPER_OFFSET == 184
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener>() == 8);
  assert!(align_of::<crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlMapperData>() == 72);
  assert!(align_of::<crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlMapperData>() == 8);
  assert!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlMapperData::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlMapperData::HK_REFERENCED_OBJECT_OFFSET == 0);
  assert!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlMapperData::MAPPER_OFFSET == 16);
  assert!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlMapperData::SRC_BONE_TO_TRACK_INDICES_OFFSET == 24);
  assert!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlMapperData::DST_BONE_TO_TRACK_INDICES_OFFSET == 40);
  assert!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlMapperData::DST_TRACK_TO_BONE_INDICES_OFFSET == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlVirtualTable>() == 8);
  assert!(align_of::<crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlVirtualTable, virt_dtor) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_listener_members::hkaDefaultAnimationControlListenerVirtualTable>() == 40);
  assert!(align_of::<crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_listener_members::hkaDefaultAnimationControlListenerVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_listener_members::hkaDefaultAnimationControlListenerVirtualTable, loop_overflow_callback) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_listener_members::hkaDefaultAnimationControlListenerVirtualTable, loop_underflow_callback) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_listener_members::hkaDefaultAnimationControlListenerVirtualTable, eased_in_callback) == 16);
  assert!(core::mem::offset_of!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_listener_members::hkaDefaultAnimationControlListenerVirtualTable, eased_out_callback) == 24);
  assert!(core::mem::offset_of!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_listener_members::hkaDefaultAnimationControlListenerVirtualTable, dtor) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_mapper_data_members::hkaDefaultAnimationControlMapperDataVirtualTable>() == 8);
  assert!(align_of::<crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_mapper_data_members::hkaDefaultAnimationControlMapperDataVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hka_default_animation_control_mapper_data_members::hkaDefaultAnimationControlMapperDataVirtualTable, virt_dtor) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::control::hkaAnimationControl>() == 88);
  assert!(align_of::<crate::native::havok::animation::playback::control::hkaAnimationControl>() == 8);
  assert!(crate::native::havok::animation::playback::control::hkaAnimationControl::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::animation::playback::control::hkaAnimationControl::HK_REFERENCED_OBJECT_OFFSET == 0);
  assert!(crate::native::havok::animation::playback::control::hkaAnimationControl::LOCAL_TIME_OFFSET == 16);
  assert!(crate::native::havok::animation::playback::control::hkaAnimationControl::WEIGHT_OFFSET == 20);
  assert!(
    crate::native::havok::animation::playback::control::hkaAnimationControl::TRANSFORM_TRACK_WEIGHTS_OFFSET == 24
  );
  assert!(crate::native::havok::animation::playback::control::hkaAnimationControl::FLOAT_TRACK_WEIGHTS_OFFSET == 40);
  assert!(crate::native::havok::animation::playback::control::hkaAnimationControl::BINDING_OFFSET == 56);
  assert!(crate::native::havok::animation::playback::control::hkaAnimationControl::LISTENERS_OFFSET == 64);
  assert!(crate::native::havok::animation::playback::control::hkaAnimationControl::MOTION_TRACK_WEIGHT_OFFSET == 80);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::control::hkaAnimationControlListener>() == 8);
  assert!(align_of::<crate::native::havok::animation::playback::control::hkaAnimationControlListener>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::control::hkaAnimationControlListener,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::control::hka_animation_control_listener_members::hkaAnimationControlListenerVirtualTable>() == 16);
  assert!(align_of::<crate::native::havok::animation::playback::control::hka_animation_control_listener_members::hkaAnimationControlListenerVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::animation::playback::control::hka_animation_control_listener_members::hkaAnimationControlListenerVirtualTable, control_deleted_callback) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::animation::playback::control::hka_animation_control_listener_members::hkaAnimationControlListenerVirtualTable, dtor) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::control::hka_animation_control_members::hkaAnimationControlVirtualTable>() == 8);
  assert!(align_of::<crate::native::havok::animation::playback::control::hka_animation_control_members::hkaAnimationControlVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::animation::playback::control::hka_animation_control_members::hkaAnimationControlVirtualTable, virt_dtor) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::hkaAnimatedSkeleton>() == 64);
  assert!(align_of::<crate::native::havok::animation::playback::hkaAnimatedSkeleton>() == 8);
  assert!(crate::native::havok::animation::playback::hkaAnimatedSkeleton::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::animation::playback::hkaAnimatedSkeleton::HK_REFERENCED_OBJECT_OFFSET == 0);
  assert!(crate::native::havok::animation::playback::hkaAnimatedSkeleton::HKA_ANIMATION_CONTROL_LISTENER_OFFSET == 16);
  assert!(crate::native::havok::animation::playback::hkaAnimatedSkeleton::ANIMATION_CONTROLS_OFFSET == 32);
  assert!(crate::native::havok::animation::playback::hkaAnimatedSkeleton::SKELETON_OFFSET == 48);
  assert!(crate::native::havok::animation::playback::hkaAnimatedSkeleton::REFERENCE_POSE_WEIGHT_THRESHOLD_OFFSET == 56);
  assert!(crate::native::havok::animation::playback::hkaAnimatedSkeleton::NUM_QUANTIZED_ANIMATIONS_OFFSET == 60);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::hka_animated_skeleton_members::BoneAnnotation>() == 24);
  assert!(align_of::<crate::native::havok::animation::playback::hka_animated_skeleton_members::BoneAnnotation>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::hka_animated_skeleton_members::BoneAnnotation,
      bone_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::hka_animated_skeleton_members::BoneAnnotation,
      annotation
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::havok::animation::playback::hka_animated_skeleton_members::hkaAnimatedSkeletonVirtualTable>(
    ) == 8
  );
  assert!(
    align_of::<crate::native::havok::animation::playback::hka_animated_skeleton_members::hkaAnimatedSkeletonVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::hka_animated_skeleton_members::hkaAnimatedSkeletonVirtualTable,
      virt_dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::multithreaded::hkaJobDoneNotifier>() == 16);
  assert!(align_of::<crate::native::havok::animation::playback::multithreaded::hkaJobDoneNotifier>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::multithreaded::hkaJobDoneNotifier,
      hk_semaphore
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::multithreaded::hkaJobDoneNotifier,
      flag
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob>() == 112);
  assert!(align_of::<crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      hk_job
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      skeleton
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      reference_bones
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      reference_floats
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      bones
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      parent_indices
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      animations
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      bones_out
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      floats_out
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      job_done_notifier
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      num_bones
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      num_skeleton_bones
    ) == 90
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      num_floats
    ) == 92
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      chunk_buffer_size
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      reference_pose_weight_threshold
    ) == 100
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      num_animations_allocated
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      num_anims
    ) == 106
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      convert_to_model
    ) == 108
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      sample_only
    ) == 109
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob,
      use_slerp_for_quantized
    ) == 110
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation>(
    ) == 400
  );
  assert!(
    align_of::<
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
      frame_index
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
      frame_delta
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
      weight
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
      type_
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
      chunks
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
      num_chunks
    ) == 352
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
      flags
    ) == 356
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
      num_bones
    ) == 360
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
      num_floats
    ) == 364
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
      bones_out
    ) == 368
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
      floats_out
    ) == 376
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
      partition_array
    ) == 384
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
      num_partitions
    ) == 392
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::rig::hkaBone>() == 16);
  assert!(align_of::<crate::native::havok::animation::rig::hkaBone>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::animation::rig::hkaBone, name) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::animation::rig::hkaBone, lock_translation) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::rig::hkaBoneAttachment>() == 112);
  assert!(align_of::<crate::native::havok::animation::rig::hkaBoneAttachment>() == 8);
  assert!(crate::native::havok::animation::rig::hkaBoneAttachment::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::animation::rig::hkaBoneAttachment::HK_REFERENCED_OBJECT_OFFSET == 0);
  assert!(crate::native::havok::animation::rig::hkaBoneAttachment::ORIGINAL_SKELETON_NAME_OFFSET == 16);
  assert!(crate::native::havok::animation::rig::hkaBoneAttachment::BONE_FROM_ATTACHMENT_OFFSET == 24);
  assert!(crate::native::havok::animation::rig::hkaBoneAttachment::ATTACHMENT_OFFSET == 88);
  assert!(crate::native::havok::animation::rig::hkaBoneAttachment::NAME_OFFSET == 96);
  assert!(crate::native::havok::animation::rig::hkaBoneAttachment::BONE_INDEX_OFFSET == 104);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::rig::hkaPose>() == 80);
  assert!(align_of::<crate::native::havok::animation::rig::hkaPose>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::animation::rig::hkaPose, skeleton) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::animation::rig::hkaPose, local_pose) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::animation::rig::hkaPose, model_pose) == 24);
  assert!(core::mem::offset_of!(crate::native::havok::animation::rig::hkaPose, bone_flags) == 40);
  assert!(core::mem::offset_of!(crate::native::havok::animation::rig::hkaPose, model_in_sync) == 56);
  assert!(core::mem::offset_of!(crate::native::havok::animation::rig::hkaPose, local_in_sync) == 57);
  assert!(core::mem::offset_of!(crate::native::havok::animation::rig::hkaPose, float_slot_values) == 64);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::rig::hkaSkeleton>() == 136);
  assert!(align_of::<crate::native::havok::animation::rig::hkaSkeleton>() == 8);
  assert!(crate::native::havok::animation::rig::hkaSkeleton::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::animation::rig::hkaSkeleton::HK_REFERENCED_OBJECT_OFFSET == 0);
  assert!(crate::native::havok::animation::rig::hkaSkeleton::NAME_OFFSET == 16);
  assert!(crate::native::havok::animation::rig::hkaSkeleton::PARENT_INDICES_OFFSET == 24);
  assert!(crate::native::havok::animation::rig::hkaSkeleton::BONES_OFFSET == 40);
  assert!(crate::native::havok::animation::rig::hkaSkeleton::REFERENCE_POSE_OFFSET == 56);
  assert!(crate::native::havok::animation::rig::hkaSkeleton::REFERENCE_FLOATS_OFFSET == 72);
  assert!(crate::native::havok::animation::rig::hkaSkeleton::FLOAT_SLOTS_OFFSET == 88);
  assert!(crate::native::havok::animation::rig::hkaSkeleton::LOCAL_FRAMES_OFFSET == 104);
  assert!(crate::native::havok::animation::rig::hkaSkeleton::PARTITIONS_OFFSET == 120);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::rig::hkaSkeletonUtils>() == 1);
  assert!(align_of::<crate::native::havok::animation::rig::hkaSkeletonUtils>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::havok::animation::rig::hka_bone_attachment_members::hkaBoneAttachmentVirtualTable>() == 8
  );
  assert!(
    align_of::<crate::native::havok::animation::rig::hka_bone_attachment_members::hkaBoneAttachmentVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::rig::hka_bone_attachment_members::hkaBoneAttachmentVirtualTable,
      virt_dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::rig::hka_skeleton_members::LocalFrameOnBone>() == 16);
  assert!(align_of::<crate::native::havok::animation::rig::hka_skeleton_members::LocalFrameOnBone>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::rig::hka_skeleton_members::LocalFrameOnBone,
      local_frame
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::rig::hka_skeleton_members::LocalFrameOnBone,
      bone_index
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::rig::hka_skeleton_members::Partition>() == 16);
  assert!(align_of::<crate::native::havok::animation::rig::hka_skeleton_members::Partition>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::rig::hka_skeleton_members::Partition,
      name
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::rig::hka_skeleton_members::Partition,
      start_bone_index
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::rig::hka_skeleton_members::Partition,
      num_bones
    ) == 10
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::animation::rig::hka_skeleton_members::hkaSkeletonVirtualTable>() == 8);
  assert!(align_of::<crate::native::havok::animation::rig::hka_skeleton_members::hkaSkeletonVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::animation::rig::hka_skeleton_members::hkaSkeletonVirtualTable,
      virt_dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__byte>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__byte>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__byte,
      data
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__byte,
      length
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__byte,
      capacity_and_flags
    ) == 12
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_animation_hkaannotationtrack>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_animation_hkaannotationtrack>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_animation_hkaannotationtrack, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_animation_hkaannotationtrack, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_animation_hkaannotationtrack, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_animation_hkaannotationtrack_annotation>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_animation_hkaannotationtrack_annotation>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_animation_hkaannotationtrack_annotation, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_animation_hkaannotationtrack_annotation, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_animation_hkaannotationtrack_annotation, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding_mapping>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding_mapping>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding_mapping, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding_mapping, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding_mapping, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_chainmapping>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_chainmapping>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_chainmapping, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_chainmapping, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_chainmapping, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_partitionmappingrange>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_partitionmappingrange>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_partitionmappingrange, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_partitionmappingrange, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_partitionmappingrange, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_simplemapping>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_simplemapping>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_simplemapping, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_simplemapping, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_simplemapping, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkabone
    >() ==
      16
  );
  assert!(
    align_of::<
      crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkabone
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkabone,
      data
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkabone,
      length
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkabone,
      capacity_and_flags
    ) == 12
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_localframeonbone>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_localframeonbone>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_localframeonbone, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_localframeonbone, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_localframeonbone, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_partition>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_partition>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_partition, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_partition, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_partition, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_container_string_hkstringptr>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_container_string_hkstringptr>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_container_string_hkstringptr, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_container_string_hkstringptr, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_container_string_hkstringptr, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_matrix_hktransformf>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_matrix_hktransformf>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_matrix_hktransformf, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_matrix_hktransformf, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_matrix_hktransformf, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimation>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimation>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimation, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimation, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimation, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimationbinding>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimationbinding>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimationbinding, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimationbinding, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimationbinding, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaboneattachment>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaboneattachment>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaboneattachment, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaboneattachment, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaboneattachment, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaskeleton>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaskeleton>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaskeleton, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaskeleton, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaskeleton, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_serialize_util_hkrootlevelcontainer_namedvariant>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_serialize_util_hkrootlevelcontainer_namedvariant>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_serialize_util_hkrootlevelcontainer_namedvariant, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_serialize_util_hkrootlevelcontainer_namedvariant, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_serialize_util_hkrootlevelcontainer_namedvariant, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontro_1688e2b6>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontro_1688e2b6>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontro_1688e2b6, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontro_1688e2b6, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontro_1688e2b6, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontro_bf677c7d>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontro_bf677c7d>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontro_bf677c7d, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontro_bf677c7d, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontro_bf677c7d, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrollistener>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrollistener>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrollistener, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrollistener, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrollistener, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_common_serialize_resource_hkresource>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_common_serialize_resource_hkresource>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_common_serialize_resource_hkresource, data) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_common_serialize_resource_hkresource, length) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_common_serialize_resource_hkresource, capacity_and_flags) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__float>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__float>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__float,
      data
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__float,
      length
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__float,
      capacity_and_flags
    ) == 12
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__short>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__short>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__short,
      data
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__short,
      length
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__short,
      capacity_and_flags
    ) == 12
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::array::hkArray__uint>() == 16);
  assert!(align_of::<crate::native::havok::common::base::container::array::hkArray__uint>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__uint,
      data
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__uint,
      length
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::array::hkArray__uint,
      capacity_and_flags
    ) == 12
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::container::string::hkStringPtr>() == 8);
  assert!(align_of::<crate::native::havok::common::base::container::string::hkStringPtr>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::container::string::hkStringPtr,
      string_and_flag
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::math::matrix::hkMatrix3f>() == 48);
  assert!(align_of::<crate::native::havok::common::base::math::matrix::hkMatrix3f>() == 4);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::COLUMN0_OFFSET == 0);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::M00_OFFSET == 0);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::M10_OFFSET == 4);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::M20_OFFSET == 8);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::PAD_OFFSET == 12);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::COLUMN1_OFFSET == 16);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::M01_OFFSET == 16);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::M11_OFFSET == 20);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::M21_OFFSET == 24);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::PAD2_OFFSET == 28);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::COLUMN2_OFFSET == 32);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::M02_OFFSET == 32);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::M12_OFFSET == 36);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::M22_OFFSET == 40);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix3f::PAD3_OFFSET == 44);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::math::matrix::hkMatrix4f>() == 64);
  assert!(align_of::<crate::native::havok::common::base::math::matrix::hkMatrix4f>() == 4);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::COLUMN0_OFFSET == 0);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M00_OFFSET == 0);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M10_OFFSET == 4);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M20_OFFSET == 8);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M30_OFFSET == 12);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::COLUMN1_OFFSET == 16);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M01_OFFSET == 16);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M11_OFFSET == 20);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M21_OFFSET == 24);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M31_OFFSET == 28);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::COLUMN2_OFFSET == 32);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M02_OFFSET == 32);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M12_OFFSET == 36);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M22_OFFSET == 40);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M32_OFFSET == 44);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::COLUMN3_OFFSET == 48);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M03_OFFSET == 48);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M13_OFFSET == 52);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M23_OFFSET == 56);
  assert!(crate::native::havok::common::base::math::matrix::hkMatrix4f::M33_OFFSET == 60);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::math::matrix::hkRotationf>() == 48);
  assert!(align_of::<crate::native::havok::common::base::math::matrix::hkRotationf>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::math::matrix::hkRotationf,
      hk_matrix3f
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::math::matrix::hkTransformf>() == 64);
  assert!(align_of::<crate::native::havok::common::base::math::matrix::hkTransformf>() == 4);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::math::matrix::hkTransformf, rotation) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::math::matrix::hkTransformf,
      translation
    ) == 48
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::math::qs_transform::hkQsTransformf>() == 48);
  assert!(align_of::<crate::native::havok::common::base::math::qs_transform::hkQsTransformf>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
      translation
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
      rotation
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
      scale
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::math::quaternion::hkQuaternionf>() == 16);
  assert!(align_of::<crate::native::havok::common::base::math::quaternion::hkQuaternionf>() == 4);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::math::quaternion::hkQuaternionf, x) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::math::quaternion::hkQuaternionf, y) == 4);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::math::quaternion::hkQuaternionf, z) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::math::quaternion::hkQuaternionf, w) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::math::vector::hkSimdFloat32>() == 16);
  assert!(align_of::<crate::native::havok::common::base::math::vector::hkSimdFloat32>() == 1);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::math::vector::hkSimdFloat32, _f32) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::math::vector::hkVector4f>() == 16);
  assert!(align_of::<crate::native::havok::common::base::math::vector::hkVector4f>() == 4);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::math::vector::hkVector4f, x) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::math::vector::hkVector4f, y) == 4);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::math::vector::hkVector4f, z) == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::math::vector::hkVector4f, w) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::object::hkBaseObject>() == 8);
  assert!(align_of::<crate::native::havok::common::base::object::hkBaseObject>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::object::hkBaseObject, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::object::hkReferencedObject>() == 16);
  assert!(align_of::<crate::native::havok::common::base::object::hkReferencedObject>() == 8);
  assert!(crate::native::havok::common::base::object::hkReferencedObject::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::common::base::object::hkReferencedObject::HK_BASE_OBJECT_OFFSET == 0);
  assert!(crate::native::havok::common::base::object::hkReferencedObject::MEM_SIZE_AND_REF_COUNT_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::havok::common::base::object::hk_base_object_members::hkBaseObjectVirtualTable>() == 8
  );
  assert!(
    align_of::<crate::native::havok::common::base::object::hk_base_object_members::hkBaseObjectVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::object::hk_base_object_members::hkBaseObjectVirtualTable,
      virt_dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable>(
    ) == 8
  );
  assert!(
    align_of::<crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable,
      virt_dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::reflection::hkClass>() == 1);
  assert!(align_of::<crate::native::havok::common::base::reflection::hkClass>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::reflection::registry::hkClassNameRegistry>() == 40);
  assert!(align_of::<crate::native::havok::common::base::reflection::registry::hkClassNameRegistry>() == 8);
  assert!(crate::native::havok::common::base::reflection::registry::hkClassNameRegistry::VIRTUAL_TABLE_OFFSET == 0);
  assert!(
    crate::native::havok::common::base::reflection::registry::hkClassNameRegistry::HK_REFERENCED_OBJECT_OFFSET == 0
  );
  assert!(crate::native::havok::common::base::reflection::registry::hkClassNameRegistry::NAME_OFFSET == 16);
  assert!(crate::native::havok::common::base::reflection::registry::hkClassNameRegistry::CLASSES_OFFSET == 24);
  assert!(crate::native::havok::common::base::reflection::registry::hkClassNameRegistry::CLASS_VERSION_OFFSET == 32);
  assert!(crate::native::havok::common::base::reflection::registry::hkClassNameRegistry::READY_OFFSET == 36);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::reflection::registry::hkTypeInfoRegistry>() == 48);
  assert!(align_of::<crate::native::havok::common::base::reflection::registry::hkTypeInfoRegistry>() == 8);
  assert!(crate::native::havok::common::base::reflection::registry::hkTypeInfoRegistry::VIRTUAL_TABLE_OFFSET == 0);
  assert!(
    crate::native::havok::common::base::reflection::registry::hkTypeInfoRegistry::HK_REFERENCED_OBJECT_OFFSET == 0
  );
  assert!(crate::native::havok::common::base::reflection::registry::hkTypeInfoRegistry::FINISH_FLAG_OFFSET == 40);
  assert!(
    crate::native::havok::common::base::reflection::registry::hkTypeInfoRegistry::INFORM_MEMORY_TRACKER_OFFSET == 44
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::reflection::registry::hk_class_name_registry_members::hkClassNameRegistryVirtualTable>() == 48);
  assert!(align_of::<crate::native::havok::common::base::reflection::registry::hk_class_name_registry_members::hkClassNameRegistryVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::reflection::registry::hk_class_name_registry_members::hkClassNameRegistryVirtualTable, virt_dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::reflection::registry::hk_class_name_registry_members::hkClassNameRegistryVirtualTable, get_class_by_name) == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::reflection::registry::hk_type_info_registry_members::hkTypeInfoRegistryVirtualTable>() == 8);
  assert!(align_of::<crate::native::havok::common::base::reflection::registry::hk_type_info_registry_members::hkTypeInfoRegistryVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::reflection::registry::hk_type_info_registry_members::hkTypeInfoRegistryVirtualTable, virt_dtor) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::system::io::i_stream::hkIstream>() == 24);
  assert!(align_of::<crate::native::havok::common::base::system::io::i_stream::hkIstream>() == 8);
  assert!(crate::native::havok::common::base::system::io::i_stream::hkIstream::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::common::base::system::io::i_stream::hkIstream::HK_REFERENCED_OBJECT_OFFSET == 0);
  assert!(crate::native::havok::common::base::system::io::i_stream::hkIstream::STREAM_READER_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::havok::common::base::system::io::i_stream::hk_istream_members::hkIstreamVirtualTable>() ==
      8
  );
  assert!(
    align_of::<crate::native::havok::common::base::system::io::i_stream::hk_istream_members::hkIstreamVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::system::io::i_stream::hk_istream_members::hkIstreamVirtualTable,
      virt_dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::system::io::o_stream::hkOstream>() == 24);
  assert!(align_of::<crate::native::havok::common::base::system::io::o_stream::hkOstream>() == 8);
  assert!(crate::native::havok::common::base::system::io::o_stream::hkOstream::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::common::base::system::io::o_stream::hkOstream::HK_REFERENCED_OBJECT_OFFSET == 0);
  assert!(crate::native::havok::common::base::system::io::o_stream::hkOstream::STREAM_WRITER_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::havok::common::base::system::io::o_stream::hk_ostream_members::hkOstreamVirtualTable>() ==
      8
  );
  assert!(
    align_of::<crate::native::havok::common::base::system::io::o_stream::hk_ostream_members::hkOstreamVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::system::io::o_stream::hk_ostream_members::hkOstreamVirtualTable,
      virt_dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::system::io::reader::hkStreamReader>() == 1);
  assert!(align_of::<crate::native::havok::common::base::system::io::reader::hkStreamReader>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::system::io::writer::hkStreamWriter>() == 16);
  assert!(align_of::<crate::native::havok::common::base::system::io::writer::hkStreamWriter>() == 8);
  assert!(crate::native::havok::common::base::system::io::writer::hkStreamWriter::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::common::base::system::io::writer::hkStreamWriter::HK_REFERENCED_OBJECT_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::havok::common::base::system::io::writer::hk_stream_writer_members::hkStreamWriterVirtualTable
    >() ==
      8
  );
  assert!(
    align_of::<
      crate::native::havok::common::base::system::io::writer::hk_stream_writer_members::hkStreamWriterVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::system::io::writer::hk_stream_writer_members::hkStreamWriterVirtualTable,
      virt_dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::thread::job_queue::hkJob>() == 8);
  assert!(align_of::<crate::native::havok::common::base::thread::job_queue::hkJob>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::thread::job_queue::hkJob,
      job_sub_type
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::havok::common::base::thread::job_queue::hkJob, job_type) == 1);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::thread::job_queue::hkJob, spu_type) == 2);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::thread::job_queue::hkJob, size) == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::thread::job_queue::hkJob,
      thread_affinity
    ) == 6
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::geometry::hkAabb>() == 32);
  assert!(align_of::<crate::native::havok::common::base::types::geometry::hkAabb>() == 4);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::geometry::hkAabb, min) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::geometry::hkAabb, max) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::geometry::local_frame::hkLocalFrame>() == 16);
  assert!(align_of::<crate::native::havok::common::base::types::geometry::local_frame::hkLocalFrame>() == 8);
  assert!(crate::native::havok::common::base::types::geometry::local_frame::hkLocalFrame::VIRTUAL_TABLE_OFFSET == 0);
  assert!(
    crate::native::havok::common::base::types::geometry::local_frame::hkLocalFrame::HK_REFERENCED_OBJECT_OFFSET == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::geometry::local_frame::hk_local_frame_members::hkLocalFrameVirtualTable>() == 8);
  assert!(align_of::<crate::native::havok::common::base::types::geometry::local_frame::hk_local_frame_members::hkLocalFrameVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::geometry::local_frame::hk_local_frame_members::hkLocalFrameVirtualTable, virt_dtor) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_animation_animation_hkaanimationbinding_blendhintenum__sbyte>() == 1);
  assert!(align_of::<crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_animation_animation_hkaanimationbinding_blendhintenum__sbyte>() == 1);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_animation_animation_hkaanimationbinding_blendhintenum__sbyte, storage) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_mappingtype__int>() == 4);
  assert!(align_of::<crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_mappingtype__int>() == 4);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_mappingtype__int, storage) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_base_thread_jobqueue_hkjob_hkjobsputype__byte>() == 1);
  assert!(align_of::<crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_base_thread_jobqueue_hkjob_hkjobsputype__byte>() == 1);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_base_thread_jobqueue_hkjob_hkjobsputype__byte, storage) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_base_thread_jobqueue_hkjob_hkjobtype__byte>() == 1);
  assert!(align_of::<crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_base_thread_jobqueue_hkjob_hkjobtype__byte>() == 1);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_base_thread_jobqueue_hkjob_hkjobtype__byte, storage) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_errordetails_errorid__int>() == 4);
  assert!(align_of::<crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_errordetails_errorid__int>() == 4);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_errordetails_errorid__int, storage) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkFlags__ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob_singleanimation_sampleflags__int>() == 4);
  assert!(align_of::<crate::native::havok::common::base::types::hkFlags__ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob_singleanimation_sampleflags__int>() == 4);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkFlags__ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob_singleanimation_sampleflags__int, storage) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkFlags__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_loadoptionbits__int>() == 4);
  assert!(align_of::<crate::native::havok::common::base::types::hkFlags__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_loadoptionbits__int>() == 4);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkFlags__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_loadoptionbits__int, storage) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkFlags__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_saveoptionbits__int>() == 4);
  assert!(align_of::<crate::native::havok::common::base::types::hkFlags__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_saveoptionbits__int>() == 4);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkFlags__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_saveoptionbits__int, storage) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_animation_hkaanimation
    >() ==
      8
  );
  assert!(
    align_of::<
      crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_animation_hkaanimation
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_animation_hkaanimation,
      ptr
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_animation_hkaanimationbinding>() == 8);
  assert!(align_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_animation_hkaanimationbinding>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_animation_hkaanimationbinding, ptr) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding>() == 8);
  assert!(align_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding, ptr) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_motion_hkaanimatedreferenceframe>() == 8);
  assert!(align_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_motion_hkaanimatedreferenceframe>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_motion_hkaanimatedreferenceframe, ptr) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_rig_hkaboneattachment
    >() ==
      8
  );
  assert!(
    align_of::<
      crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_rig_hkaboneattachment
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_rig_hkaboneattachment,
      ptr
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_rig_hkaskeleton>(
    ) == 8
  );
  assert!(
    align_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_rig_hkaskeleton>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_rig_hkaskeleton,
      ptr
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_base_object_hkreferencedobject>() == 8);
  assert!(align_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_base_object_hkreferencedobject>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_base_object_hkreferencedobject, ptr) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_base_system_io_reader_hkstreamreader>() == 8);
  assert!(align_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_base_system_io_reader_hkstreamreader>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_base_system_io_reader_hkstreamreader, ptr) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_base_system_io_writer_hkstreamwriter>() == 8);
  assert!(align_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_base_system_io_writer_hkstreamwriter>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_base_system_io_writer_hkstreamwriter, ptr) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_base_types_geometry_localframe_hklocalframe>() == 8);
  assert!(align_of::<crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_base_types_geometry_localframe_hklocalframe>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_base_types_geometry_localframe_hklocalframe, ptr) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_scenedata_mesh_hkxmesh
    >() ==
      8
  );
  assert!(
    align_of::<
      crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_scenedata_mesh_hkxmesh
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_scenedata_mesh_hkxmesh,
      ptr
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkRefVariant>() == 8);
  assert!(align_of::<crate::native::havok::common::base::types::hkRefVariant>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkRefVariant, hk_ref_ptr) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::base::types::hkResult>() == 4);
  assert!(align_of::<crate::native::havok::common::base::types::hkResult>() == 4);
  assert!(core::mem::offset_of!(crate::native::havok::common::base::types::hkResult, result) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::scene_data::mesh::hkxMesh>() == 16);
  assert!(align_of::<crate::native::havok::common::scene_data::mesh::hkxMesh>() == 8);
  assert!(crate::native::havok::common::scene_data::mesh::hkxMesh::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::common::scene_data::mesh::hkxMesh::HK_REFERENCED_OBJECT_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::scene_data::mesh::hkx_mesh_members::hkxMeshVirtualTable>() == 8);
  assert!(align_of::<crate::native::havok::common::scene_data::mesh::hkx_mesh_members::hkxMeshVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::scene_data::mesh::hkx_mesh_members::hkxMeshVirtualTable,
      virt_dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::serialize::resource::hkResource>() == 16);
  assert!(align_of::<crate::native::havok::common::serialize::resource::hkResource>() == 8);
  assert!(crate::native::havok::common::serialize::resource::hkResource::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::common::serialize::resource::hkResource::HK_REFERENCED_OBJECT_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::havok::common::serialize::resource::hk_resource_members::hkResourceVirtualTable>() == 64
  );
  assert!(
    align_of::<crate::native::havok::common::serialize::resource::hk_resource_members::hkResourceVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::serialize::resource::hk_resource_members::hkResourceVirtualTable,
      virt_dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::serialize::resource::hk_resource_members::hkResourceVirtualTable,
      get_contents_pointer
    ) == 56
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry>() == 16);
  assert!(align_of::<crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry>() == 8);
  assert!(crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry::HK_REFERENCED_OBJECT_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::serialize::util::hkLoader>() == 32);
  assert!(align_of::<crate::native::havok::common::serialize::util::hkLoader>() == 8);
  assert!(crate::native::havok::common::serialize::util::hkLoader::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::havok::common::serialize::util::hkLoader::HK_REFERENCED_OBJECT_OFFSET == 0);
  assert!(crate::native::havok::common::serialize::util::hkLoader::LOADED_DATA_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::serialize::util::hkRootLevelContainer>() == 16);
  assert!(align_of::<crate::native::havok::common::serialize::util::hkRootLevelContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::serialize::util::hkRootLevelContainer,
      named_variants
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::serialize::util::hkSerializeUtil>() == 1);
  assert!(align_of::<crate::native::havok::common::serialize::util::hkSerializeUtil>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::serialize::util::hk_builtin_type_registry_members::hkBuiltinTypeRegistryVirtualTable>() == 48);
  assert!(align_of::<crate::native::havok::common::serialize::util::hk_builtin_type_registry_members::hkBuiltinTypeRegistryVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::havok::common::serialize::util::hk_builtin_type_registry_members::hkBuiltinTypeRegistryVirtualTable, virt_dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::havok::common::serialize::util::hk_builtin_type_registry_members::hkBuiltinTypeRegistryVirtualTable, get_type_info_registry) == 32);
  assert!(core::mem::offset_of!(crate::native::havok::common::serialize::util::hk_builtin_type_registry_members::hkBuiltinTypeRegistryVirtualTable, get_class_name_registry) == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::serialize::util::hk_loader_members::hkLoaderVirtualTable>() == 8);
  assert!(align_of::<crate::native::havok::common::serialize::util::hk_loader_members::hkLoaderVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::serialize::util::hk_loader_members::hkLoaderVirtualTable,
      virt_dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::havok::common::serialize::util::hk_root_level_container_members::NamedVariant>() == 24
  );
  assert!(
    align_of::<crate::native::havok::common::serialize::util::hk_root_level_container_members::NamedVariant>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::serialize::util::hk_root_level_container_members::NamedVariant,
      name
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::serialize::util::hk_root_level_container_members::NamedVariant,
      class_name
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::serialize::util::hk_root_level_container_members::NamedVariant,
      variant
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails>() == 16);
  assert!(align_of::<crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails,
      id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails,
      default_message
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions>() == 24);
  assert!(align_of::<crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions,
      flags
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions,
      class_name_registry
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions,
      type_info_registry
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::havok::common::serialize::util::hk_serialize_util_members::SaveOptions>() == 4);
  assert!(align_of::<crate::native::havok::common::serialize::util::hk_serialize_util_members::SaveOptions>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::havok::common::serialize::util::hk_serialize_util_members::SaveOptions,
      flags
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::interop::Pointer__byte>() == 8);
  assert!(align_of::<crate::native::interop::Pointer__byte>() == 8);
  assert!(core::mem::offset_of!(crate::native::interop::Pointer__byte, _value_k_backing_field) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_camera>() == 8);
  assert!(align_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_camera>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_camera,
      _value_k_backing_field
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_character_battlechara>() == 8
  );
  assert!(
    align_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_character_battlechara>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_character_battlechara,
      _value_k_backing_field
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_contentinventoryprovider>() == 8
  );
  assert!(
    align_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_contentinventoryprovider>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_contentinventoryprovider,
      _value_k_backing_field
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_director>() == 8);
  assert!(align_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_director>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_director,
      _value_k_backing_field
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_eventhandler>() == 8);
  assert!(align_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_eventhandler>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_eventhandler,
      _value_k_backing_field
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_eventscenetaskinterface>() ==
      8
  );
  assert!(
    align_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_eventscenetaskinterface>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_eventscenetaskinterface,
      _value_k_backing_field
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_luaactor>() == 8);
  assert!(align_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_luaactor>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_luaactor,
      _value_k_backing_field
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_questeventhandler>() == 8
  );
  assert!(
    align_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_questeventhandler>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_event_questeventhandler,
      _value_k_backing_field
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_fate_fatecontext>() == 8);
  assert!(align_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_fate_fatecontext>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_fate_fatecontext,
      _value_k_backing_field
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_housingfurniture>() == 8);
  assert!(align_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_housingfurniture>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_housingfurniture,
      _value_k_backing_field
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_housingworkshopsubmersiblesubdata>(
    ) == 8
  );
  assert!(
    align_of::<crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_housingworkshopsubmersiblesubdata>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_housingworkshopsubmersiblesubdata,
      _value_k_backing_field
    ) == 0
  );
};
