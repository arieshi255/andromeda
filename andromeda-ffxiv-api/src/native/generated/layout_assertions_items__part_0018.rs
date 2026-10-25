use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::attach_members::Attachment>() == 88);
  assert!(align_of::<crate::native::client::graphics::scene::attach_members::Attachment>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::attach_members::Attachment,
      bone_index_mask
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::attach_members::Attachment,
      child_transform
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable>() == 240);
  assert!(align_of::<crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      cleanup_render
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      get_object_type
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      update_render
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      update_culling
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      update_transforms
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      update_materials
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      compute_sphere_bounds
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      compute_axis_aligned_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      compute_oriented_bounds
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      hit_test_bounds
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      hit_test_bounds_no_output
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      get_attach_bone_world_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      get_attach_bone_world_location
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      get_attach_bone_local_location
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      has_attach_bone
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      set_transparency
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      get_transparency
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      set_target_status
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable,
      get_target_status
    ) == 232
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::camera_members::CameraVirtualTable>() == 40);
  assert!(align_of::<crate::native::client::graphics::scene::camera_members::CameraVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::camera_members::CameraVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::camera_members::CameraVirtualTable,
      cleanup_render
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::camera_members::CameraVirtualTable,
      get_object_type
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::camera_members::CameraVirtualTable,
      update_render
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable>() == 888
  );
  assert!(align_of::<crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      cleanup_render
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      get_object_type
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      update_render
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      update_culling
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      update_transforms
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      update_materials
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      compute_sphere_bounds
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      compute_axis_aligned_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      compute_oriented_bounds
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      hit_test_bounds
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      hit_test_bounds_no_output
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      get_attach_bone_world_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      get_attach_bone_world_location
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      get_attach_bone_local_location
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      has_attach_bone
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      set_transparency
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      get_transparency
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      set_target_status
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      get_target_status
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      get_model_type
    ) == 400
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      load_slot
    ) == 448
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      on_render_model
    ) == 504
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      on_render_material
    ) == 512
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      set_equipment_slot_model
    ) == 552
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      set_glasses_slot_model
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      get_equipment_slot_model
    ) == 568
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      get_glasses_slot_model
    ) == 576
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_root_path
    ) == 600
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_sklb_path
    ) == 608
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_mdl_path
    ) == 616
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_skp_path
    ) == 624
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_phyb_path
    ) == 632
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_kdb_path
    ) == 640
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_bnm_b_path
    ) == 656
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_pap_path
    ) == 672
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_tmb_path
    ) == 680
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_material_pap_path
    ) == 696
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_imc_path
    ) == 712
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_mtrl_path
    ) == 720
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_skin_mtrl_path
    ) == 728
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_decal_path
    ) == 736
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_vfx_path
    ) == 744
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      resolve_eid_path
    ) == 752
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      get_dye_for_slot
    ) == 760
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      create_deformer
    ) == 808
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      create_render_model
    ) == 816
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      is_free_company_crest_visible_on_slot
    ) == 864
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      set_free_company_crest_visible_on_slot
    ) == 872
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable,
      set_free_company_crest
    ) == 880
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::scene::character_base_members::SkeletonAnimationContainer>() == 256
  );
  assert!(
    align_of::<crate::native::client::graphics::scene::character_base_members::SkeletonAnimationContainer>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::SkeletonAnimationContainer,
      partial_skeleton
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::SkeletonAnimationContainer,
      pap_vector1
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::SkeletonAnimationContainer,
      pap_vector2
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::SkeletonAnimationContainer,
      pap_vector3
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::SkeletonAnimationContainer,
      animation_exchange_table
    ) == 248
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::character_base_members::SlotStagingArea>() == 224);
  assert!(align_of::<crate::native::client::graphics::scene::character_base_members::SlotStagingArea>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::SlotStagingArea,
      model_resource_handle
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::SlotStagingArea,
      _material_resource_handles
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::SlotStagingArea,
      skin_material_resource_handle
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::character_base_members::SlotStagingArea,
      flags
    ) == 208
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable>() == 240);
  assert!(align_of::<crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      cleanup_render
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      get_object_type
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      update_render
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      update_culling
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      update_transforms
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      update_materials
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      compute_sphere_bounds
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      compute_axis_aligned_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      compute_oriented_bounds
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      hit_test_bounds
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      hit_test_bounds_no_output
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      get_attach_bone_world_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      get_attach_bone_world_location
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      get_attach_bone_local_location
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      has_attach_bone
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      set_transparency
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      get_transparency
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      set_target_status
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::culling_box_members::CullingBoxVirtualTable,
      get_target_status
    ) == 232
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::decal_members::DecalVirtualTable>() == 240);
  assert!(align_of::<crate::native::client::graphics::scene::decal_members::DecalVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      cleanup_render
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      get_object_type
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      update_render
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      update_culling
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      update_transforms
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      update_materials
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      compute_sphere_bounds
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      compute_axis_aligned_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      compute_oriented_bounds
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      hit_test_bounds
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      hit_test_bounds_no_output
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      get_attach_bone_world_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      get_attach_bone_world_location
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      get_attach_bone_local_location
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      has_attach_bone
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      set_transparency
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      get_transparency
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      set_target_status
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::decal_members::DecalVirtualTable,
      get_target_status
    ) == 232
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable>() == 888);
  assert!(align_of::<crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      cleanup_render
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      get_object_type
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      update_render
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      update_culling
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      update_transforms
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      update_materials
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      compute_sphere_bounds
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      compute_axis_aligned_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      compute_oriented_bounds
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      hit_test_bounds
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      hit_test_bounds_no_output
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      get_attach_bone_world_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      get_attach_bone_world_location
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      get_attach_bone_local_location
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      has_attach_bone
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      set_transparency
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      get_transparency
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      set_target_status
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      get_target_status
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      get_model_type
    ) == 400
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      load_slot
    ) == 448
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      on_render_model
    ) == 504
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      on_render_material
    ) == 512
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      set_equipment_slot_model
    ) == 552
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      set_glasses_slot_model
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      get_equipment_slot_model
    ) == 568
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      get_glasses_slot_model
    ) == 576
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_root_path
    ) == 600
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_sklb_path
    ) == 608
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_mdl_path
    ) == 616
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_skp_path
    ) == 624
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_phyb_path
    ) == 632
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_kdb_path
    ) == 640
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_bnm_b_path
    ) == 656
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_pap_path
    ) == 672
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_tmb_path
    ) == 680
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_material_pap_path
    ) == 696
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_imc_path
    ) == 712
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_mtrl_path
    ) == 720
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_skin_mtrl_path
    ) == 728
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_decal_path
    ) == 736
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_vfx_path
    ) == 744
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      resolve_eid_path
    ) == 752
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      get_dye_for_slot
    ) == 760
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      create_deformer
    ) == 808
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      create_render_model
    ) == 816
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      is_free_company_crest_visible_on_slot
    ) == 864
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      set_free_company_crest_visible_on_slot
    ) == 872
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable,
      set_free_company_crest
    ) == 880
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable>() == 240);
  assert!(align_of::<crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      cleanup_render
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      get_object_type
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      update_render
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      update_culling
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      update_transforms
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      update_materials
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      compute_sphere_bounds
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      compute_axis_aligned_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      compute_oriented_bounds
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      hit_test_bounds
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      hit_test_bounds_no_output
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      get_attach_bone_world_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      get_attach_bone_world_location
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      get_attach_bone_local_location
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      has_attach_bone
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      set_transparency
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      get_transparency
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      set_target_status
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable,
      get_target_status
    ) == 232
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable>() == 240);
  assert!(align_of::<crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      cleanup_render
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      get_object_type
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      update_render
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      update_culling
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      update_transforms
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      update_materials
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      compute_sphere_bounds
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      compute_axis_aligned_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      compute_oriented_bounds
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      hit_test_bounds
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      hit_test_bounds_no_output
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      get_attach_bone_world_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      get_attach_bone_world_location
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      get_attach_bone_local_location
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      has_attach_bone
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      set_transparency
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      get_transparency
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      set_target_status
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_location_members::EnvLocationVirtualTable,
      get_target_status
    ) == 232
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable>() == 240);
  assert!(align_of::<crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      cleanup_render
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      get_object_type
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      update_render
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      update_culling
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      update_transforms
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      update_materials
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      compute_sphere_bounds
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      compute_axis_aligned_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      compute_oriented_bounds
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      hit_test_bounds
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      hit_test_bounds_no_output
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      get_attach_bone_world_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      get_attach_bone_world_location
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      get_attach_bone_local_location
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      has_attach_bone
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      set_transparency
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      get_transparency
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      set_target_status
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::env_space_members::EnvSpaceVirtualTable,
      get_target_status
    ) == 232
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::human_members::DrawData>() == 128);
  assert!(align_of::<crate::native::client::graphics::scene::human_members::DrawData>() == 2);
  assert!(crate::native::client::graphics::scene::human_members::DrawData::CUSTOMIZE_DATA_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::human_members::DrawData::ANIMATION_VARIANT_OFFSET == 26);
  assert!(crate::native::client::graphics::scene::human_members::DrawData::UNK1E_OFFSET == 30);
  assert!(crate::native::client::graphics::scene::human_members::DrawData::_EQUIPMENTS_OFFSET == 32);
  assert!(crate::native::client::graphics::scene::human_members::DrawData::_GLASSES_OFFSET == 112);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::human_members::HumanVirtualTable>() == 888);
  assert!(align_of::<crate::native::client::graphics::scene::human_members::HumanVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      cleanup_render
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      get_object_type
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      update_render
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      update_culling
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      update_transforms
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      update_materials
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      compute_sphere_bounds
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      compute_axis_aligned_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      compute_oriented_bounds
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      hit_test_bounds
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      hit_test_bounds_no_output
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      get_attach_bone_world_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      get_attach_bone_world_location
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      get_attach_bone_local_location
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      has_attach_bone
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      set_transparency
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      get_transparency
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      set_target_status
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      get_target_status
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      get_model_type
    ) == 400
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      load_slot
    ) == 448
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      on_render_model
    ) == 504
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      on_render_material
    ) == 512
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      set_equipment_slot_model
    ) == 552
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      set_glasses_slot_model
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      get_equipment_slot_model
    ) == 568
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      get_glasses_slot_model
    ) == 576
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_root_path
    ) == 600
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_sklb_path
    ) == 608
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_mdl_path
    ) == 616
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_skp_path
    ) == 624
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_phyb_path
    ) == 632
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_kdb_path
    ) == 640
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_bnm_b_path
    ) == 656
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_pap_path
    ) == 672
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_tmb_path
    ) == 680
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_material_pap_path
    ) == 696
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_imc_path
    ) == 712
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_mtrl_path
    ) == 720
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_skin_mtrl_path
    ) == 728
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_decal_path
    ) == 736
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_vfx_path
    ) == 744
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      resolve_eid_path
    ) == 752
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      get_dye_for_slot
    ) == 760
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      create_deformer
    ) == 808
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      create_render_model
    ) == 816
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      is_free_company_crest_visible_on_slot
    ) == 864
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      set_free_company_crest_visible_on_slot
    ) == 872
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::human_members::HumanVirtualTable,
      set_free_company_crest
    ) == 880
  );
};
