#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod default;
pub mod hka_animation_control_listener_members;
pub mod hka_animation_control_members;
include!("hka_animation_control.rs");
include!("hka_animation_control_listener.rs");
