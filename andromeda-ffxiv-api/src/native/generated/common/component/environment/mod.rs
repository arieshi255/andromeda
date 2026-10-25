#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod allocator_interface_members;
pub mod debug_interface_members;
pub mod resource_interface_members;
include!("allocator_interface.rs");
include!("debug_interface.rs");
include!("resource_interface.rs");
