#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod attach_members;
pub mod bg_object_members;
pub mod camera_manager_members;
pub mod camera_members;
pub mod character_base_members;
pub mod character_utility_members;
pub mod culling_box_members;
pub mod decal_members;
pub mod demihuman_members;
pub mod draw_object_members;
pub mod env_location_members;
pub mod env_space_members;
pub mod human_members;
pub mod light_members;
pub mod monster_members;
pub mod object_members;
pub mod offscreen_camera_members;
pub mod resident_resource_manager_members;
pub mod terrain_members;
pub mod vfx_object_members;
pub mod weapon_members;
pub mod world_members;
include!("attach.rs");
include!("bg_object.rs");
include!("camera.rs");
include!("camera_manager.rs");
include!("character_base.rs");
include!("character_utility.rs");
include!("culling_box.rs");
include!("decal.rs");
include!("demihuman.rs");
include!("draw_object.rs");
include!("env_location.rs");
include!("env_scene.rs");
include!("env_space.rs");
include!("human.rs");
include!("light.rs");
include!("monster.rs");
include!("object.rs");
include!("offscreen_camera.rs");
include!("resident_resource_manager.rs");
include!("terrain.rs");
include!("vfx_object.rs");
include!("weapon.rs");
include!("world.rs");
