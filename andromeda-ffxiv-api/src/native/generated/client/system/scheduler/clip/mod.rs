#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod base_clip_members;
pub mod instance_content_text_clip_members;
pub mod shared_group_clip_members;
include!("base_clip.rs");
include!("instance_content_text_clip.rs");
include!("shared_group_clip.rs");
