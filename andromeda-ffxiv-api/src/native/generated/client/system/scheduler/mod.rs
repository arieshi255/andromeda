#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod action_timeline_manager_members;
pub mod action_timeline_thread_members;
pub mod base;
pub mod clip;
pub mod instance;
pub mod object;
pub mod resource;
pub mod schedule_management_members;
include!("action_timeline_manager.rs");
include!("schedule_management.rs");
include!("scheduler_instance_object.rs");
include!("timeline_group.rs");
