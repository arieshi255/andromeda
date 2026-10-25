#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod localize_members;
pub mod macro_decoder_members;
pub mod macro_encoder_members;
pub mod text_checker_members;
pub mod text_module_interface_members;
pub mod text_module_members;
include!("localize.rs");
include!("macro_decoder.rs");
include!("macro_encoder.rs");
include!("referenced_utf8_string.rs");
include!("text_checker.rs");
include!("text_module.rs");
include!("text_module_interface.rs");
include!("text_parameter.rs");
