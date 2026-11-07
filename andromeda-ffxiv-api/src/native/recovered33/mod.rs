//! Generated FFXIV 3.3 family; separate from the pinned modern layouts.
#![allow(dead_code, unsafe_op_in_unsafe_fn)]
pub mod application;
pub mod client;
pub mod common;
pub mod component;
pub mod havok;
pub mod interop;
pub mod shader;
pub mod sqex;
pub mod std;
pub mod support;
pub mod binding_metadata;
pub mod candidate_hooks;

#[cfg(test)]
mod layout_assertions;
