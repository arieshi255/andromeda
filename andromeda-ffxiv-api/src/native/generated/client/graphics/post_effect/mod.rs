#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod post_effect_color_filter_dark_blend_members;
pub mod post_effect_depth_of_field_coc_lut_members;
pub mod post_effect_manager_members;
pub mod post_effect_part_members;
pub mod post_effect_resources_members;
include!("post_effect_chain.rs");
include!("post_effect_color_filter_dark_blend.rs");
include!("post_effect_depth_of_field_coc_lut.rs");
include!("post_effect_depth_of_field_parameters.rs");
include!("post_effect_manager.rs");
include!("post_effect_part.rs");
include!("post_effect_resources.rs");
include!("post_effect_vignetting_parameters.rs");
