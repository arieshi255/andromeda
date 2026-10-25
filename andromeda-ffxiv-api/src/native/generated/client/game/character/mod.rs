#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod action_effect_handler_members;
pub mod battle_chara_members;
pub mod character_data_members;
pub mod character_manager_interface_members;
pub mod character_manager_members;
pub mod character_members;
pub mod character_setup_container_members;
pub mod companion_members;
pub mod draw_data_container_members;
pub mod effect_container_members;
pub mod look_at_container_members;
pub mod mji_lively_actor_members;
pub mod model_container_members;
pub mod ornament_members;
pub mod reaper_shroud_container_members;
pub mod transformation_container_members;
pub mod vfx_container_members;
include!("action_effect_handler.rs");
include!("battle_chara.rs");
include!("cast_info.rs");
include!("character__part_0000.rs");
include!("character__part_0001.rs");
include!("character_data.rs");
include!("character_manager.rs");
include!("character_manager_interface.rs");
include!("character_setup_container.rs");
include!("companion__part_0000.rs");
include!("companion__part_0001.rs");
include!("companion_container.rs");
include!("container_interface.rs");
include!("draw_data_container.rs");
include!("effect_container.rs");
include!("life_skill_container.rs");
include!("look_at_container.rs");
include!("mji_lively_actor.rs");
include!("model_container.rs");
include!("mount_container.rs");
include!("ornament.rs");
include!("ornament_container.rs");
include!("reaper_shroud_container.rs");
include!("representation_container.rs");
include!("target_status_container.rs");
include!("timeline_container.rs");
include!("transformation_container.rs");
include!("vfx_container.rs");
