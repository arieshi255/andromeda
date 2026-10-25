#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod gimmick_accessor_members;
pub mod gimmick_bill_members;
pub mod gimmick_event_handler_members;
pub mod gimmick_rect_members;
include!("gimmick_accessor.rs");
include!("gimmick_bill.rs");
include!("gimmick_event_handler.rs");
include!("gimmick_rect.rs");
