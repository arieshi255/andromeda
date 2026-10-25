#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod control;
pub mod hka_animated_skeleton_members;
pub mod multithreaded;
pub mod sample_and_blend;
include!("hka_animated_skeleton.rs");
