#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod character;
pub mod condition_flags_members;
pub mod game_main_prefix_members;
pub mod group;
pub mod housing_module_prefix_members;
pub mod ui;
include!("condition_flags.rs");
include!("game_main_prefix.rs");
include!("housing_module_prefix.rs");
