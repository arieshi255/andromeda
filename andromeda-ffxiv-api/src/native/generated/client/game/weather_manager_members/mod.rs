#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod server_weather_members;
pub mod weather_interface_members;
include!("ffxiv_client_structs_ffxiv_client_game_weather_manager_interop_generator.rs");
include!("weather_manager.rs");
