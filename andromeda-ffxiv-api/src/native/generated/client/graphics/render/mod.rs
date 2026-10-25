#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod camera_members;
pub mod decal_members;
pub mod footprint_members;
pub mod graphics_config_members;
pub mod light_members;
pub mod manager_members;
pub mod material_members;
pub mod model_members;
pub mod model_renderer_members;
pub mod offscreen_rendering_manager_members;
pub mod partial_skeleton_members;
pub mod raindrop_members;
pub mod render_target_manager_members;
pub mod shadow_camera_members;
pub mod skeleton_members;
pub mod skeleton_updater_members;
pub mod terrain_plate_members;
pub mod vertical_fog_plate_members;
pub mod water_plate_members;
pub mod weather_renderer_members;
include!("base_renderer.rs");
include!("bg_instancing_renderer.rs");
include!("camera.rs");
include!("cloud_renderer.rs");
include!("decal.rs");
include!("decal_renderer.rs");
include!("figure_renderer.rs");
include!("footprint.rs");
include!("graphics_config.rs");
include!("grass_renderer.rs");
include!("light.rs");
include!("light_shaft_renderer.rs");
include!("manager.rs");
include!("material.rs");
include!("model.rs");
include!("model_renderer.rs");
include!("offscreen_rendering_manager.rs");
include!("partial_skeleton.rs");
include!("post_bone_deformer_base_updater.rs");
include!("raindrop.rs");
include!("render_target_manager__part_0000.rs");
include!("render_target_manager__part_0001.rs");
include!("shader_manager.rs");
include!("shadow_camera.rs");
include!("shadow_mask_renderer.rs");
include!("skeleton.rs");
include!("skeleton_helper.rs");
include!("skeleton_updater.rs");
include!("star_renderer.rs");
include!("sub_view.rs");
include!("terrain_plate.rs");
include!("terrain_renderer.rs");
include!("vertical_fog_plate.rs");
include!("vertical_fog_renderer.rs");
include!("view.rs");
include!("water_plate.rs");
include!("water_renderer.rs");
include!("weather_renderer.rs");
