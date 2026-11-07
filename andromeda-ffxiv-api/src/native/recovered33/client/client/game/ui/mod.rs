#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod player_status_prefix_members;
pub mod public_instance_prefix_members;
include!("player_status_prefix.rs");
include!("public_instance_prefix.rs");
