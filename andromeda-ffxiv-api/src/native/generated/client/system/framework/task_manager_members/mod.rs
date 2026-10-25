#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod job_pool_members;
pub mod root_task_members;
include!("ffxiv_client_structs_ffxiv_client_system_framework_task_manager_interop_generator.rs");
include!("task_manager.rs");
