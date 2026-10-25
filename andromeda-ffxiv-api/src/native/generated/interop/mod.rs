#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod direct_input;
pub mod framework;
pub mod generated;
pub mod interop_generator;
pub mod span_extensions_members;
pub mod thread_locals_members;
pub mod x_input;
include!("pointer.rs");
include!("rented_atk_values.rs");
include!("span_extensions.rs");
include!("thread_locals.rs");
