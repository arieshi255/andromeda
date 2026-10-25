#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod compute_shader_members;
pub mod device_members;
pub mod domain_shader_members;
pub mod geometry_shader_members;
pub mod hull_shader_members;
pub mod notifier_base_members;
pub mod notifier_members;
pub mod pixel_shader_members;
pub mod pv_shader_members;
pub mod shader_members;
pub mod shader_node_members;
pub mod shader_package_members;
pub mod texture_members;
pub mod vertex_shader_members;
include!("c_vector.rs");
include!("compute_shader.rs");
include!("constant_buffer.rs");
include!("context.rs");
include!("device.rs");
include!("domain_shader.rs");
include!("geometry_shader.rs");
include!("hull_shader.rs");
include!("immediate_context.rs");
include!("notifier.rs");
include!("notifier_base.rs");
include!("packed_blend_state_desc.rs");
include!("packed_depth_stencil_desc.rs");
include!("packed_rasterizer_state.rs");
include!("pixel_shader.rs");
include!("pv_shader.rs");
include!("shader.rs");
include!("shader_node.rs");
include!("shader_package.rs");
include!("shader_scene_key.rs");
include!("shader_sub_view_key.rs");
include!("swap_chain.rs");
include!("texture.rs");
include!("vertex_shader.rs");
