// Disable lints that trip on harmless generated code
#![allow(
  clippy::identity_op,
  clippy::needless_question_mark,
  non_camel_case_types,
  unused_variables
)]

mod error;
mod metadata;
mod utility;

/// Generated source sheet types, exposed without any typed retrieval service.
pub mod sheet;

/// Copy the generated World.Name field into adapter-owned Rust memory.
pub fn world_name(row: &ironworks::excel::Row) -> Result<String, PopulateError> {
  Ok(
    <sheet::World as metadata::MetadataAdapter>::populate(row)?
      .name
      .to_string()
  )
}

pub use {error::PopulateError, metadata::for_type};
