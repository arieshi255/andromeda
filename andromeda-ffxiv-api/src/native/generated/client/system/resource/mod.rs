#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod handle;
pub mod resource_event_listener_members;
pub mod resource_graph_members;
pub mod resource_manager_members;
include!("resource_event_listener.rs");
include!("resource_graph.rs");
include!("resource_manager.rs");
