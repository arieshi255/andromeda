#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod scheduler_resource_management_members;
pub mod scheduler_resource_members;
include!("scheduler_resource.rs");
include!("scheduler_resource_management.rs");
