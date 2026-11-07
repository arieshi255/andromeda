//! Recovered 3.3 executable: artifact families and build-specific addresses are separate.
use crate::profiles::{self, BuildProfile, NativeImplementation, SheetSchemaCompatibility, recovered33};
use andromeda_native::GenericBuildProfile;
use std::sync::LazyLock;

pub const VERSION: &str = "2016.07.05.0000.0001";
pub const IMAGE_SHA256: [u8; 32] = [
  0xd8, 0x18, 0x58, 0x4c, 0x78, 0x2b, 0xbe, 0x3c, 0xac, 0xbc, 0x2b, 0x30, 0x63, 0x91, 0xe6, 0xf3, 0x24, 0x6b, 0xc3,
  0x06, 0x5c, 0x51, 0x7a, 0x33, 0x24, 0x78, 0x4e, 0x49, 0xd5, 0x72, 0xba, 0x12
];
static GENERIC: LazyLock<GenericBuildProfile> = LazyLock::new(|| GenericBuildProfile {
  fingerprint: profiles::ffxiv_identity(IMAGE_SHA256),
  opaque_version: Some(VERSION.into()),
  bindings: recovered33::ARTIFACTS.bindings
});

pub(crate) fn profile() -> BuildProfile {
  let andromeda_native::support::BindingRoute::Direct(chat) =
    andromeda_ffxiv_api::native::recovered33::binding_metadata::ENTRY_fba0b11602ba.route
  else {
    unreachable!()
  };
  BuildProfile {
    implementation: NativeImplementation::Recovered33 {
      lobby_vtable_rva: 0x126b2e0
    },
    artifacts: Some(&recovered33::ARTIFACTS),
    generic: Some(&GENERIC),
    fingerprint: GENERIC.fingerprint.clone(),
    provenance: recovered33::PROVENANCE,
    catalog: recovered33::CATALOG,
    projection_contracts: &[],
    execution_bindings: None,
    sheet_schema: Some(SheetSchemaCompatibility {
      schema_input_manifest_sha256: andromeda_ffxiv_api::data_abi::RECOVERED_33_SHEET_SCHEMA,
      marker_revision: VERSION,
      api_major: 1,
      api_minor: 0
    }),
    chat: Some(profiles::ChatProjection {
      signature: chat.signature,
      source_member: "FFXIVClientStructs.FFXIV33.Component.Shell.ShellCommandsPrefix.TryInvokeDebugCommand"
    }),
    selectable: true,
    test_only: false
  }
}
