#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod component;
pub mod configuration;
pub mod lua;
pub mod math;
pub mod spinlock_members;
include!("spinlock.rs");
include!("time_point.rs");
