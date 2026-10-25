#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod hka_bone_attachment_members;
pub mod hka_pose_members;
pub mod hka_skeleton_members;
include!("hka_bone.rs");
include!("hka_bone_attachment.rs");
include!("hka_pose.rs");
include!("hka_skeleton.rs");
include!("hka_skeleton_utils.rs");
