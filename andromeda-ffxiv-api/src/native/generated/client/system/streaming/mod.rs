#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod streaming_notifier_members;
pub mod streaming_player_members;
include!("i_streaming_ctrl.rs");
include!("streaming_ctrl.rs");
include!("streaming_notifier.rs");
include!("streaming_player.rs");
include!("texture_renderer.rs");
