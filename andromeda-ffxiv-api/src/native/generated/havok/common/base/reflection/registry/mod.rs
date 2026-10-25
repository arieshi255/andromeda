#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod hk_class_name_registry_members;
pub mod hk_type_info_registry_members;
include!("hk_class_name_registry.rs");
include!("hk_type_info_registry.rs");
