#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod environment;
pub mod file_header_members;
pub mod file_layer_group_analytic_collider_members;
pub mod file_layer_group_instance_bg_part_members;
pub mod file_layer_group_layer_filter_members;
pub mod group;
pub mod housing;
pub mod i_layout_instance_members;
pub mod i_manager_base_members;
pub mod layer;
pub mod layout_manager_members;
pub mod layout_world_members;
pub mod node;
pub mod terrain;
include!("file_format.rs");
include!("i_layout_instance__part_0000.rs");
include!("i_layout_instance__part_0001.rs");
include!("i_manager_base.rs");
include!("layout_manager.rs");
include!("layout_world.rs");
include!("string_table.rs");
