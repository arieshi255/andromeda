#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod i_memory_module_members;
pub mod i_memory_space_members;
pub mod regular;
include!("i_memory_module.rs");
include!("i_memory_space.rs");
include!("memory_pool.rs");
