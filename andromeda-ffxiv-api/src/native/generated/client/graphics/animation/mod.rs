#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod animation_controller_handle_members;
pub mod animation_controller_members;
pub mod i_animation_controller_listener_members;
include!("animation_controller.rs");
include!("animation_controller_handle.rs");
include!("animation_resource_handle.rs");
include!("i_animation_controller_listener.rs");
include!("play_animation_params.rs");
