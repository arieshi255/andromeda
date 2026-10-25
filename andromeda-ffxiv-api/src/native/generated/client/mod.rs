#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod enums;
pub mod game;
pub mod graphics;
pub mod layout_engine;
pub mod legacy;
pub mod network;
pub mod sound;
pub mod support_desk;
pub mod system;
pub mod ui;
include!("addon_attribute.rs");
include!("agent_attribute.rs");
include!("c_exporter_base_type_attribute.rs");
include!("c_exporter_excel_attribute.rs");
include!("c_exporter_force_attribute.rs");
include!("c_exporter_ignore_attribute.rs");
include!("c_exporter_type_force_attribute.rs");
include!("c_exporter_union_attribute.rs");
include!("info_proxy_attribute.rs");
