#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod allocator_low_level_members;
pub mod allocator_manager_members;
pub mod allocator_pool_members;
pub mod animation;
pub mod culling;
pub mod environment;
pub mod i_allocator_members;
pub mod job_system_members;
pub mod kernel;
pub mod physics;
pub mod post_effect;
pub mod primitive;
pub mod referenced_class_base_members;
pub mod render;
pub mod scene;
pub mod singleton_members;
pub mod vfx;
include!("allocator_low_level.rs");
include!("allocator_manager.rs");
include!("allocator_pool.rs");
include!("byte_color.rs");
include!("i_allocator.rs");
include!("job_system.rs");
include!("ray.rs");
include!("referenced_class_base.rs");
include!("singleton.rs");
include!("transform.rs");
