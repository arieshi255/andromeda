#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod excel_module_interface_members;
pub mod i_excel_page_row_resolver_members;
pub mod i_excel_row_wrapper_members;
pub mod ring_buffer_excel_page_row_resolver_members;
include!("excel_language_event.rs");
include!("excel_module_interface.rs");
include!("excel_page.rs");
include!("excel_row.rs");
include!("excel_row_descriptor.rs");
include!("i_excel_page_row_resolver.rs");
include!("i_excel_row_wrapper.rs");
include!("ring_buffer_excel_page_row_resolver.rs");
