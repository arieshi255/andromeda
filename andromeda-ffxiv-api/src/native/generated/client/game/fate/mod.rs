#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod fate_context_members;
pub mod fate_director_members;
pub mod fate_manager_members;
include!("fate_context.rs");
include!("fate_director.rs");
include!("fate_manager.rs");
