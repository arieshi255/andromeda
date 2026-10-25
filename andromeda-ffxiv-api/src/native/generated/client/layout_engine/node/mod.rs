#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod child_node_container_members;
pub mod child_node_instance_members;
include!("child_node_container.rs");
include!("child_node_instance.rs");
