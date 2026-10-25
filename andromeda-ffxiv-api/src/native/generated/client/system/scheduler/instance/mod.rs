#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod layout_member_object_members;
pub mod layout_reference_object_members;
pub mod layout_shared_group_object_members;
include!("bg_object.rs");
include!("character_object.rs");
include!("layout_member_object.rs");
include!("layout_reference_object.rs");
include!("layout_shared_group_object.rs");
include!("light_object.rs");
include!("vfx_object.rs");
include!("weapon_object.rs");
