use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::layout_engine::layer::path_layout_instance_members::ControlPointData>() == 112
  );
  assert!(
    align_of::<crate::native::client::layout_engine::layer::path_layout_instance_members::ControlPointData>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::ControlPointData,
      unk16
    ) == 22
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::ControlPointData,
      control_points
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::ControlPointData,
      count
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::ControlPointData,
      unk22
    ) == 34
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::ControlPointData,
      transform
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::ControlPointData,
      unk6c
    ) == 108
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable>(
    ) == 600
  );
  assert!(
    align_of::<crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      init
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      deinit
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      set_properties
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      set_layer
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_size_of
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_primary_path
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_sphere_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_translation
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_rotation
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_scale
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      set_transform
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      have_primary
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      is_primary_loaded
    ) == 176
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_graphics
    ) == 184
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_graphics2
    ) == 192
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      set_graphics
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      create_primary
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      destroy_primary
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      have_secondary
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      is_collider_loaded
    ) == 240
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_secondary_path
    ) == 248
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      create_secondary
    ) == 256
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      destroy_secondary
    ) == 264
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_collider
    ) == 272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_collider2
    ) == 280
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      is_collider_active
    ) == 288
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      set_collider_active
    ) == 296
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      update_collider
    ) == 304
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_color
    ) == 360
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      set_color
    ) == 368
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      want_to_be_active
    ) == 440
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      apply_stain
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      set_active
    ) == 504
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_translation_impl
    ) == 512
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      set_translation_impl
    ) == 520
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_rotation_impl
    ) == 528
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      set_rotation_impl
    ) == 536
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_scale_impl
    ) == 544
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      set_scale_impl
    ) == 552
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_transform_impl
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      set_transform_impl
    ) == 568
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_bounding_sphere_impl
    ) == 576
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_axis_aligned_bounds_impl
    ) == 584
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable,
      get_oriented_bounds_impl
    ) == 592
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::path_layout_instance_members::control_point_data_members::ControlPoint>() == 16);
  assert!(align_of::<crate::native::client::layout_engine::layer::path_layout_instance_members::control_point_data_members::ControlPoint>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::path_layout_instance_members::control_point_data_members::ControlPoint, position) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::path_layout_instance_members::control_point_data_members::ControlPoint, id) == 12);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::path_layout_instance_members::control_point_data_members::ControlPoint, select) == 14);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable>() == 600);
  assert!(align_of::<crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable>() == 600);
  assert!(align_of::<crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::position_marker_layout_instance_members::PositionMarkerLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable>() == 632);
  assert!(align_of::<crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::prefetch_range_layout_instance_members::PrefetchRangeLayoutInstanceVirtualTable, get_layer_mask) == 624);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable>() == 600);
  assert!(align_of::<crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable
    >() ==
      600
  );
  assert!(
    align_of::<
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      init
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      deinit
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      set_properties
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      set_layer
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_size_of
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_primary_path
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_sphere_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_translation
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_rotation
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_scale
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      set_transform
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      have_primary
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      is_primary_loaded
    ) == 176
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_graphics
    ) == 184
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_graphics2
    ) == 192
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      set_graphics
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      create_primary
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      destroy_primary
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      have_secondary
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      is_collider_loaded
    ) == 240
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_secondary_path
    ) == 248
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      create_secondary
    ) == 256
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      destroy_secondary
    ) == 264
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_collider
    ) == 272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_collider2
    ) == 280
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      is_collider_active
    ) == 288
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      set_collider_active
    ) == 296
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      update_collider
    ) == 304
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_color
    ) == 360
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      set_color
    ) == 368
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      want_to_be_active
    ) == 440
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      apply_stain
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      set_active
    ) == 504
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_translation_impl
    ) == 512
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      set_translation_impl
    ) == 520
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_rotation_impl
    ) == 528
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      set_rotation_impl
    ) == 536
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_scale_impl
    ) == 544
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      set_scale_impl
    ) == 552
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_transform_impl
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      set_transform_impl
    ) == 568
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_bounding_sphere_impl
    ) == 576
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_axis_aligned_bounds_impl
    ) == 584
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable,
      get_oriented_bounds_impl
    ) == 592
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable>() == 600);
  assert!(align_of::<crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::server_path_layout_instance_members::ServerPathLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable>() == 632);
  assert!(align_of::<crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable, get_layer_mask) == 624);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable
    >() ==
      600
  );
  assert!(
    align_of::<
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      init
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      deinit
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      set_properties
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      set_layer
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_size_of
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_primary_path
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_sphere_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_translation
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_rotation
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_scale
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      set_transform
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      have_primary
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      is_primary_loaded
    ) == 176
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_graphics
    ) == 184
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_graphics2
    ) == 192
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      set_graphics
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      create_primary
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      destroy_primary
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      have_secondary
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      is_collider_loaded
    ) == 240
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_secondary_path
    ) == 248
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      create_secondary
    ) == 256
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      destroy_secondary
    ) == 264
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_collider
    ) == 272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_collider2
    ) == 280
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      is_collider_active
    ) == 288
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      set_collider_active
    ) == 296
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      update_collider
    ) == 304
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_color
    ) == 360
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      set_color
    ) == 368
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      want_to_be_active
    ) == 440
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      apply_stain
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      set_active
    ) == 504
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_translation_impl
    ) == 512
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      set_translation_impl
    ) == 520
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_rotation_impl
    ) == 528
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      set_rotation_impl
    ) == 536
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_scale_impl
    ) == 544
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      set_scale_impl
    ) == 552
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_transform_impl
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      set_transform_impl
    ) == 568
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_bounding_sphere_impl
    ) == 576
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_axis_aligned_bounds_impl
    ) == 584
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::sound_layout_instance_members::SoundLayoutInstanceVirtualTable,
      get_oriented_bounds_impl
    ) == 592
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable>() == 600);
  assert!(align_of::<crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::sphere_cast_range_layout_instance_members::SphereCastRangeLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable>() == 600);
  assert!(align_of::<crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::target_marker_layout_instance_members::TargetMarkerLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable
    >() ==
      600
  );
  assert!(
    align_of::<
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      init
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      deinit
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      set_properties
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      set_layer
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_size_of
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_primary_path
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_sphere_bounds
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_translation
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_rotation
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_scale
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_transform
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      set_transform
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      have_primary
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      is_primary_loaded
    ) == 176
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_graphics
    ) == 184
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_graphics2
    ) == 192
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      set_graphics
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      create_primary
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      destroy_primary
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      have_secondary
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      is_collider_loaded
    ) == 240
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_secondary_path
    ) == 248
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      create_secondary
    ) == 256
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      destroy_secondary
    ) == 264
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_collider
    ) == 272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_collider2
    ) == 280
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      is_collider_active
    ) == 288
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      set_collider_active
    ) == 296
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      update_collider
    ) == 304
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_color
    ) == 360
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      set_color
    ) == 368
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      want_to_be_active
    ) == 440
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      apply_stain
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      set_active
    ) == 504
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_translation_impl
    ) == 512
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      set_translation_impl
    ) == 520
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_rotation_impl
    ) == 528
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      set_rotation_impl
    ) == 536
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_scale_impl
    ) == 544
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      set_scale_impl
    ) == 552
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_transform_impl
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      set_transform_impl
    ) == 568
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_bounding_sphere_impl
    ) == 576
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_axis_aligned_bounds_impl
    ) == 584
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::layout_engine::layer::treasure_layout_instance_members::TreasureLayoutInstanceVirtualTable,
      get_oriented_bounds_impl
    ) == 592
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable>() == 632);
  assert!(align_of::<crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, init) == 8);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, deinit) == 16);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, set_properties) == 32);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, set_layer) == 40);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_size_of) == 48);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_primary_path) == 56);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_sphere_bounds) == 104);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_translation) == 112);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_rotation) == 120);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_scale) == 128);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_transform) == 136);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, set_transform) == 144);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, have_primary) == 168);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, is_primary_loaded) == 176);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_graphics) == 184);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_graphics2) == 192);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, set_graphics) == 200);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, create_primary) == 216);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, destroy_primary) == 224);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, have_secondary) == 232);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, is_collider_loaded) == 240);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_secondary_path) == 248);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, create_secondary) == 256);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, destroy_secondary) == 264);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_collider) == 272);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_collider2) == 280);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, is_collider_active) == 288);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, set_collider_active) == 296);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, update_collider) == 304);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_color) == 360);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, set_color) == 368);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, want_to_be_active) == 440);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, apply_stain) == 464);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, set_active) == 504);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_translation_impl) == 512);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, set_translation_impl) == 520);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_rotation_impl) == 528);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, set_rotation_impl) == 536);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_scale_impl) == 544);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, set_scale_impl) == 552);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_transform_impl) == 560);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, set_transform_impl) == 568);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_bounding_sphere_impl) == 576);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_axis_aligned_bounds_impl) == 584);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_oriented_bounds_impl) == 592);
  assert!(core::mem::offset_of!(crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable, get_layer_mask) == 624);
};
