#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod shell_command_assist_members;
pub mod shell_command_focus_members;
include!("rapture_shell_module.rs");
include!("shell_command_assist.rs");
include!("shell_command_focus.rs");
