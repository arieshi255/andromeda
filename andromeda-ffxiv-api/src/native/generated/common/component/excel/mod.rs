#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod excel_module_members;
pub mod excel_resource_listener_members;
pub mod excel_sheet_members;
pub mod excel_sheet_waiter_members;
pub mod i_excel_listener_members;
pub mod link_list_members;
include!("excel_column_type.rs");
include!("excel_language.rs");
include!("excel_module.rs");
include!("excel_resource_listener.rs");
include!("excel_sheet.rs");
include!("excel_sheet_name_var.rs");
include!("excel_sheet_waiter.rs");
include!("excel_variant.rs");
include!("i_excel_listener.rs");
include!("link_list.rs");
