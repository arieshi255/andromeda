#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod bone_kine_driver_module_members;
pub mod bone_physics_module_members;
pub mod bone_physics_updater_members;
pub mod bone_simulator_members;
pub mod collision_base_members;
pub mod collision_capsule_members;
pub mod collision_ellipsoid_members;
pub mod collision_normal_plane_members;
pub mod collision_plane_members;
pub mod collision_sphere_members;
pub mod collision_three_point_plane_members;
pub mod constraint_attract_members;
pub mod constraint_base_members;
pub mod constraint_pin_members;
pub mod constraint_spring_members;
include!("bone_kine_driver_module.rs");
include!("bone_physics_module.rs");
include!("bone_physics_updater.rs");
include!("bone_simulator.rs");
include!("collision_base.rs");
include!("collision_capsule.rs");
include!("collision_ellipsoid.rs");
include!("collision_normal_plane.rs");
include!("collision_plane.rs");
include!("collision_sphere.rs");
include!("collision_three_point_plane.rs");
include!("constraint_attract.rs");
include!("constraint_base.rs");
include!("constraint_pin.rs");
include!("constraint_spring.rs");
