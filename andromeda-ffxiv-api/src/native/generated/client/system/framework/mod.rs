#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod environment_manager_members;
pub mod framework_members;
pub mod game_window_members;
pub mod job_list_arg_array_and_index_members;
pub mod job_list_interface_members;
pub mod job_list_no_arg_members;
pub mod job_queue_members;
pub mod task_manager_members;
pub mod task_members;
include!("environment_manager.rs");
include!("framework.rs");
include!("game_window.rs");
include!("job_list_arg_array_and_index.rs");
include!("job_list_interface.rs");
include!("job_list_no_arg.rs");
include!("job_queue.rs");
include!("task.rs");
include!("task_manager.rs");
