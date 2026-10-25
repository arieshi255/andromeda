#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod i_sound_data_members;
pub mod sound_data_members;
pub mod sound_manager_members;
include!("i_sound_data.rs");
include!("sound_data.rs");
include!("sound_data_sound_controller.rs");
include!("sound_layout_options.rs");
include!("sound_manager.rs");
