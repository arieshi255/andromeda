#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod auth_session_ticket_response_callback_members;
pub mod floating_gamepad_text_input_dismissed_callback_members;
pub mod gamepad_text_input_dismissed_callback_members;
include!("auth_session_ticket_response_callback.rs");
include!("floating_gamepad_text_input_dismissed_callback.rs");
include!("gamepad_text_input_dismissed_callback.rs");
