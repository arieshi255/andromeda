//! Version-specific consumers of the independently generated 3.3 family.
#[cfg(test)]
pub(crate) mod fixture;
pub(crate) mod instance;
pub(crate) mod native;
#[cfg(test)]
mod scan_tests;

pub(crate) static BINDINGS: andromeda_native::support::BindingProfile = andromeda_native::support::BindingProfile::new(
  0x0def_465b_6bfa_fe32,
  andromeda_ffxiv_api::native::recovered33::binding_metadata::CANDIDATE_ENTRIES
);
