//! Generated candidate surface for `RaptureLogModule.PrintMessage`.
//!
//! The candidate was emitted from a distinct metadata IR and is deliberately
//! not registered in the canonical profile.  It reuses the maintained opaque
//! `RaptureLogModule`, `LogInfo`, and `Utf8String` carriers; no native receiver
//! is copied by value.

pub mod hooks;
pub mod metadata;
mod methods;

pub use crate::native::client::system::string::Utf8String;
pub use crate::native::client::ui::misc::{LogInfo, RaptureLogModule};
pub use hooks::{Binding_bbac454dc957Fn, CANDIDATE_HOOK_BINDING_COUNT, CANDIDATE_STATIC_DATA_COUNT};
pub use metadata::{
  ABI_bbac454dc957, Binding_bbac454dc957, CANDIDATE_ENTRIES, ENTRY_bbac454dc957, ID_bbac454dc957, LAYOUT_bbac454dc957,
  SPEC_bbac454dc957
};

/// Candidate metadata IR, retained separately from the canonical generated IR.
pub const CANDIDATE_IR_SHA256: &str = "f4f1d15b0f676004f1b71a141c487337fe2d0e9abf565e2d3defdf22bb3841d9";
/// Canonical IR hash; this candidate must never be relabeled as canonical.
pub const CANONICAL_IR_SHA256: &str = "f155531ec31eed5df5244ed9f607c857405d688276241ef6d07b2c4d8cebaf1f";
pub const CANDIDATE_UNADMITTED: bool = true;

#[cfg(test)]
mod tests {
  use super::*;
  use crate::native::support::{
    Admission, AdmissionGuard, BindingError, BindingProfile, ContextError, ModuleIdentity, NativeExecutionContext,
    NativeProvider, ProviderError, Signature, TargetDomain
  };

  #[test]
  fn candidate_source_and_abi_metadata_are_consistent() {
    assert!(CANDIDATE_UNADMITTED);
    assert_ne!(CANDIDATE_IR_SHA256, CANONICAL_IR_SHA256);
    assert_eq!(crate::native::binding_metadata::FROZEN_BINDING_COUNT, 2_831);
    assert_eq!(CANDIDATE_ENTRIES.len(), 1);
    assert_eq!(ID_bbac454dc957.overload, hooks::Binding_bbac454dc957_SOURCE_ID);
    assert_eq!(ID_bbac454dc957.member, "PrintMessage");
    assert_eq!(
      ABI_bbac454dc957.convention,
      crate::native::support::CallingConvention::Win64
    );
    assert_eq!(
      ABI_bbac454dc957.receiver,
      crate::native::support::ReceiverPlacement::FirstArgument
    );
    assert_eq!(
      ABI_bbac454dc957.arguments,
      &[
        crate::native::support::ValueCarrier::Integer(16),
        crate::native::support::ValueCarrier::Pointer,
        crate::native::support::ValueCarrier::Pointer,
        crate::native::support::ValueCarrier::Integer(32),
        crate::native::support::ValueCarrier::Integer(8)
      ]
    );
    assert_eq!(
      ABI_bbac454dc957.result,
      crate::native::support::ValueCarrier::Integer(32)
    );
    assert_eq!(core::mem::size_of::<LogInfo>(), 2);
    assert_eq!(core::mem::align_of::<LogInfo>(), 2);
    assert_eq!(core::mem::size_of::<Utf8String>(), 104);
    assert_eq!(core::mem::align_of::<Utf8String>(), 8);
  }

  struct MissingCandidateProvider {
    admission: Admission
  }

  static EMPTY_PROFILE: BindingProfile = BindingProfile::new(0x4341_4e44_4944_4154, &[]);

  impl NativeProvider for MissingCandidateProvider {
    fn identity(&self) -> ModuleIdentity {
      ModuleIdentity {
        profile_id: EMPTY_PROFILE.profile_id,
        module_id: 0x4646_585f_4d41_494e,
        image_base: 1,
        image_size: u64::MAX
      }
    }

    fn generation(&self) -> u64 {
      1
    }

    fn read_exact(&self, _: u64, _: &mut [u8]) -> Result<(), ProviderError> {
      Err(ProviderError::ReadFailed)
    }

    fn find_signature(&self, _: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
      Err(ProviderError::ScanFailed)
    }

    fn is_readable(&self, _: u64, _: u64) -> bool {
      false
    }

    fn is_executable(&self, _: u64, _: TargetDomain) -> bool {
      false
    }

    fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
      Ok(&EMPTY_PROFILE)
    }

    fn admit(&self) -> Result<AdmissionGuard, ProviderError> {
      self.admission.admit().map_err(|_| ProviderError::Unavailable)
    }
  }

  #[test]
  fn prepare_hook_fails_closed_without_candidate_profile_entry() {
    let provider = MissingCandidateProvider {
      admission: Admission::new()
    };
    let context = unsafe { NativeExecutionContext::new(&provider) };
    assert!(matches!(
      context.prepare_hook::<Binding_bbac454dc957>(None),
      Err(ContextError::Binding(BindingError::MissingProfileEntry))
    ));
  }
}
