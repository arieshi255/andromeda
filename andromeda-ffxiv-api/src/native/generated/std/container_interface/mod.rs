#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod i_std_list_members;
pub mod i_std_map_members;
include!("container_base.rs");
include!("i_std_basic_string.rs");
include!("i_std_list.rs");
include!("i_std_map.rs");
include!("i_std_random_element_modifiable_collection_impl.rs");
include!("i_std_random_element_readable_collection_impl.rs");
include!("i_std_random_mutable_collection_impl.rs");
include!("i_std_set.rs");
include!("i_std_vector.rs");
