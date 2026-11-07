//! Exact-build FFXIV native session.
//!
//! This is deliberately a thin adapter-owned composition layer.  Identity,
//! binding compatibility, admission, address validation, and generation
//! stamps remain the generic native/common contracts.  No player/chat-only
//! callable list is maintained here; generated bindings use the same generic
//! `prepare` and `prepare_data` paths.

use std::sync::atomic::{AtomicBool, Ordering};

use andromeda_common::services::{
  CommonServices, NativeServicesError, NativeServicesProvider, RetainedModuleHandle, VerifiedNativeIdentity
};
use andromeda_native::support::{
  Binding, ContextError, ModuleIdentity, NativeExecutionContext, PreparedCall, PreparedData
};
use andromeda_native::{GenericBuildFingerprint, HookLifecycle, TeardownResult};

use crate::profiles::{self, BuildProfile, ProfileError, SelectedFamilies};

/// An authorization capability returned only by exact catalog selection.
///
/// `BuildProfile` remains a data description so the adapter can keep its
/// profiles data-driven, but it is not itself proof that a digest was
/// reviewed.  The private field prevents callers from manufacturing this
/// capability from a public profile value.
pub struct ReviewedProfileCapability<'profile> {
  selected: SelectedFamilies<'profile>
}

impl<'profile> ReviewedProfileCapability<'profile> {
  fn production(selected: SelectedFamilies<'profile>) -> Result<Self, ProfileError> {
    if !profiles::is_reviewed_production_profile(selected.profile()) {
      return Err(ProfileError::UnknownBuild);
    }
    Ok(Self { selected })
  }

  #[cfg(test)]
  fn test_catalog(selected: &'profile BuildProfile) -> Result<Self, ProfileError> {
    selected.validate()?;
    if !selected.test_only || !selected.selectable {
      return Err(ProfileError::UnknownBuild);
    }
    let version = selected
      .generic
      .and_then(|generic| generic.opaque_version.as_deref())
      .ok_or(ProfileError::UnknownBuild)?;
    let selected = profiles::select_families(std::slice::from_ref(selected), &selected.fingerprint, version)?;
    Ok(Self { selected })
  }
}

/// A runtime can only be made from a selected, reviewed profile.  In
/// particular, the pinned metadata record and an empty production catalog can
/// never become an executable session through fallback selection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeError {
  Profile(ProfileError),
  Native(NativeServicesError),
  Context(ContextError),
  Inactive
}

impl From<ProfileError> for RuntimeError {
  fn from(value: ProfileError) -> Self {
    Self::Profile(value)
  }
}

impl From<NativeServicesError> for RuntimeError {
  fn from(value: NativeServicesError) -> Self {
    Self::Native(value)
  }
}

impl From<ContextError> for RuntimeError {
  fn from(value: ContextError) -> Self {
    Self::Context(value)
  }
}

/// One exact-build native session.  The provider borrows the selected
/// immutable profile, while this owner retains the module lease and all
/// lifecycle state.  Contexts are created on demand and borrow this owner;
/// they are never stored self-referentially.
pub(crate) struct FfxivNativeRuntime<'profile> {
  selected: SelectedFamilies<'profile>,
  provider: NativeServicesProvider<'profile>,
  module: RetainedModuleHandle,
  lifecycle: HookLifecycle,
  active: AtomicBool
}

impl<'profile> FfxivNativeRuntime<'profile> {
  /// Compose a runtime only after the caller has selected an exact reviewed
  /// profile and retained the module through `CommonServices`.
  pub(crate) fn new(
    services: CommonServices,
    session_id: u64,
    module: RetainedModuleHandle,
    fingerprint: &GenericBuildFingerprint,
    authorization: ReviewedProfileCapability<'profile>
  ) -> Result<Self, RuntimeError> {
    let families = authorization.selected;
    let selected = families.profile();
    selected.validate()?;
    if !selected.selectable || selected.fingerprint != *fingerprint {
      return Err(RuntimeError::Profile(ProfileError::UnknownBuild));
    }
    let generic = selected.generic.ok_or(ProfileError::MissingCanonicalBindings)?;
    let logical_module_id = selected.module_id()?;
    let metadata = module.metadata();
    if generic.bindings.profile_id == 0 || logical_module_id == 0 || metadata.handle == 0 || metadata.generation == 0 {
      return Err(RuntimeError::Profile(ProfileError::InvalidIdentity));
    }
    if metadata.sha256 != fingerprint.digest {
      return Err(RuntimeError::Profile(ProfileError::InvalidIdentity));
    }
    let identity = ModuleIdentity {
      profile_id: generic.bindings.profile_id,
      // Route identity is a reviewed logical ID.  The loader handle above is
      // only the OS lease and must never be used as a route authorization.
      module_id: logical_module_id,
      image_base: metadata.base,
      image_size: metadata.size
    };
    // SAFETY: this constructor is reached only after exact capability
    // selection, digest equality, and retained-module validation above. The
    // only non-production capability is the cfg(test)-only fixture hook.
    let authorization = unsafe { VerifiedNativeIdentity::from_verified_build(identity) };
    let bindings = families.routes();
    let provider = services.native_provider(session_id, module.clone(), authorization, bindings)?;
    Ok(Self {
      selected: families,
      provider,
      module,
      lifecycle: HookLifecycle::new(),
      active: AtomicBool::new(true)
    })
  }

  /// Consume the registry's exact identity/version-checked selection. Public
  /// profile data and synthetic catalog membership cannot grant authorization.
  pub(crate) fn authorize_selected(
    selected: SelectedFamilies<'static>
  ) -> Result<ReviewedProfileCapability<'static>, ProfileError> {
    #[cfg(test)]
    if selected.profile().test_only {
      return Ok(ReviewedProfileCapability { selected });
    }
    ReviewedProfileCapability::production(selected)
  }

  /// Test convenience; production uses the version-checked registry tuple.
  #[cfg(test)]
  pub(crate) fn select_reviewed(
    fingerprint: &GenericBuildFingerprint
  ) -> Result<ReviewedProfileCapability<'static>, ProfileError> {
    let selected = profiles::select_profile(profiles::reviewed_production_profiles(), fingerprint)?;
    let version = selected
      .generic
      .and_then(|generic| generic.opaque_version.as_deref())
      .ok_or(ProfileError::UnknownBuild)?;
    ReviewedProfileCapability::production(profiles::select_families(
      profiles::reviewed_production_profiles(),
      fingerprint,
      version
    )?)
  }

  #[cfg(test)]
  pub(crate) fn select_test_catalog(
    catalog: &'static [BuildProfile],
    fingerprint: &GenericBuildFingerprint
  ) -> Result<ReviewedProfileCapability<'static>, ProfileError> {
    let selected = profiles::select_profile(catalog, fingerprint)?;
    ReviewedProfileCapability::test_catalog(selected)
  }

  pub fn selected_profile(&self) -> &'profile BuildProfile {
    self.selected.profile()
  }

  pub fn selected_families(&self) -> SelectedFamilies<'profile> {
    self.selected
  }

  pub fn module(&self) -> &RetainedModuleHandle {
    &self.module
  }

  pub fn provider(&self) -> &NativeServicesProvider<'profile> {
    &self.provider
  }

  pub fn is_active(&self) -> bool {
    self.active.load(Ordering::Acquire) && !self.lifecycle.is_failed_resident()
  }

  /// Borrow a context for the complete generated callable surface.  The
  /// generic context still rechecks identity/generation immediately before
  /// every prepared invocation.
  pub fn context(&self) -> Result<NativeExecutionContext<'_, NativeServicesProvider<'profile>>, RuntimeError> {
    if !self.is_active() {
      return Err(RuntimeError::Inactive);
    }
    self.selected.native().validate_compiled()?;
    // SAFETY: `provider` is retained by `self` for the returned borrow and its
    // implementation performs bounded reads, scans, and domain checks.
    Ok(unsafe { NativeExecutionContext::new(&self.provider) })
  }

  pub fn prepare<B: Binding>(&self, receiver: u64) -> Result<PreparedCall, RuntimeError> {
    Ok(self.context()?.prepare::<B>(receiver)?)
  }

  pub fn prepare_data<B: Binding>(&self) -> Result<PreparedData, RuntimeError> {
    Ok(self.context()?.prepare_data::<B>()?)
  }

  /// Close both session admission gates before the owner can be dropped.  An
  /// invocation which already acquired admission remains alive until its
  /// guard returns; new calls are rejected.  Failed backend/lifecycle state
  /// remains resident rather than unloading optimistically.
  pub fn deactivate(&self) -> TeardownResult {
    if !self.active.swap(false, Ordering::AcqRel) {
      return if self.lifecycle.is_failed_resident() {
        TeardownResult::FailedResident
      } else {
        TeardownResult::Quiescent
      };
    }
    self.provider.admission().close();
    // Never wait here: this method can run from an admitted native callback.
    // HookLifecycle closes its own gate and conservatively leaves the session
    // failed-resident without backend entry-quiescence proof. Existing
    // PreparedCall/PreparedData guards retain the module lease until return.
    self.lifecycle.teardown(|| {}, || {})
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn reviewed_exact_selection_uses_admitted_candidate_execution_table() {
    let fingerprint = profiles::ffxiv_identity(profiles::REVIEWED_IMAGE_SHA256);
    let capability = FfxivNativeRuntime::select_reviewed(&fingerprint).expect("reviewed exact fingerprint");
    let bindings = capability.selected.routes();
    assert!(std::ptr::eq(bindings, crate::events::binding_profile()));
    assert!(bindings.validate().is_ok());

    let candidate_id = andromeda_ffxiv_api::native::chat_candidate::ID_bbac454dc957;
    let candidate = bindings.entry(candidate_id).expect("admitted candidate entry");
    let expected = andromeda_ffxiv_api::native::chat_candidate::ENTRY_bbac454dc957;
    assert_eq!(candidate.id, expected.id);
    assert!(candidate.compatible_with(&andromeda_ffxiv_api::native::chat_candidate::SPEC_bbac454dc957));
    match (candidate.route, expected.route) {
      (
        andromeda_native::support::BindingRoute::Direct(actual),
        andromeda_native::support::BindingRoute::Direct(want)
      ) => {
        assert_eq!(actual.module_id, want.module_id);
        assert_eq!(actual.domain, want.domain);
        assert_eq!(actual.signature.bytes(), want.signature.bytes());
        assert_eq!(actual.signature.mask(), want.signature.mask());
        assert_eq!(actual.signature.follow(), want.signature.follow());
      }
      _ => panic!("accepted candidate route changed from generated direct route")
    }
    assert_eq!(
      bindings.entries.iter().filter(|entry| entry.id == candidate_id).count(),
      1
    );
    assert!(
      andromeda_ffxiv_api::native::binding_metadata::PINNED_BINDING_PROFILE
        .entry(candidate_id)
        .is_err()
    );
    assert_eq!(
      andromeda_ffxiv_api::native::binding_metadata::PINNED_PROFILE_ENTRIES.len(),
      andromeda_ffxiv_api::native::bindings::FROZEN_BINDING_COUNT
    );

    let wrong = profiles::ffxiv_identity([0xa5; 32]);
    assert!(matches!(
      FfxivNativeRuntime::select_reviewed(&wrong),
      Err(ProfileError::UnknownBuild)
    ));
  }

  #[test]
  fn production_selection_has_no_pinned_fallback() {
    let fingerprint = profiles::ffxiv_identity([0x7a; 32]);
    assert!(matches!(
      FfxivNativeRuntime::select_reviewed(&fingerprint),
      Err(ProfileError::UnknownBuild)
    ));
    assert!(!profiles::PINNED_METADATA_PROFILE.selectable);
  }

  #[test]
  fn public_profile_data_cannot_become_runtime_authorization() {
    let forged = profiles::PINNED_METADATA_PROFILE.clone();
    assert!(matches!(
      ReviewedProfileCapability::test_catalog(&forged),
      Err(ProfileError::UnknownBuild)
    ));
  }
}

#[cfg(test)]
#[path = "runtime_authorization_tests.rs"]
mod runtime_authorization_tests;
