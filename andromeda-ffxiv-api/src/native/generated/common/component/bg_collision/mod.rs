#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod collider_box_members;
pub mod collider_cylinder_members;
pub mod collider_members;
pub mod collider_mesh_members;
pub mod collider_plane_members;
pub mod collider_sphere_members;
pub mod collider_streamed_members;
pub mod math;
pub mod mesh_members;
pub mod mesh_pcb_members;
pub mod node_members;
pub mod object_members;
pub mod quadtree_members;
pub mod quadtree_node_members;
pub mod resource_members;
pub mod scene_manager_members;
pub mod scene_members;
pub mod scene_wrapper_members;
include!("bg_collision_module.rs");
include!("collider.rs");
include!("memory_pool.rs");
include!("mesh.rs");
include!("object.rs");
include!("quadtree.rs");
include!("resource.rs");
include!("scene.rs");
