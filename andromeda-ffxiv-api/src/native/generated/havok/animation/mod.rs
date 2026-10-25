#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod animation;
pub mod deform;
pub mod hka_animation_container_members;
pub mod mapper;
pub mod motion;
pub mod playback;
pub mod rig;
include!("hka_animation_container.rs");
