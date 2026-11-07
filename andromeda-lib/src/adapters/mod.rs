mod registry;

use std::ffi::c_void;

use andromeda_abi::{AnRuntimeV1, AnStatus};

#[cfg(test)]
pub(crate) use registry::install_test_factory;
#[cfg(test)]
pub(crate) use registry::reset_for_test;
#[allow(unused_imports)]
pub(crate) use registry::{
  disable_selected, event_drain, initialize, install_selected_hooks, matches_requirements, optional_attachment,
  query_interface, selected_version
};

/// The loader-owned bridge used by common providers and adapter providers.  The
/// registry never dereferences a plugin context itself; it asks this bridge to
/// validate the opaque value and, only for `common.runtime`, to return the
/// resident session table.
pub(crate) trait SessionRuntimeAccess: andromeda_common::adapters::SessionAccess {
  fn runtime(&self, context: *mut c_void) -> Result<*const AnRuntimeV1, AnStatus>;
}
