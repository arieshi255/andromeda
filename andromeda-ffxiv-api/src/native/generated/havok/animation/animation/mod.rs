#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod hka_animation_binding_members;
pub mod hka_animation_members;
pub mod hka_annotation_track_members;
include!("hka_animation.rs");
include!("hka_animation_binding.rs");
include!("hka_annotation_track.rs");
