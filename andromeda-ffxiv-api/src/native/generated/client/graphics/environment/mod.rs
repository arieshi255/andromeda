#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod env_manager_members;
include!("env_color_filter_parameters.rs");
include!("env_manager.rs");
include!("env_simulator.rs");
include!("env_sound_state.rs");
include!("env_state.rs");
