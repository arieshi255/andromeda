#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod packet_dispatcher_members;
include!("network_module_packet_receiver_callback.rs");
include!("network_module_proxy.rs");
include!("packet_dispatcher.rs");
