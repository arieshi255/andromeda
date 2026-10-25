#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod http_connection_impl_members;
pub mod http_connection_members;
pub mod http_request_impl_members;
pub mod http_request_members;
include!("http_connection.rs");
include!("http_connection_impl.rs");
include!("http_request.rs");
include!("http_request_impl.rs");
