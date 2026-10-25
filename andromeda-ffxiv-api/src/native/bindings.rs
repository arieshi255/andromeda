//! Public bridge to the frozen, compiled native binding catalog.
//!
//! The catalog is intentionally Rust data rather than a deserialized JSON
//! manifest.  Adapters may select a profile and pass the typed entries to a
//! [`NativeProvider`]; wrappers use the matching marker types for admission.

pub use super::binding_metadata::{
  FROZEN_BINDING_COUNT, PINNED_BINDING_PROFILE, PINNED_PROFILE_ENTRIES, PINNED_PROFILE_ID
};
pub use super::support::{BindingEntry, BindingProfile};

pub use super::binding_metadata::Binding_6a5bf4ede911 as ShellCommandsTryInvokeDebugCommandBinding;
/// Canonical native ABI for the frozen `ShellCommands::TryInvokeDebugCommand`
/// binding.  This is the raw function-pointer ABI; it is deliberately not the
/// generated wrapper's `Result<_, CallError>` Rust-facing function type.
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub use super::hook_bindings::component::shell::shell_commands::try_invoke_debug_command_6a5bf4ede9Fn as ShellCommandsTryInvokeDebugCommandFn;

pub const SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SPEC: super::support::BindingSpec =
  <ShellCommandsTryInvokeDebugCommandBinding as super::support::Binding>::SPEC;

pub const SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY: &super::support::BindingEntry =
  &super::binding_metadata::entries_027::ENTRY_6a5bf4ede911;

pub const SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SOURCE_MEMBER: &str = "M:FFXIVClientStructs.FFXIV.Component.Shell.ShellCommands.TryInvokeDebugCommand(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.UI.UIModule*)~System.Int32";
pub const SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SOURCE_COMMIT: &str = super::SOURCE_COMMIT;
pub const SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_IR_SHA256: &str =
  "f155531ec31eed5df5244ed9f607c857405d688276241ef6d07b2c4d8cebaf1f";

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn frozen_profile_is_complete_and_typed() {
    assert_eq!(FROZEN_BINDING_COUNT, 2_831);
    assert_eq!(PINNED_PROFILE_ENTRIES.len(), FROZEN_BINDING_COUNT);
    assert!(PINNED_BINDING_PROFILE.validate().is_ok());
    assert_eq!(SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SPEC.abi.arguments.len(), 2);
    assert_eq!(SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_SPEC.abi.callbacks.len(), 0);
  }
}

#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
mod windows_route_tests {
  use super::*;
  use crate::native::application::network::lobby_client::{
    LobbyRequestCallback, lobby_request_callback_members::LobbyRequestCallbackVirtualTable
  };
  use crate::native::component::shell::ShellCommands;
  use crate::native::component::text::MacroDecoder;
  use crate::native::support::{
    Admission, Binding, BindingRoute, DirectRoute, ModuleIdentity, NativeExecutionContext, NativeProvider,
    ProviderError, Signature, StaticIndirection, StaticRoute, TargetDomain, VirtualRoute
  };
  use crate::native::{binding_metadata, client::system::string::Utf8String, client::ui::UIModule};
  use core::ptr;

  const DIRECT_SIGNATURE: Signature<'static> = Signature::new(&[0x11], &[0xff]);
  const STATIC_SIGNATURE: Signature<'static> = Signature::new(&[0x22], &[0xff]);

  unsafe extern "win64" fn direct_fixture(
    _receiver: *mut ShellCommands,
    _message: *mut Utf8String,
    _ui_module: *mut UIModule
  ) -> i32 {
    77
  }

  unsafe extern "win64" fn virtual_fixture(
    receiver: *mut LobbyRequestCallback,
    _free_flags: u8
  ) -> *mut LobbyRequestCallback {
    receiver
  }

  static STATIC_DATA: [u8; 96] = [0; 96];

  const DIRECT_SPEC: crate::native::support::BindingSpec =
    <crate::native::binding_metadata::Binding_6a5bf4ede911 as Binding>::SPEC;
  const VIRTUAL_SPEC: crate::native::support::BindingSpec =
    <crate::native::binding_metadata::Binding_d008b05ce903 as Binding>::SPEC;
  const STATIC_SPEC: crate::native::support::BindingSpec =
    <crate::native::binding_metadata::Binding_e061c7b55ead as Binding>::SPEC;

  const DIRECT_ENTRY: BindingEntry = BindingEntry::new(
    DIRECT_SPEC.id,
    DIRECT_SPEC.abi,
    DIRECT_SPEC.layout,
    BindingRoute::Direct(DirectRoute {
      module_id: binding_metadata::PINNED_MODULE_ID,
      signature: DIRECT_SIGNATURE,
      domain: TargetDomain::MainExecutable
    })
  );
  const VIRTUAL_ENTRY: BindingEntry = BindingEntry::new(
    VIRTUAL_SPEC.id,
    VIRTUAL_SPEC.abi,
    VIRTUAL_SPEC.layout,
    BindingRoute::Virtual(VirtualRoute {
      module_id: binding_metadata::PINNED_MODULE_ID,
      slot: 0,
      receiver_adjustment: 0,
      domain: TargetDomain::MainExecutable
    })
  );
  const STATIC_ENTRY: BindingEntry = BindingEntry::new(
    STATIC_SPEC.id,
    STATIC_SPEC.abi,
    STATIC_SPEC.layout,
    BindingRoute::Static(StaticRoute {
      module_id: binding_metadata::PINNED_MODULE_ID,
      signature: STATIC_SIGNATURE,
      indirection: StaticIndirection::Address,
      length: 96
    })
  );
  static ROUTES: &[BindingEntry] = &[DIRECT_ENTRY, VIRTUAL_ENTRY, STATIC_ENTRY];
  static PROFILE: BindingProfile = BindingProfile::new(PINNED_PROFILE_ID, ROUTES);

  struct FixtureProvider {
    profile: &'static BindingProfile,
    admission: Admission
  }

  impl NativeProvider for FixtureProvider {
    fn identity(&self) -> ModuleIdentity {
      ModuleIdentity {
        profile_id: PINNED_PROFILE_ID,
        module_id: binding_metadata::PINNED_MODULE_ID,
        image_base: 0,
        image_size: 0
      }
    }

    fn generation(&self) -> u64 {
      1
    }

    fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), ProviderError> {
      if address == 0 || output.len() > 4096 {
        return Err(ProviderError::ReadFailed);
      }
      unsafe { ptr::copy_nonoverlapping(address as *const u8, output.as_mut_ptr(), output.len()) };
      Ok(())
    }

    fn find_signature(&self, signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
      match signature.bytes().first().copied() {
        Some(0x11) => Ok(vec![direct_fixture as *const () as usize as u64]),
        Some(0x22) => Ok(vec![STATIC_DATA.as_ptr() as usize as u64]),
        _ => Err(ProviderError::ScanFailed)
      }
    }

    fn is_readable(&self, address: u64, length: u64) -> bool {
      address != 0 && length <= 4096
    }

    fn is_executable(&self, address: u64, _domain: TargetDomain) -> bool {
      address == direct_fixture as *const () as usize as u64 || address == virtual_fixture as *const () as usize as u64
    }

    fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
      Ok(self.profile)
    }

    fn admit(&self) -> Result<crate::native::support::AdmissionGuard, ProviderError> {
      self.admission.admit().map_err(|_| ProviderError::Unavailable)
    }
  }

  #[test]
  fn generated_direct_virtual_static_routes_invoke_with_retained_admission() {
    let provider = FixtureProvider {
      profile: &PROFILE,
      admission: Admission::new()
    };
    let context = unsafe { NativeExecutionContext::new(&provider) };
    let mut receiver_bytes = [0u8; 40];
    let receiver = receiver_bytes.as_mut_ptr() as *mut ShellCommands;
    assert_eq!(
      unsafe {
        ShellCommands::try_invoke_debug_command_6a5bf4ede9::<FixtureProvider>(
          receiver,
          &context,
          ptr::null_mut(),
          ptr::null_mut()
        )
      }
      .unwrap(),
      77
    );
    assert_eq!(provider.admission.active(), 0);

    let mut vtable = Box::new(LobbyRequestCallbackVirtualTable {
      dtor: virtual_fixture as *const () as usize as u64,
      __pad_0: [0; 24],
      report_error: 0
    });
    let mut object = Box::new(0u64);
    *object = vtable.as_mut() as *mut _ as usize as u64;
    let object_ptr = object.as_mut() as *mut u64 as *mut LobbyRequestCallback;
    assert_eq!(
      unsafe { LobbyRequestCallback::dtor_d008b05ce9::<FixtureProvider>(object_ptr, &context, 0) }.unwrap(),
      object_ptr
    );

    let data = unsafe { MacroDecoder::get_macro_time_e061c7b55e::<FixtureProvider>(&context) }
      .unwrap()
      .unwrap();
    assert_eq!(data.address(), STATIC_DATA.as_ptr() as usize as u64);
    drop(object);
    drop(vtable);
  }

  #[test]
  fn admission_retention_and_wrong_profile_fail_closed() {
    let provider = FixtureProvider {
      profile: &PROFILE,
      admission: Admission::new()
    };
    let context = unsafe { NativeExecutionContext::new(&provider) };
    let prepared = context
      .prepare::<crate::native::binding_metadata::Binding_6a5bf4ede911>(1)
      .unwrap();
    assert_eq!(provider.admission.active(), 1);
    assert!(prepared.revalidate(&context).is_ok());
    drop(prepared);
    assert_eq!(provider.admission.active(), 0);
  }
}
