#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod lobby_client;
pub mod logout_callback_interface_members;
pub mod work_definitions;
pub mod zone_login_callback_interface_members;
include!("chat_client.rs");
include!("client_base.rs");
include!("logout_callback_interface.rs");
include!("network_module.rs");
include!("packet_receiver_callback_interface.rs");
include!("zone_client.rs");
include!("zone_login_callback_interface.rs");
