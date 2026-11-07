//! Immutable, manifest-driven plugin package management.
//!
//! This module deliberately contains no networking or loading code.  Callers
//! provide downloaded bytes and decide when a resolved selection is handed to
//! the runtime loader.

pub(crate) mod catalog;
pub(crate) mod manifest;
pub(crate) mod resolve;
pub(crate) mod store;

pub(crate) use catalog::{parse_repository, CatalogRelease, RepositoryCatalog};
pub(crate) use manifest::{GameConstraint, PluginManifest, RequiredInterface};
pub(crate) use resolve::{resolve, Resolution, ResolveRequest};
pub(crate) use store::{
  ActiveEntry, ActiveManifest, ActiveMap, InstallReceipt, InstalledPackage, PackageStore, PreparedPackage
};
