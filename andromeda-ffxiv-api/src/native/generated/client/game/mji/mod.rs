#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod mji_manager_members;
pub mod mji_pasture_handler_members;
include!("island_state.rs");
include!("mji_farm_state.rs");
include!("mji_favor_state.rs");
include!("mji_granaries_state.rs");
include!("mji_manager.rs");
include!("mji_pasture_handler.rs");
