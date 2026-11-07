//! Adapter-owned FFXIV native endpoint.
//!
//! This module is the narrow bridge between the generic common transport and
//! the generated FFXIV C API.  It deliberately does not publish or retire an
//! interface; the factory/composition lane owns that policy.

use std::sync::Arc;

use andromeda_abi::native::{AnNativeBindingId, AnNativeBindingInfoV1, AnNativeHash, AnNativeValueV1};
use andromeda_abi::{
  AN_OK, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY, AN_STATUS_UNSUPPORTED, AnStatus
};
use andromeda_common::adapters::SessionAccess;
use andromeda_common::native_api::{NativeEndpoint, NativeInterfaceOwner, NativeOwnerError};
use andromeda_common::services::CommonServices;
use andromeda_ffxiv_api::c_api as generated;

use crate::native_runtime::FfxivNativeRuntime;
use crate::profiles::NativeImplementation;

/// The exact generated build/session endpoint used by the common transport.
///
/// The runtime is intentionally retained by this endpoint.  In particular,
/// this type cannot be constructed from a profile or a raw provider: the only
/// constructor accepts the factory-owned, exact-build runtime capability.
pub(crate) struct FfxivNativeEndpoint {
  runtime: Arc<FfxivNativeRuntime<'static>>
}

impl FfxivNativeEndpoint {
  pub(crate) fn new(runtime: Arc<FfxivNativeRuntime<'static>>) -> Option<Arc<Self>> {
    match runtime.selected_families().implementation() {
      NativeImplementation::Pinned => Some(Arc::new(Self { runtime })),
      // This family has generated Rust wrappers but no promoted C schema.
      // Omit the capability instead of publishing the modern schema for it.
      NativeImplementation::Recovered33 { .. } => None
    }
  }

  fn describe_selected(&self, binding: AnNativeBindingId) -> Result<AnNativeBindingInfoV1, AnStatus> {
    generated::describe(binding)
  }
}

/// Compose the endpoint without publishing it.  The later composition lane
/// may pass the returned endpoint to `NativeInterfaceOwner::publication`.
pub(crate) fn new_endpoint(runtime: Arc<FfxivNativeRuntime<'static>>) -> Option<Arc<FfxivNativeEndpoint>> {
  FfxivNativeEndpoint::new(runtime)
}

/// Compose the endpoint and its process-resident common transport owner.
///
/// `services` must be the same `CommonServices` instance used by the host
/// session bridge.  This function performs no registry publication and does
/// not alter runtime activation state.
pub(crate) fn native_interface_owner(
  runtime: Arc<FfxivNativeRuntime<'static>>,
  services: CommonServices,
  sessions: Arc<dyn SessionAccess>
) -> Result<Option<Arc<NativeInterfaceOwner>>, NativeOwnerError> {
  new_endpoint(runtime)
    .map(|endpoint| NativeInterfaceOwner::new(endpoint, services, sessions))
    .transpose()
}

impl NativeEndpoint for FfxivNativeEndpoint {
  fn schema(&self) -> AnNativeHash {
    generated::SCHEMA
  }

  fn build_digest(&self) -> AnNativeHash {
    AnNativeHash {
      bytes: self.runtime.selected_profile().fingerprint.digest
    }
  }

  fn binding_count(&self) -> u32 {
    generated::BINDING_COUNT as u32
  }

  fn describe(&self, binding: &AnNativeBindingId) -> Option<AnNativeBindingInfoV1> {
    self.describe_selected(*binding).ok()
  }

  fn runtime_generation(&self) -> u64 {
    self.runtime.module().generation()
  }

  fn validate_arguments(&self, binding: &AnNativeBindingId, arguments: &[AnNativeValueV1], _receiver: u64) -> AnStatus {
    let info = match self.describe_selected(*binding) {
      Ok(info) => info,
      Err(status) => return status
    };
    if info.marshal_status != AN_OK {
      return info.marshal_status;
    }
    if arguments.len() != info.argument_count as usize {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    // The generated dispatcher performs the per-position signedness, width,
    // and float-tag checks immediately before selecting a typed wrapper.  The
    // common transport has already checked generic value shape here; keeping
    // the generated check as the final authority avoids a second ABI table.
    AN_OK
  }

  unsafe fn typed_dispatch(
    &self,
    binding: &AnNativeBindingId,
    receiver: u64,
    arguments: &[AnNativeValueV1],
    out_result: &mut AnNativeValueV1
  ) -> AnStatus {
    let context = match self.runtime.context() {
      Ok(context) => context,
      Err(_) => return AN_STATUS_NOT_READY
    };
    let result = unsafe { generated::invoke(&context, *binding, receiver, arguments) };
    match result {
      Ok(result) => {
        *out_result = result;
        AN_OK
      }
      Err(status) => status
    }
  }
}

/// Resolve the complete generated descriptor surface, including the seven
/// callback-retention exclusions which intentionally have no dispatcher arm.
#[cfg(test)]
fn describe(binding: AnNativeBindingId) -> Result<AnNativeBindingInfoV1, AnStatus> {
  generated::describe(binding)
}

#[cfg(test)]
mod tests {
  use super::*;

  const UNSUPPORTED: [AnNativeBindingId; 7] = [
    AnNativeBindingId {
      bytes: [
        0xb2, 0xd7, 0x2b, 0x07, 0x70, 0x29, 0x1c, 0x01, 0x5b, 0x5f, 0x49, 0x13, 0x3e, 0xf1, 0x33, 0x44
      ]
    },
    AnNativeBindingId {
      bytes: [
        0x50, 0x2f, 0x10, 0xc1, 0x1c, 0xe8, 0x8d, 0x0e, 0xf3, 0x1e, 0xe5, 0xff, 0xa8, 0x68, 0xce, 0xc7
      ]
    },
    AnNativeBindingId {
      bytes: [
        0x65, 0x67, 0x3e, 0xbd, 0xf9, 0x05, 0x18, 0xdf, 0x53, 0x66, 0x2c, 0x31, 0x85, 0x69, 0x66, 0x1d
      ]
    },
    AnNativeBindingId {
      bytes: [
        0xc3, 0xbe, 0xe0, 0x97, 0xf1, 0x18, 0xf8, 0xaa, 0x8e, 0xf2, 0xda, 0x92, 0x8c, 0xc1, 0x8d, 0xee
      ]
    },
    AnNativeBindingId {
      bytes: [
        0x35, 0x7f, 0x70, 0x20, 0x19, 0xa2, 0x1e, 0xc5, 0x21, 0x11, 0x8b, 0x34, 0xb0, 0x1e, 0x8d, 0x56
      ]
    },
    AnNativeBindingId {
      bytes: [
        0x8e, 0x5f, 0xeb, 0xea, 0x28, 0x65, 0x7c, 0x62, 0x03, 0x8a, 0x56, 0x88, 0xae, 0x05, 0x5e, 0x3e
      ]
    },
    AnNativeBindingId {
      bytes: [
        0x1c, 0xec, 0x16, 0x56, 0x66, 0x60, 0x6b, 0xf7, 0x49, 0xca, 0x48, 0xda, 0x56, 0xa7, 0x25, 0x0e
      ]
    }
  ];

  fn assert_descriptor_matches(actual: AnNativeBindingInfoV1, expected: AnNativeBindingInfoV1) {
    assert_eq!(actual.header.struct_size, expected.header.struct_size);
    assert_eq!(actual.header.major, expected.header.major);
    assert_eq!(actual.header.minor, expected.header.minor);
    assert_eq!(actual.binding, expected.binding);
    assert_eq!(actual.wire_contract, expected.wire_contract);
    assert_eq!(actual.argument_count, expected.argument_count);
    assert_eq!(actual.result_kind, expected.result_kind);
    assert_eq!(actual.flags, expected.flags);
    assert_eq!(actual.reason, expected.reason);
    assert_eq!(actual.marshal_status, expected.marshal_status);
    assert_eq!(actual.reserved, expected.reserved);
  }

  #[test]
  fn exposes_all_callback_exclusions_as_descriptors() {
    assert_eq!(generated::BINDING_COUNT, 2_831);
    assert_eq!(UNSUPPORTED.len(), 7);
    for binding in UNSUPPORTED {
      let info = describe(binding).expect("callback exclusion descriptor");
      let generated = generated::describe(binding).expect("generated callback descriptor");
      assert_descriptor_matches(info, generated);
      assert_eq!(info.marshal_status, AN_STATUS_UNSUPPORTED);
    }
  }

  #[test]
  fn unknown_bindings_remain_not_found() {
    assert!(matches!(
      describe(AnNativeBindingId { bytes: [0xff; 16] }),
      Err(AN_STATUS_NOT_FOUND)
    ));
  }
}
