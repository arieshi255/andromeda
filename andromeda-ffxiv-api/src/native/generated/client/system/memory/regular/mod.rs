#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod default_space_members;
pub mod system_allocator_members;
include!("default_space.rs");
include!("system_allocator.rs");
