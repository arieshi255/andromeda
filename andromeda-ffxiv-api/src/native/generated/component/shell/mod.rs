#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod shell_command_interface_members;
include!("debug_command_interface.rs");
include!("shell_command_interface.rs");
include!("shell_command_module.rs");
include!("shell_commands.rs");
