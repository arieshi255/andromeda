#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod geometry;
pub mod hk_result_members;
include!("hk_enum.rs");
include!("hk_flags.rs");
include!("hk_ref_ptr.rs");
include!("hk_ref_variant.rs");
include!("hk_result.rs");
