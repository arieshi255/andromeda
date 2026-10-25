#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod hk_base_object_members;
pub mod hk_referenced_object_members;
include!("hk_base_object.rs");
include!("hk_referenced_object.rs");
