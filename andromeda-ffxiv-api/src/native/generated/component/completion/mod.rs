#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod category_data_members;
pub mod completion_module_members;
include!("category_data.rs");
include!("completion_module.rs");
include!("completion_module_interface.rs");
