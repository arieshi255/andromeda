#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod wks_content_inventory_container_members;
pub mod wks_content_inventory_item_members;
pub mod wks_content_inventory_provider_members;
pub mod wks_manager_members;
pub mod wks_mecha_event_module_members;
pub mod wks_mecha_event_stage_handler_base_members;
pub mod wks_mission_module_members;
pub mod wks_module_base_members;
pub mod wks_research_module_members;
include!("wks_content_inventory_container.rs");
include!("wks_content_inventory_item.rs");
include!("wks_content_inventory_provider.rs");
include!("wks_manager.rs");
include!("wks_mecha_event.rs");
include!("wks_mecha_event_map_marker.rs");
include!("wks_mecha_event_module.rs");
include!("wks_mecha_event_stage_handler_base.rs");
include!("wks_mission_module.rs");
include!("wks_module_base.rs");
include!("wks_research_module.rs");
