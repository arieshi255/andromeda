//! Frozen-profile native admission fixture.
//!
//! The generated entry table is exercised as the native runtime's admission
//! input: direct, virtual, and static route classes, profile identity, exact
//! ABI/layout compatibility, and missing-entry rejection are all checked
//! before any generated function is allowed to invoke.

use andromeda_ffxiv_api::native::support::{BindingError, BindingProfile, BindingRoute, BindingSpec};
use andromeda_ffxiv_api::native::{binding_metadata, bindings};

#[test]
fn frozen_profile_has_all_typed_routes() {
  assert_eq!(bindings::FROZEN_BINDING_COUNT, 2_831);
  assert_eq!(bindings::PINNED_PROFILE_ENTRIES.len(), 2_831);
  assert!(binding_metadata::PINNED_BINDING_PROFILE.validate().is_ok());
  assert_eq!(
    bindings::SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SPEC
      .abi
      .arguments
      .len(),
    2
  );
  assert_eq!(
    bindings::SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SPEC
      .abi
      .callbacks
      .len(),
    0
  );

  let mut direct = 0;
  let mut virtual_route = 0;
  let mut static_route = 0;
  for entry in bindings::PINNED_PROFILE_ENTRIES {
    match entry.route {
      BindingRoute::Direct(_) => direct += 1,
      BindingRoute::Virtual(_) => virtual_route += 1,
      BindingRoute::Static(_) => static_route += 1
    }
  }
  assert_eq!((direct, virtual_route, static_route), (1_808, 906, 117));
  assert!(
    bindings::SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY
      .compatible_with(&bindings::SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SPEC)
  );
}

#[test]
fn profile_and_contract_mismatches_fail_before_invocation() {
  let profile = BindingProfile::new(bindings::PINNED_PROFILE_ID, bindings::PINNED_PROFILE_ENTRIES);
  assert!(profile.validate().is_ok());
  assert!(matches!(
    BindingProfile::new(bindings::PINNED_PROFILE_ID, &bindings::PINNED_PROFILE_ENTRIES[..2_830])
      .entry(bindings::SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SPEC.id),
    Err(BindingError::MissingProfileEntry)
  ));
  assert_ne!(
    BindingProfile::new(bindings::PINNED_PROFILE_ID + 1, bindings::PINNED_PROFILE_ENTRIES).profile_id,
    profile.profile_id
  );
  let wrong_kind = BindingSpec::new(
    bindings::SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SPEC.id,
    andromeda_ffxiv_api::native::support::BindingKind::Virtual,
    bindings::SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SPEC.abi,
    bindings::SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SPEC.layout
  );
  assert!(!bindings::SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY.compatible_with(&wrong_kind));
}
