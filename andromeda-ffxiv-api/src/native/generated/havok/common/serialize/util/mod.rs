#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod hk_builtin_type_registry_members;
pub mod hk_loader_members;
pub mod hk_root_level_container_members;
pub mod hk_serialize_util_members;
include!("hk_builtin_type_registry.rs");
include!("hk_loader.rs");
include!("hk_root_level_container.rs");
include!("hk_serialize_util.rs");
