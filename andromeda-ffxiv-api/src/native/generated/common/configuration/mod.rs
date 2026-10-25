#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod config_base_members;
pub mod config_properties_members;
include!("config_base.rs");
include!("dev_config.rs");
include!("system_config.rs");
