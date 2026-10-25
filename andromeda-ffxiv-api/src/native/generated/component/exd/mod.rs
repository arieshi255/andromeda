#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod exd_environment_members;
pub mod exd_module_resource_handle_members;
include!("exd_environment.rs");
include!("exd_module.rs");
include!("exd_module_resource_handle.rs");
