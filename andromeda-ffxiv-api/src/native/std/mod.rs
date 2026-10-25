//! Canonical and generated native `STD` family declarations.
//!
//! The hand-written `StdVector` is a view of the game's three-pointer object; it is not an owning
//! Rust collection and it never implements `Drop`. Generated STD records are composed below from
//! a separate directory, so the operational `StdVector` and generated descriptor records cannot
//! collide or be confused with one another.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]

mod std_vector;
mod vector_ops;

#[path = "../generated/std/container_interface/mod.rs"]
pub mod container_interface;
#[path = "../generated/std/helper/mod.rs"]
pub mod helper;
#[path = "../generated/std/std_deque_members/mod.rs"]
pub mod std_deque_members;
#[path = "../generated/std/std_linked_list_members/mod.rs"]
pub mod std_linked_list_members;
#[path = "../generated/std/std_unordered_map_members/mod.rs"]
pub mod std_unordered_map_members;

include!("../generated/std/std_basic_string.rs");
include!("../generated/std/std_deque.rs");
include!("../generated/std/std_linked_list.rs");
include!("../generated/std/std_list.rs");
include!("../generated/std/std_list_default.rs");
include!("../generated/std/std_map.rs");
include!("../generated/std/std_map_default.rs");
include!("../generated/std/std_pair.rs");
include!("../generated/std/std_set.rs");
include!("../generated/std/std_set_default.rs");
include!("../generated/std/std_span.rs");
include!("../generated/std/std_span_read_only.rs");
include!("../generated/std/std_string.rs");
include!("../generated/std/std_unordered_map.rs");
include!("../generated/std/std_vector.rs");
include!("../generated/std/std_vector_default.rs");
include!("../generated/std/std_w_string.rs");
include!("../generated/std/tm.rs");

pub use std_vector::{StdVector, VectorError};
pub use vector_ops::{ElementOps, NativeAllocator, TrivialElementOps};

#[cfg(test)]
mod tests;
