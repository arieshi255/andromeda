#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod aetheryte_members;
pub mod client_object_manager_members;
pub mod event_object_manager_members;
pub mod event_object_members;
pub mod game_object_manager_members;
pub mod game_object_members;
pub mod gathering_point_object_members;
pub mod housing_combined_object_members;
pub mod housing_event_object_members;
pub mod housing_flower_pot_object_members;
pub mod housing_object_members;
pub mod reaction_event_object_manager_members;
pub mod reaction_event_object_members;
pub mod stand_object_manager_members;
pub mod treasure_members;
include!("aetheryte.rs");
include!("area_object.rs");
include!("client_object_manager.rs");
include!("event_object.rs");
include!("event_object_manager.rs");
include!("game_object__part_0000.rs");
include!("game_object__part_0001.rs");
include!("game_object_manager.rs");
include!("gathering_point_object.rs");
include!("housing_combined_object.rs");
include!("housing_event_object.rs");
include!("housing_flower_pot_object.rs");
include!("housing_object.rs");
include!("i_filter_command.rs");
include!("reaction_event_object.rs");
include!("reaction_event_object_manager.rs");
include!("stand_object_manager.rs");
include!("treasure.rs");
