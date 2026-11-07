//! Exact-build FFXIV identity and generated-native chat target resolution.
//!
//! The former handwritten player snapshot/offset provider is intentionally
//! gone. Player access belongs to the generated FFXIVClientStructs namespace
//! and its typed native runtime; this registry only owns process identity,
//! profile provenance, PE bounds, and the optional chat hook target.

use std::{
  ffi::OsString,
  os::windows::ffi::OsStringExt,
  path::{Component, Path, PathBuf},
  str::FromStr
};

use andromeda_abi::{
  AN_OK, AN_STATUS_AMBIGUOUS, AN_STATUS_FAULT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY, AnMemoryRegionV1, AnModuleV1,
  AnStatus
};
use andromeda_common::services::{CommonServices, RetainedModuleHandle};
use andromeda_native::GenericBuildFingerprint;
use andromeda_native::support::PreparedHook;
use std::sync::{Arc, OnceLock};

use crate::native_runtime::{FfxivNativeRuntime, RuntimeError};
use crate::profiles::{BuildProfile, IR_SCHEMA, IR_SHA256, PROFILE_MANIFEST_PATH};
use andromeda_ffxiv_api::native::{bindings::ShellCommandsTryInvokeDebugCommandBinding, chat_candidate};
use andromeda_native::support::{Binding, BindingId, ContextError};

pub const FFXIV_EXE: &str = "ffxiv_dx11.exe";
pub(crate) static FFXIV_CHAT_BINDING_ID: BindingId = ShellCommandsTryInvokeDebugCommandBinding::SPEC.id;
pub(crate) static FFXIV_INCOMING_CHAT_BINDING_ID: BindingId = chat_candidate::Binding_bbac454dc957::SPEC.id;
const AMD64_MACHINE: u32 = 0x8664;
const MEM_COMMIT: u32 = 0x1000;
const MAX_TEXT_BYTES: u64 = 64 * 1024 * 1024;
const IMAGE_FILE_MACHINE_AMD64: u16 = 0x8664;
const IMAGE_NT_OPTIONAL_HDR64_MAGIC: u16 = 0x20b;
const IMAGE_SCN_MEM_EXECUTE: u32 = 0x2000_0000;
const IMAGE_SCN_MEM_READ: u32 = 0x4000_0000;
const PAGE_EXECUTE_READ: u32 = 0x20;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const PAGE_EXECUTE_WRITECOPY: u32 = 0x80;
const PAGE_READONLY: u32 = 0x02;
const PAGE_READWRITE: u32 = 0x04;
const PAGE_WRITECOPY: u32 = 0x08;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct HookDiagnosticContext {
  pub(crate) profile_id: u64,
  pub(crate) module_base: Option<u64>,
  pub(crate) module_size: Option<u64>,
  pub(crate) generation: Option<u64>,
  pub(crate) target: Option<u64>
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HookDiagnosticReason {
  Context(ContextError),
  Runtime(RuntimeError),
  Status(AnStatus),
  TargetMetadataMismatch,
  MissingRuntime,
  MissingHook
}

static HOOK_DIAGNOSTIC_WARNED: OnceLock<()> = OnceLock::new();

pub(crate) fn hook_diagnostic_context(runtime: &FfxivNativeRuntime<'_>, target: Option<u64>) -> HookDiagnosticContext {
  let metadata = runtime.module().metadata();
  HookDiagnosticContext {
    profile_id: runtime
      .selected_profile()
      .generic
      .map_or(0, |profile| profile.bindings.profile_id),
    module_base: Some(metadata.base),
    module_size: Some(metadata.size),
    generation: Some(runtime.module().generation()),
    target
  }
}

fn unavailable_hook_diagnostic_context(target: Option<u64>) -> HookDiagnosticContext {
  HookDiagnosticContext {
    profile_id: 0,
    module_base: None,
    module_size: None,
    generation: None,
    target
  }
}

pub(crate) fn format_hook_failure(
  stage: &str,
  binding: BindingId,
  context: HookDiagnosticContext,
  reason: HookDiagnosticReason
) -> String {
  let module_base = context
    .module_base
    .map_or_else(|| String::from("unknown"), |value| format!("0x{value:x}"));
  let module_size = context
    .module_size
    .map_or_else(|| String::from("unknown"), |value| value.to_string());
  let generation = context
    .generation
    .map_or_else(|| String::from("unknown"), |value| value.to_string());
  let target = context
    .target
    .map_or_else(|| String::from("unknown"), |value| format!("0x{value:x}"));
  format!(
    "FFXIV hook diagnostic stage={stage} binding_id={}::{}::{}|{} profile_id={} module_base={module_base} module_size={module_size} generation={generation} target={target} reason={reason:?}",
    binding.namespace, binding.type_name, binding.member, binding.overload, context.profile_id
  )
}

pub(crate) fn report_hook_failure(
  stage: &str,
  context: HookDiagnosticContext,
  reason: HookDiagnosticReason
) -> AnStatus {
  report_hook_failure_for(FFXIV_CHAT_BINDING_ID, stage, context, reason)
}

pub(crate) fn report_hook_failure_for(
  binding: BindingId,
  stage: &str,
  context: HookDiagnosticContext,
  reason: HookDiagnosticReason
) -> AnStatus {
  if HOOK_DIAGNOSTIC_WARNED.set(()).is_ok() {
    log::warn!("{}", format_hook_failure(stage, binding, context, reason));
  }
  AN_STATUS_NOT_READY
}

fn runtime_diagnostic_reason(error: RuntimeError) -> HookDiagnosticReason {
  match error {
    RuntimeError::Context(error) => HookDiagnosticReason::Context(error),
    other => HookDiagnosticReason::Runtime(other)
  }
}

/// Profile provenance. No player offsets, handwritten player storage, or
/// independent chat-signature table are part of this contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceProfile {
  pub version: &'static str,
  pub source_commit: &'static str,
  pub ir_schema: u16,
  pub ir_sha256: &'static str,
  pub profile_manifest_path: &'static str,
  pub profile_manifest_sha256: &'static str
}

pub const FFXIV_SOURCE_COMMIT: &str = crate::profiles::SOURCE_COMMIT;
pub const FFXIV_SOURCE_URL: &str = "https://raw.githubusercontent.com/aers/FFXIVClientStructs/cbc865fb8a24b434db4437daa565e024e4285f7b/FFXIVClientStructs/FFXIV/Client/Game/Control/Control.cs";
pub const FFXIV_CHAT_SOURCE_URL: &str = "https://raw.githubusercontent.com/aers/FFXIVClientStructs/cbc865fb8a24b434db4437daa565e024e4285f7b/FFXIVClientStructs/FFXIV/Component/Shell/ShellCommands.cs";

pub const FFXIV_SOURCE_PROFILE: SourceProfile = SourceProfile {
  version: crate::profiles::SOURCE_VERSION,
  source_commit: crate::profiles::SOURCE_COMMIT,
  ir_schema: IR_SCHEMA,
  ir_sha256: IR_SHA256,
  profile_manifest_path: PROFILE_MANIFEST_PATH,
  profile_manifest_sha256: "2214d3296f0bc1aa9857c2b89e5d1d060e53d8a01e232575c2cda1d6a03106a6"
};

fn source_profile_for(profile: &BuildProfile) -> SourceProfile {
  SourceProfile {
    version: profile.provenance.source_version,
    source_commit: profile.provenance.source_commit,
    ir_schema: profile.provenance.ir_schema,
    ir_sha256: profile.provenance.ir_sha256,
    profile_manifest_path: profile.catalog.path,
    profile_manifest_sha256: profile.provenance.profile_manifest_sha256
  }
}

/// Production remains empty until an executable digest and generated profile
/// are reviewed together. The profile catalog is the sole review authority.

#[derive(Default, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FfxivGameVersion {
  pub year: u32,
  pub month: u32,
  pub day: u32,
  pub major: u32,
  pub minor: u32
}

impl FromStr for FfxivGameVersion {
  type Err = String;

  fn from_str(version: &str) -> Result<Self, Self::Err> {
    if version.is_empty() {
      return Ok(Self::default());
    }
    let parts = version
      .split('.')
      .map(|part| {
        part
          .parse::<u32>()
          .map_err(|_| String::from("invalid FFXIV version component"))
      })
      .collect::<Result<Vec<_>, _>>()?;
    match parts.as_slice() {
      [year] => Ok(Self {
        year: *year,
        ..Self::default()
      }),
      [year, month] => Ok(Self {
        year: *year,
        month: *month,
        ..Self::default()
      }),
      [year, month, day] => Ok(Self {
        year: *year,
        month: *month,
        day: *day,
        ..Self::default()
      }),
      [year, month, day, major] => Ok(Self {
        year: *year,
        month: *month,
        day: *day,
        major: *major,
        ..Self::default()
      }),
      [year, month, day, major, minor] => Ok(Self {
        year: *year,
        month: *month,
        day: *day,
        major: *major,
        minor: *minor
      }),
      _ => Err(String::from("invalid FFXIV version component count"))
    }
  }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedIdentity {
  pub executable_name: String,
  pub version: String,
  pub machine: u32,
  pub sha256: [u8; 32]
}

/// Process-tied FFXIV data locations.  This is deliberately an adapter-local
/// Rust value: it is not copied into the plugin ABI and is only constructed
/// from the selected main executable module path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FfxivGamePaths {
  pub(crate) game_root: PathBuf,
  pub(crate) sqpack: PathBuf,
  pub(crate) version_file: PathBuf
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GamePathError {
  NotAbsolute,
  Ambiguous,
  WrongExecutable,
  Symlinked
}

/// Derive the only supported FFXIV data candidate from the selected process
/// image.  This function intentionally does not inspect archives or game
/// files; validation and opening belong to the later data-reader phase.
pub(crate) fn derive_game_paths(module_path: &Path) -> Result<FfxivGamePaths, GamePathError> {
  if !module_path.is_absolute() {
    return Err(GamePathError::NotAbsolute);
  }
  if module_path
    .components()
    .any(|component| matches!(component, Component::CurDir | Component::ParentDir))
  {
    return Err(GamePathError::Ambiguous);
  }
  let executable = module_path
    .file_name()
    .and_then(|name| name.to_str())
    .ok_or(GamePathError::WrongExecutable)?;
  if !executable.eq_ignore_ascii_case(FFXIV_EXE) {
    return Err(GamePathError::WrongExecutable);
  }
  let game_root = module_path.parent().ok_or(GamePathError::Ambiguous)?.to_owned();
  let game_directory = game_root
    .file_name()
    .and_then(|name| name.to_str())
    .ok_or(GamePathError::Ambiguous)?;
  if !game_directory.eq_ignore_ascii_case("game") {
    return Err(GamePathError::Ambiguous);
  }
  if path_contains_symlink(module_path) {
    return Err(GamePathError::Symlinked);
  }
  Ok(FfxivGamePaths {
    sqpack: game_root.join("sqpack"),
    version_file: game_root.join("ffxivgame.ver"),
    game_root
  })
}

/// Metadata-only symlink check.  Missing fixture leaves are allowed because
/// this phase discovers paths rather than opening game data.
fn path_contains_symlink(path: &Path) -> bool {
  let mut current = Some(path);
  while let Some(candidate) = current {
    match std::fs::symlink_metadata(candidate) {
      Ok(metadata) if metadata.file_type().is_symlink() => return true,
      Ok(_) => {}
      Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
      Err(_) => return true
    }
    current = candidate.parent();
  }
  false
}

#[derive(Clone)]
pub struct VerifiedChatTarget {
  address: u64,
  base: u64,
  size: u64,
  generation: u64,
  module: Option<RetainedModuleHandle>,
  runtime: Option<Arc<FfxivNativeRuntime<'static>>>,
  hook: Option<Arc<PreparedHook>>
}

impl VerifiedChatTarget {
  pub fn address(&self) -> u64 {
    self.address
  }
  pub fn base(&self) -> u64 {
    self.base
  }
  pub fn size(&self) -> u64 {
    self.size
  }
  pub fn generation(&self) -> u64 {
    self.generation
  }
  pub fn module(&self) -> Option<&RetainedModuleHandle> {
    self.module.as_ref()
  }

  pub(crate) fn runtime(&self) -> Option<Arc<FfxivNativeRuntime<'static>>> {
    self.runtime.clone()
  }

  pub(crate) fn prepared_hook(&self) -> Option<Arc<PreparedHook>> {
    self.hook.clone()
  }

  /// Revalidate the generated hook target and retain its admission owner until
  /// this target is dropped. A synthetic or detached target fails closed.
  pub fn revalidate(&self) -> Result<(), AnStatus> {
    let Some(runtime) = self.runtime.as_ref() else {
      return Err(report_hook_failure(
        "target_revalidate",
        unavailable_hook_diagnostic_context(Some(self.address)),
        HookDiagnosticReason::MissingRuntime
      ));
    };
    let Some(hook) = self.hook.as_ref() else {
      return Err(report_hook_failure(
        "target_revalidate",
        hook_diagnostic_context(runtime, Some(self.address)),
        HookDiagnosticReason::MissingHook
      ));
    };
    let context = match runtime.context() {
      Ok(context) => context,
      Err(error) => {
        let status = runtime_status(error);
        report_hook_failure(
          "target_revalidate",
          hook_diagnostic_context(runtime, Some(self.address)),
          runtime_diagnostic_reason(error)
        );
        return Err(status);
      }
    };
    let address = match hook.revalidate(&context) {
      Ok(address) => address,
      Err(error) => {
        return Err(report_hook_failure(
          "target_revalidate",
          hook_diagnostic_context(runtime, Some(self.address)),
          HookDiagnosticReason::Context(error)
        ));
      }
    };
    let metadata = runtime.module().metadata();
    if address != self.address ||
      context.generation() != self.generation ||
      metadata.base != self.base ||
      metadata.size != self.size
    {
      return Err(report_hook_failure(
        "target_revalidate",
        hook_diagnostic_context(runtime, Some(address)),
        HookDiagnosticReason::TargetMetadataMismatch
      ));
    }
    Ok(())
  }

  #[cfg(test)]
  pub(crate) fn test_synthetic(address: u64, base: u64, size: u64, generation: u64) -> Self {
    Self {
      address,
      base,
      size,
      generation,
      module: None,
      runtime: None,
      hook: None
    }
  }
}

pub trait MemoryReader: Send + Sync {
  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), AnStatus>;
  fn query(&self, address: u64) -> Result<AnMemoryRegionV1, AnStatus>;
  fn scan_exact(&self, start: u64, length: u64, pattern: &[u8], mask: &[u8], expected: u32) -> Result<u64, AnStatus>;
  fn retained_module(&self) -> Option<RetainedModuleHandle> {
    None
  }
  /// Rust-only path handoff.  The production reader obtains this from the
  /// retained module lease; fixture readers may provide a controlled path
  /// without creating a loader handle.
  fn retained_module_path(&self) -> Option<PathBuf> {
    self.retained_module().map(|module| module.module_path().to_owned())
  }
}

pub struct ServicesReader {
  services: CommonServices,
  session_id: u64,
  module: AnModuleV1,
  retained: Option<RetainedModuleHandle>
}

impl ServicesReader {
  pub fn new(services: CommonServices, session_id: u64, module: AnModuleV1) -> Self {
    Self {
      services,
      session_id,
      module,
      retained: None
    }
  }

  pub fn new_retained(
    services: CommonServices,
    session_id: u64,
    module: AnModuleV1,
    retained: RetainedModuleHandle
  ) -> Self {
    Self {
      services,
      session_id,
      module,
      retained: Some(retained)
    }
  }

  pub fn module(&self) -> AnModuleV1 {
    self.module
  }
}

impl Drop for ServicesReader {
  fn drop(&mut self) {
    let _ = self
      .services
      .close_module(self.session_id, self.module.handle, self.module.generation);
  }
}

impl MemoryReader for ServicesReader {
  fn retained_module(&self) -> Option<RetainedModuleHandle> {
    self.retained.clone()
  }

  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), AnStatus> {
    let (status, count) = unsafe { self.services.read(address, output.as_mut_ptr(), output.len() as u64) };
    if status == AN_OK && count == output.len() as u64 {
      Ok(())
    } else {
      Err(if status == AN_OK { AN_STATUS_FAULT } else { status })
    }
  }

  fn query(&self, address: u64) -> Result<AnMemoryRegionV1, AnStatus> {
    self.services.query(address)
  }

  fn scan_exact(&self, start: u64, length: u64, pattern: &[u8], mask: &[u8], expected: u32) -> Result<u64, AnStatus> {
    let offset = start.checked_sub(self.module.base).ok_or(AN_STATUS_FAULT)?;
    self
      .services
      .scan(
        self.session_id,
        self.module.handle,
        self.module.generation,
        offset,
        length,
        pattern,
        mask,
        expected
      )
      .map_err(|error| error.status)
      .and_then(|matches| matches.first().copied().ok_or(AN_STATUS_NOT_FOUND))
  }
}

trait ChatProvider: Send + Sync {
  fn verified_chat_target(&self, runtime: Arc<FfxivNativeRuntime<'static>>) -> Result<VerifiedChatTarget, AnStatus>;
  fn verified_incoming_chat_target(
    &self,
    runtime: Arc<FfxivNativeRuntime<'static>>
  ) -> Result<VerifiedChatTarget, AnStatus>;
  fn incoming_chat_target(&self, runtime: Arc<FfxivNativeRuntime<'static>>) -> TargetResolution;
}

struct FfxivProvider<R> {
  reader: R,
  module: AnModuleV1
}

impl<R: MemoryReader> FfxivProvider<R> {
  fn resolve(reader: R, module: AnModuleV1) -> Result<Self, AnStatus> {
    parse_text_range(&reader, module)?;
    Ok(Self { reader, module })
  }

  fn resolve_hook_target<B: Binding>(
    &self,
    runtime: Arc<FfxivNativeRuntime<'static>>,
    binding: BindingId
  ) -> Result<VerifiedChatTarget, TargetResolutionError> {
    let context = match runtime.context() {
      Ok(context) => context,
      Err(error) => {
        let status = runtime_status(error);
        report_hook_failure_for(
          binding,
          "context",
          hook_diagnostic_context(&runtime, None),
          runtime_diagnostic_reason(error)
        );
        return Err(TargetResolutionError::Global(status));
      }
    };
    let hook = match context.prepare_hook::<B>(None) {
      Ok(hook) => hook,
      Err(error) => {
        let resolution = target_resolution_error(error);
        if !matches!(resolution, TargetResolutionError::Absent) {
          report_hook_failure_for(
            binding,
            "prepare_hook",
            hook_diagnostic_context(&runtime, None),
            HookDiagnosticReason::Context(error)
          );
        }
        return Err(resolution);
      }
    };
    let target = match hook.revalidate(&context) {
      Ok(target) => target,
      Err(error) => {
        report_hook_failure_for(
          binding,
          "prepare_hook_revalidate",
          hook_diagnostic_context(&runtime, None),
          HookDiagnosticReason::Context(error)
        );
        return Err(TargetResolutionError::Global(runtime_status(RuntimeError::Context(
          error
        ))));
      }
    };
    Ok(VerifiedChatTarget {
      address: target,
      base: runtime.module().metadata().base,
      size: runtime.module().metadata().size,
      generation: runtime.module().generation(),
      module: Some(runtime.module().clone()),
      runtime: Some(runtime),
      hook: Some(Arc::new(hook))
    })
  }

  fn resolve_chat_target(&self, runtime: Arc<FfxivNativeRuntime<'static>>) -> Result<VerifiedChatTarget, AnStatus> {
    let result = match runtime.selected_families().implementation() {
      crate::profiles::NativeImplementation::Pinned => {
        self.resolve_hook_target::<ShellCommandsTryInvokeDebugCommandBinding>(runtime, FFXIV_CHAT_BINDING_ID)
      }
      crate::profiles::NativeImplementation::Recovered33 { .. } => {
        use andromeda_ffxiv_api::native::recovered33::binding_metadata::Binding_fba0b11602ba;
        self.resolve_hook_target::<Binding_fba0b11602ba>(runtime, Binding_fba0b11602ba::SPEC.id)
      }
    };
    result.map_err(TargetResolutionError::status)
  }

  fn resolve_incoming_chat_target_status(
    &self,
    runtime: Arc<FfxivNativeRuntime<'static>>
  ) -> Result<VerifiedChatTarget, AnStatus> {
    self
      .resolve_hook_target::<chat_candidate::Binding_bbac454dc957>(runtime, FFXIV_INCOMING_CHAT_BINDING_ID)
      .map_err(TargetResolutionError::status)
  }

  fn resolve_incoming_chat_target(&self, runtime: Arc<FfxivNativeRuntime<'static>>) -> TargetResolution {
    match self.resolve_hook_target::<chat_candidate::Binding_bbac454dc957>(runtime, FFXIV_INCOMING_CHAT_BINDING_ID) {
      Ok(target) => TargetResolution::Ready(target),
      Err(TargetResolutionError::Absent) => TargetResolution::Absent,
      Err(TargetResolutionError::Global(status)) => TargetResolution::Global(status)
    }
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TargetResolutionError {
  Absent,
  Global(AnStatus)
}

impl TargetResolutionError {
  fn status(self) -> AnStatus {
    match self {
      Self::Absent => AN_STATUS_NOT_READY,
      Self::Global(status) => status
    }
  }
}

fn target_resolution_error(error: ContextError) -> TargetResolutionError {
  match error {
    // These errors prove that this optional binding is not present in the
    // selected preparation profile. Provider NotReady is deliberately not in
    // this arm: it means authority/preparation is unavailable, not absent.
    ContextError::Binding(
      andromeda_native::support::BindingError::MissingProfileEntry |
      andromeda_native::support::BindingError::MissingEntry
    ) |
    ContextError::SignatureNotFound => TargetResolutionError::Absent,
    _ => TargetResolutionError::Global(runtime_status(RuntimeError::Context(error)))
  }
}

impl<R: MemoryReader> ChatProvider for FfxivProvider<R> {
  fn verified_chat_target(&self, runtime: Arc<FfxivNativeRuntime<'static>>) -> Result<VerifiedChatTarget, AnStatus> {
    self.resolve_chat_target(runtime)
  }

  fn verified_incoming_chat_target(
    &self,
    runtime: Arc<FfxivNativeRuntime<'static>>
  ) -> Result<VerifiedChatTarget, AnStatus> {
    self.resolve_incoming_chat_target_status(runtime)
  }

  fn incoming_chat_target(&self, runtime: Arc<FfxivNativeRuntime<'static>>) -> TargetResolution {
    self.resolve_incoming_chat_target(runtime)
  }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
  Unavailable(AnStatus),
  Ready
}

pub(crate) enum TargetResolution {
  Absent,
  Ready(VerifiedChatTarget),
  Global(AnStatus)
}

pub struct GameRegistry {
  identity: Option<ObservedIdentity>,
  availability: Availability,
  source_profile: SourceProfile,
  selected_profile: Option<crate::profiles::SelectedFamilies<'static>>,
  game_paths: Option<FfxivGamePaths>,
  module: Option<RetainedModuleHandle>,
  provider: Option<Box<dyn ChatProvider>>
}

impl GameRegistry {
  pub fn new() -> Self {
    Self {
      identity: None,
      availability: Availability::Unavailable(AN_STATUS_NOT_READY),
      source_profile: FFXIV_SOURCE_PROFILE,
      selected_profile: None,
      game_paths: None,
      module: None,
      provider: None
    }
  }

  pub fn availability(&self) -> Availability {
    self.availability
  }
  pub fn observed_identity(&self) -> Option<&ObservedIdentity> {
    self.identity.as_ref()
  }
  pub fn source_profile(&self) -> SourceProfile {
    self.source_profile
  }

  pub(crate) fn selected_profile(&self) -> Option<&'static BuildProfile> {
    self.selected_profile.map(|selected| selected.profile())
  }

  pub(crate) fn selected_families(&self) -> Option<crate::profiles::SelectedFamilies<'static>> {
    self.selected_profile
  }

  pub(crate) fn module(&self) -> Option<&RetainedModuleHandle> {
    self.module.as_ref()
  }

  pub(crate) fn game_paths(&self) -> Option<&FfxivGamePaths> {
    self.game_paths.as_ref()
  }

  pub(crate) fn fingerprint(&self) -> Option<GenericBuildFingerprint> {
    self
      .identity
      .as_ref()
      .map(|identity| crate::profiles::ffxiv_identity(identity.sha256))
  }

  pub fn verified_chat_target(
    &self,
    runtime: Arc<FfxivNativeRuntime<'static>>
  ) -> Result<VerifiedChatTarget, AnStatus> {
    self
      .provider
      .as_ref()
      .ok_or(match self.availability {
        Availability::Unavailable(status) => status,
        Availability::Ready => AN_STATUS_NOT_READY
      })?
      .verified_chat_target(runtime)
  }

  pub(crate) fn verified_incoming_chat_target(
    &self,
    runtime: Arc<FfxivNativeRuntime<'static>>
  ) -> Result<VerifiedChatTarget, AnStatus> {
    self
      .provider
      .as_ref()
      .ok_or(match self.availability {
        Availability::Unavailable(status) => status,
        Availability::Ready => AN_STATUS_NOT_READY
      })?
      .verified_incoming_chat_target(runtime)
  }

  pub(crate) fn incoming_chat_target(&self, runtime: Arc<FfxivNativeRuntime<'static>>) -> TargetResolution {
    let Some(provider) = self.provider.as_ref() else {
      return match self.availability {
        // The registry has explicitly not selected a usable provider yet.
        Availability::Unavailable(AN_STATUS_NOT_READY) => TargetResolution::Absent,
        Availability::Unavailable(status) => TargetResolution::Global(status),
        Availability::Ready => TargetResolution::Global(AN_STATUS_FAULT)
      };
    };
    provider.incoming_chat_target(runtime)
  }

  pub fn from_services(services: CommonServices, session_id: u64, version: &str) -> Result<Self, AnStatus> {
    Self::from_services_with_catalog(
      services,
      session_id,
      version,
      crate::profiles::reviewed_production_profiles()
    )
  }

  pub(crate) fn from_services_with_catalog(
    services: CommonServices,
    session_id: u64,
    version: &str,
    catalog: &'static [BuildProfile]
  ) -> Result<Self, AnStatus> {
    Self::from_services_with_locator(services, session_id, version, catalog, None)
  }

  pub(crate) fn from_services_with_locator(
    services: CommonServices,
    session_id: u64,
    version: &str,
    catalog: &'static [BuildProfile],
    locator: Option<
      &(dyn Fn(&CommonServices, u64) -> Result<(AnModuleV1, RetainedModuleHandle), AnStatus> + Send + Sync)
    >
  ) -> Result<Self, AnStatus> {
    // The only non-production locator is the cfg(test) DLL fixture hook.  It
    // must not be allowed to masquerade as a process-tied FFXIV data path.
    let require_game_paths = locator.is_none();
    let (module, retained) = if let Some(locator) = locator {
      locator(&services, session_id)?
    } else {
      services.open_module_retained(session_id, "")?
    };
    let executable_name = match locator {
      Some(_) => FFXIV_EXE.to_owned(),
      None => match current_executable_name() {
        Some(name) => name,
        None => {
          let _ = services.close_module(session_id, module.handle, module.generation);
          return Err(AN_STATUS_FAULT);
        }
      }
    };
    let identity = ObservedIdentity {
      executable_name,
      version: version.to_owned(),
      machine: module.machine,
      sha256: module.sha256
    };
    Self::from_reader_with_path_policy(
      identity,
      module,
      ServicesReader::new_retained(services, session_id, module, retained),
      catalog,
      require_game_paths
    )
  }

  fn from_reader<R: MemoryReader + 'static>(
    identity: ObservedIdentity,
    module: AnModuleV1,
    reader: R,
    catalog: &'static [BuildProfile]
  ) -> Result<Self, AnStatus> {
    Self::from_reader_with_path_policy(identity, module, reader, catalog, true)
  }

  fn from_reader_with_path_policy<R: MemoryReader + 'static>(
    identity: ObservedIdentity,
    module: AnModuleV1,
    reader: R,
    catalog: &'static [BuildProfile],
    require_game_paths: bool
  ) -> Result<Self, AnStatus> {
    if identity.machine != module.machine || identity.sha256 != module.sha256 {
      return Err(AN_STATUS_FAULT);
    }
    if identity.machine != AMD64_MACHINE {
      return Err(AN_STATUS_NOT_READY);
    }
    let fingerprint = crate::profiles::ffxiv_identity(identity.sha256);
    let families =
      crate::profiles::select_families(catalog, &fingerprint, &identity.version).map_err(profile_status)?;
    let selected = families.profile();
    if selected.fingerprint != fingerprint || !selected.fingerprint.target.module.eq_ignore_ascii_case(FFXIV_EXE) {
      return Err(AN_STATUS_NOT_READY);
    }
    if !identity.executable_name.eq_ignore_ascii_case(FFXIV_EXE) {
      return Err(AN_STATUS_NOT_READY);
    }
    let retained = reader.retained_module();
    let game_paths = if require_game_paths {
      reader
        .retained_module_path()
        .and_then(|module_path| derive_game_paths(&module_path).ok())
    } else {
      None
    };
    let provider = match families.implementation() {
      crate::profiles::NativeImplementation::Pinned | crate::profiles::NativeImplementation::Recovered33 { .. } => {
        FfxivProvider::resolve(reader, module)?
      }
    };
    Ok(Self {
      identity: Some(identity),
      availability: Availability::Ready,
      source_profile: source_profile_for(selected),
      selected_profile: Some(families),
      game_paths,
      module: retained,
      provider: Some(Box::new(provider))
    })
  }
}

impl Default for GameRegistry {
  fn default() -> Self {
    Self::new()
  }
}

fn profile_status(error: crate::profiles::ProfileError) -> AnStatus {
  match error {
    crate::profiles::ProfileError::InvalidProvenance |
    crate::profiles::ProfileError::InvalidIdentity |
    crate::profiles::ProfileError::CanonicalBinding(_) |
    crate::profiles::ProfileError::ContractMismatch |
    crate::profiles::ProfileError::SchemaMismatch |
    crate::profiles::ProfileError::MixedModuleRoutes => AN_STATUS_FAULT,
    crate::profiles::ProfileError::MissingCanonicalBindings |
    crate::profiles::ProfileError::DigestRequired |
    crate::profiles::ProfileError::UnknownBuild |
    crate::profiles::ProfileError::AmbiguousBuild => AN_STATUS_NOT_READY
  }
}

fn runtime_status(error: RuntimeError) -> AnStatus {
  match error {
    RuntimeError::Profile(_) | RuntimeError::Native(_) | RuntimeError::Context(_) | RuntimeError::Inactive => {
      AN_STATUS_NOT_READY
    }
  }
}

fn current_executable_name() -> Option<String> {
  current_executable_path()?
    .file_name()
    .and_then(|name| name.to_str())
    .map(ToOwned::to_owned)
}

pub fn read_game_version() -> Option<String> {
  let executable = current_executable_path()?;
  let executable_name = executable.file_name()?.to_str()?;
  if !executable_name.eq_ignore_ascii_case(FFXIV_EXE) {
    return None;
  }
  let version_file = executable.parent()?.join("ffxivgame.ver");
  let value = std::fs::read_to_string(version_file).ok()?.trim().to_owned();
  value.parse::<FfxivGameVersion>().ok()?;
  (!value.is_empty()).then_some(value)
}

fn current_executable_path() -> Option<PathBuf> {
  use windows::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW};
  let module = unsafe { GetModuleHandleW(None).ok()? };
  let mut buffer = vec![0u16; 512];
  loop {
    let length = unsafe { GetModuleFileNameW(Some(module), &mut buffer) } as usize;
    if length == 0 {
      return None;
    }
    if length < buffer.len() - 1 {
      return Some(PathBuf::from(OsString::from_wide(&buffer[..length])));
    }
    if buffer.len() >= 32768 {
      return None;
    }
    buffer.resize(buffer.len() * 2, 0);
  }
}

#[derive(Clone, Copy)]
struct TextRange {
  start: u64,
  length: u64
}

fn parse_text_range<R: MemoryReader>(reader: &R, module: AnModuleV1) -> Result<TextRange, AnStatus> {
  let mut dos = [0u8; 64];
  read_module(reader, module, 0, &mut dos)?;
  if u16::from_le_bytes([dos[0], dos[1]]) != 0x5a4d {
    return Err(AN_STATUS_FAULT);
  }
  let pe_offset = i32::from_le_bytes([dos[0x3c], dos[0x3d], dos[0x3e], dos[0x3f]]);
  if pe_offset < 0 {
    return Err(AN_STATUS_FAULT);
  }
  let pe_offset = pe_offset as u64;
  let mut fixed = [0u8; 24];
  read_module(reader, module, pe_offset, &mut fixed)?;
  if u32::from_le_bytes(fixed[0..4].try_into().unwrap()) != 0x0000_4550 ||
    u16::from_le_bytes(fixed[4..6].try_into().unwrap()) != IMAGE_FILE_MACHINE_AMD64
  {
    return Err(AN_STATUS_FAULT);
  }
  let sections = u16::from_le_bytes(fixed[6..8].try_into().unwrap()) as usize;
  let optional_size = u16::from_le_bytes(fixed[20..22].try_into().unwrap()) as usize;
  if sections == 0 || sections > 96 || optional_size < 60 || optional_size > 0x1000 {
    return Err(AN_STATUS_FAULT);
  }
  let optional_offset = pe_offset.checked_add(24).ok_or(AN_STATUS_FAULT)?;
  let mut optional = vec![0u8; optional_size];
  read_module(reader, module, optional_offset, &mut optional)?;
  if u16::from_le_bytes(optional[0..2].try_into().unwrap()) != IMAGE_NT_OPTIONAL_HDR64_MAGIC ||
    u32::from_le_bytes(optional[56..60].try_into().unwrap()) as u64 != module.size
  {
    return Err(AN_STATUS_FAULT);
  }
  let section_offset = optional_offset
    .checked_add(optional_size as u64)
    .ok_or(AN_STATUS_FAULT)?;
  let section_bytes = sections.checked_mul(40).ok_or(AN_STATUS_FAULT)?;
  let mut headers = vec![0u8; section_bytes];
  read_module(reader, module, section_offset, &mut headers)?;
  let mut text = None;
  for section in headers.chunks_exact(40) {
    if &section[..8] != b".text\0\0\0" {
      continue;
    }
    if text.is_some() {
      return Err(AN_STATUS_AMBIGUOUS);
    }
    let virtual_size = u32::from_le_bytes(section[8..12].try_into().unwrap()) as u64;
    let virtual_address = u32::from_le_bytes(section[12..16].try_into().unwrap()) as u64;
    let characteristics = u32::from_le_bytes(section[36..40].try_into().unwrap());
    if virtual_size == 0 ||
      virtual_size > MAX_TEXT_BYTES ||
      characteristics & (IMAGE_SCN_MEM_EXECUTE | IMAGE_SCN_MEM_READ) != (IMAGE_SCN_MEM_EXECUTE | IMAGE_SCN_MEM_READ)
    {
      return Err(AN_STATUS_FAULT);
    }
    let start = module.base.checked_add(virtual_address).ok_or(AN_STATUS_FAULT)?;
    if virtual_address.checked_add(virtual_size).ok_or(AN_STATUS_FAULT)? > module.size ||
      !covers_executable_readable(reader.query(start)?, start, virtual_size)
    {
      return Err(AN_STATUS_FAULT);
    }
    text = Some(TextRange {
      start,
      length: virtual_size
    });
  }
  text.ok_or(AN_STATUS_NOT_FOUND)
}

fn read_module<R: MemoryReader>(
  reader: &R,
  module: AnModuleV1,
  offset: u64,
  output: &mut [u8]
) -> Result<(), AnStatus> {
  let address = module.base.checked_add(offset).ok_or(AN_STATUS_FAULT)?;
  if offset.checked_add(output.len() as u64).ok_or(AN_STATUS_FAULT)? > module.size {
    return Err(AN_STATUS_FAULT);
  }
  reader.read_exact(address, output)
}

fn covers_readable(region: AnMemoryRegionV1, address: u64, length: u64) -> bool {
  let Some(end) = address.checked_add(length) else {
    return false;
  };
  let Some(region_end) = region.base.checked_add(region.size) else {
    return false;
  };
  region.state == MEM_COMMIT && region.base <= address && region_end >= end && is_readable(region.protection)
}
fn covers_executable_readable(region: AnMemoryRegionV1, address: u64, length: u64) -> bool {
  covers_readable(region, address, length) && is_executable(region.protection)
}
fn is_readable(protection: u32) -> bool {
  matches!(
    protection & 0xff,
    PAGE_READONLY |
      PAGE_READWRITE |
      PAGE_WRITECOPY |
      PAGE_EXECUTE_READ |
      PAGE_EXECUTE_READWRITE |
      PAGE_EXECUTE_WRITECOPY
  )
}
fn is_executable(protection: u32) -> bool {
  matches!(
    protection & 0xff,
    PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY
  )
}

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_abi::AnHeader;
  use andromeda_native::support::BindingRoute;
  use std::sync::{Arc, Mutex};
  const BASE: u64 = 0x1_0000_00;
  const IMAGE_SIZE: usize = 0x6000;
  const TEXT_OFFSET: usize = 0x1000;
  const CHAT_OFFSET: usize = TEXT_OFFSET + 0x120;
  #[derive(Clone)]
  struct Fixture {
    bytes: Arc<Mutex<Vec<u8>>>,
    base: u64
  }
  impl MemoryReader for Fixture {
    fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), AnStatus> {
      let bytes = self.bytes.lock().unwrap();
      let start =
        usize::try_from(address.checked_sub(self.base).ok_or(AN_STATUS_FAULT)?).map_err(|_| AN_STATUS_FAULT)?;
      output.copy_from_slice(
        bytes
          .get(start..start.checked_add(output.len()).ok_or(AN_STATUS_FAULT)?)
          .ok_or(AN_STATUS_FAULT)?
      );
      Ok(())
    }
    fn query(&self, address: u64) -> Result<AnMemoryRegionV1, AnStatus> {
      if address < self.base || address >= self.base + IMAGE_SIZE as u64 {
        return Err(AN_STATUS_FAULT);
      }
      Ok(AnMemoryRegionV1 {
        header: AnHeader::default(),
        base: self.base,
        size: IMAGE_SIZE as u64,
        protection: PAGE_EXECUTE_READWRITE,
        state: MEM_COMMIT,
        kind: 0,
        reserved: 0
      })
    }
    fn scan_exact(&self, start: u64, length: u64, pattern: &[u8], mask: &[u8], expected: u32) -> Result<u64, AnStatus> {
      let bytes = self.bytes.lock().unwrap();
      let start = usize::try_from(start.checked_sub(self.base).ok_or(AN_STATUS_FAULT)?).map_err(|_| AN_STATUS_FAULT)?;
      let haystack = bytes.get(start..start + length as usize).ok_or(AN_STATUS_FAULT)?;
      let mut found = None;
      for index in 0..=haystack.len().saturating_sub(pattern.len()) {
        if pattern
          .iter()
          .zip(mask)
          .zip(&haystack[index..])
          .all(|((expected, mask), actual)| *mask == 0 || expected == actual)
        {
          if found.is_some() {
            return Err(AN_STATUS_AMBIGUOUS);
          }
          found = Some(index);
        }
      }
      if expected == 1 {
        found
          .map(|offset| self.base + start as u64 + offset as u64)
          .ok_or(AN_STATUS_NOT_FOUND)
      } else {
        Err(AN_STATUS_AMBIGUOUS)
      }
    }
  }
  fn module() -> AnModuleV1 {
    AnModuleV1 {
      header: AnHeader::default(),
      handle: BASE,
      generation: 9,
      base: BASE,
      size: IMAGE_SIZE as u64,
      timestamp: 0,
      machine: AMD64_MACHINE,
      sha256: [7; 32]
    }
  }
  fn fixture() -> Fixture {
    let mut bytes = vec![0u8; IMAGE_SIZE];
    bytes[0..2].copy_from_slice(b"MZ");
    bytes[0x3c..0x40].copy_from_slice(&0x80i32.to_le_bytes());
    let pe = 0x80;
    bytes[pe..pe + 4].copy_from_slice(&0x0000_4550u32.to_le_bytes());
    bytes[pe + 4..pe + 6].copy_from_slice(&IMAGE_FILE_MACHINE_AMD64.to_le_bytes());
    bytes[pe + 6..pe + 8].copy_from_slice(&2u16.to_le_bytes());
    bytes[pe + 20..pe + 22].copy_from_slice(&0xf0u16.to_le_bytes());
    let optional = pe + 24;
    bytes[optional..optional + 2].copy_from_slice(&IMAGE_NT_OPTIONAL_HDR64_MAGIC.to_le_bytes());
    bytes[optional + 56..optional + 60].copy_from_slice(&(IMAGE_SIZE as u32).to_le_bytes());
    let sections = optional + 0xf0;
    bytes[sections..sections + 5].copy_from_slice(b".text");
    bytes[sections + 8..sections + 12].copy_from_slice(&0x1000u32.to_le_bytes());
    bytes[sections + 12..sections + 16].copy_from_slice(&(TEXT_OFFSET as u32).to_le_bytes());
    bytes[sections + 36..sections + 40].copy_from_slice(&(IMAGE_SCN_MEM_EXECUTE | IMAGE_SCN_MEM_READ).to_le_bytes());
    let data = sections + 40;
    bytes[data..data + 5].copy_from_slice(b".data");
    bytes[data + 8..data + 12].copy_from_slice(&0x3000u32.to_le_bytes());
    bytes[data + 12..data + 16].copy_from_slice(&0x2000u32.to_le_bytes());
    bytes[data + 36..data + 40].copy_from_slice(&(IMAGE_SCN_MEM_READ | 0x8000_0000).to_le_bytes());
    let signature = andromeda_ffxiv_api::native::bindings::SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY;
    let BindingRoute::Direct(route) = signature.route else {
      panic!("canonical chat route is direct")
    };
    bytes[CHAT_OFFSET..CHAT_OFFSET + route.signature.bytes().len()].copy_from_slice(route.signature.bytes());
    let displacement = 0i32;
    bytes[CHAT_OFFSET + 1..CHAT_OFFSET + 5].copy_from_slice(&displacement.to_le_bytes());
    Fixture {
      bytes: Arc::new(Mutex::new(bytes)),
      base: BASE
    }
  }
  fn identity(digest: u8) -> ObservedIdentity {
    ObservedIdentity {
      executable_name: FFXIV_EXE.to_owned(),
      version: FFXIV_SOURCE_PROFILE.version.to_owned(),
      machine: AMD64_MACHINE,
      sha256: [digest; 32]
    }
  }
  fn profile() -> &'static BuildProfile {
    let generic = Box::leak(Box::new(andromeda_native::GenericBuildProfile {
      fingerprint: crate::profiles::ffxiv_identity([7; 32]),
      opaque_version: Some(String::from("fixture")),
      bindings: &andromeda_ffxiv_api::native::bindings::PINNED_BINDING_PROFILE
    }));
    Box::leak(Box::new(BuildProfile {
      implementation: crate::profiles::NativeImplementation::Pinned,
      generic: Some(generic),
      fingerprint: generic.fingerprint.clone(),
      provenance: crate::profiles::PROVENANCE,
      catalog: crate::profiles::CATALOG,
      projection_contracts: &[],
      artifacts: None,
      execution_bindings: None,
      sheet_schema: None,
      chat: None,
      selectable: true,
      test_only: true
    }))
  }

  #[test]
  fn default_registry_is_unavailable_without_reviewed_catalog() {
    assert_eq!(
      GameRegistry::new().availability(),
      Availability::Unavailable(AN_STATUS_NOT_READY)
    );
    assert_eq!(crate::profiles::reviewed_production_profiles().len(), 2);
  }
  #[test]
  fn provider_validates_fixture_pe_before_runtime_hook_resolution() {
    let _provider = FfxivProvider::resolve(fixture(), module()).unwrap();
  }
  #[test]
  fn detached_test_target_revalidation_fails_closed() {
    let target = VerifiedChatTarget::test_synthetic(0x1234, BASE, IMAGE_SIZE as u64, 9);
    assert_eq!(target.revalidate(), Err(AN_STATUS_NOT_READY));
  }
  #[test]
  fn hook_failure_diagnostic_retains_typed_context_and_not_ready_status() {
    let message = format_hook_failure(
      "prepare_hook",
      FFXIV_CHAT_BINDING_ID,
      HookDiagnosticContext {
        profile_id: 0x1122,
        module_base: Some(BASE),
        module_size: Some(IMAGE_SIZE as u64),
        generation: Some(9),
        target: None
      },
      HookDiagnosticReason::Context(andromeda_native::support::ContextError::AmbiguousSignature)
    );
    assert!(message.contains("stage=prepare_hook"));
    assert!(message.contains("binding_id="));
    assert!(message.contains("profile_id=4386"));
    assert!(message.contains("module_base=0x1000000"));
    assert!(message.contains("target=unknown"));
    assert!(message.contains("reason=Context(AmbiguousSignature)"));
    assert_eq!(
      report_hook_failure(
        "prepare_hook",
        HookDiagnosticContext {
          profile_id: 0x1122,
          module_base: Some(BASE),
          module_size: Some(IMAGE_SIZE as u64),
          generation: Some(9),
          target: None
        },
        HookDiagnosticReason::Context(andromeda_native::support::ContextError::AmbiguousSignature)
      ),
      AN_STATUS_NOT_READY
    );
  }
  #[test]
  fn selected_profile_requires_exact_digest_and_provenance() {
    let identity = identity(7);
    assert!(
      crate::profiles::select_profile(&[profile().clone()], &crate::profiles::ffxiv_identity(identity.sha256)).is_ok()
    );
    assert!(matches!(
      crate::profiles::select_profile(&[], &crate::profiles::ffxiv_identity(identity.sha256)),
      Err(crate::profiles::ProfileError::UnknownBuild)
    ));
  }
  #[test]
  fn unknown_identity_is_rejected_before_reader_access() {
    struct NoRead;
    impl MemoryReader for NoRead {
      fn read_exact(&self, _: u64, _: &mut [u8]) -> Result<(), AnStatus> {
        panic!("unknown identity read")
      }
      fn query(&self, _: u64) -> Result<AnMemoryRegionV1, AnStatus> {
        panic!("unknown identity query")
      }
      fn scan_exact(&self, _: u64, _: u64, _: &[u8], _: &[u8], _: u32) -> Result<u64, AnStatus> {
        panic!("unknown identity scan")
      }
    }
    let mut module = module();
    module.sha256 = [3; 32];
    assert!(matches!(
      GameRegistry::from_reader(
        ObservedIdentity {
          sha256: [3; 32],
          ..identity(3)
        },
        module,
        NoRead,
        &[]
      ),
      Err(AN_STATUS_NOT_READY)
    ));
  }

  #[test]
  fn registry_requires_exact_version_module_name_machine_and_digest_before_reads() {
    struct NoRead;
    impl MemoryReader for NoRead {
      fn read_exact(&self, _: u64, _: &mut [u8]) -> Result<(), AnStatus> {
        panic!("identity mismatch reached memory reader")
      }
      fn query(&self, _: u64) -> Result<AnMemoryRegionV1, AnStatus> {
        panic!("identity mismatch reached memory query")
      }
      fn scan_exact(&self, _: u64, _: u64, _: &[u8], _: &[u8], _: u32) -> Result<u64, AnStatus> {
        panic!("identity mismatch reached signature scan")
      }
    }

    let catalog: &'static [BuildProfile] = Box::leak(Box::new([profile().clone()]));
    let mut base = identity(7);
    base.version = "fixture".into();
    let base_module = module();
    assert!(GameRegistry::from_reader(base.clone(), base_module, fixture(), catalog).is_ok());
    assert!(matches!(
      GameRegistry::from_reader(
        ObservedIdentity {
          version: "wrong-version".to_owned(),
          ..base.clone()
        },
        base_module,
        NoRead,
        catalog
      ),
      Err(AN_STATUS_NOT_READY)
    ));
    assert!(matches!(
      GameRegistry::from_reader(
        ObservedIdentity {
          executable_name: "other.exe".to_owned(),
          ..base.clone()
        },
        base_module,
        NoRead,
        catalog
      ),
      Err(AN_STATUS_NOT_READY)
    ));
    let mut wrong_machine = module();
    wrong_machine.machine = 0x014c;
    assert!(matches!(
      GameRegistry::from_reader(base.clone(), wrong_machine, NoRead, catalog),
      Err(AN_STATUS_FAULT)
    ));
    let mut wrong_arch = base.clone();
    wrong_arch.machine = wrong_machine.machine;
    assert!(matches!(
      GameRegistry::from_reader(wrong_arch, wrong_machine, NoRead, catalog),
      Err(AN_STATUS_NOT_READY)
    ));
    assert!(matches!(
      GameRegistry::from_reader(
        ObservedIdentity {
          sha256: [8; 32],
          ..base
        },
        module(),
        NoRead,
        catalog
      ),
      Err(AN_STATUS_FAULT)
    ));
  }

  #[test]
  fn registry_retains_each_selected_records_version_and_artifacts() {
    let catalog = crate::profiles::fixtures::catalog();
    for profile in catalog {
      let mut observed = identity(profile.fingerprint.digest[0]);
      observed.version = profile.provenance.source_version.into();
      let mut module = module();
      module.sha256 = observed.sha256;
      let registry = GameRegistry::from_reader(observed, module, fixture(), catalog).unwrap();
      assert!(std::ptr::eq(registry.selected_profile().unwrap(), profile));
      let source = registry.source_profile();
      assert_eq!(source.version, profile.provenance.source_version);
      assert_eq!(source.source_commit, profile.provenance.source_commit);
      assert_eq!(source.profile_manifest_path, profile.catalog.path);
      assert_eq!(source.profile_manifest_sha256, profile.catalog.sha256);
      assert_eq!(
        registry
          .selected_profile()
          .unwrap()
          .generic
          .unwrap()
          .bindings
          .profile_id,
        profile.artifacts.unwrap().bindings.profile_id
      );
    }
  }

  #[test]
  fn executable_versions_can_share_unchanged_source_artifacts() {
    let source = &crate::profiles::fixtures::catalog()[0];
    let records = ["2026.11.01.0000.0000", "2026.10.16.0000.0000"]
      .iter()
      .enumerate()
      .map(|(index, version)| {
        let mut record = source.clone();
        let generic = Box::leak(Box::new(andromeda_native::GenericBuildProfile {
          fingerprint: crate::profiles::ffxiv_identity([index as u8 + 1; 32]),
          opaque_version: Some((*version).into()),
          bindings: source.generic.unwrap().bindings
        }));
        record.generic = Some(generic);
        record.fingerprint = generic.fingerprint.clone();
        record
      })
      .collect::<Vec<_>>();
    let catalog: &'static [BuildProfile] = Box::leak(records.into_boxed_slice());
    for record in catalog {
      let version = record.generic.unwrap().opaque_version.as_ref().unwrap();
      let mut observed = identity(record.fingerprint.digest[0]);
      observed.version = version.clone();
      let mut metadata = module();
      metadata.sha256 = record.fingerprint.digest;
      let registry = GameRegistry::from_reader(observed.clone(), metadata, fixture(), catalog).unwrap();
      assert_eq!(&registry.observed_identity().unwrap().version, version);
      assert_eq!(registry.source_profile().version, source.provenance.source_version);
      assert_ne!(registry.source_profile().version, version);
      assert!(std::ptr::eq(registry.selected_profile().unwrap(), record));
      observed.version = "unreviewed-version".into();
      assert!(matches!(
        GameRegistry::from_reader(observed, metadata, fixture(), catalog),
        Err(AN_STATUS_NOT_READY)
      ));
    }
  }
}

#[cfg(test)]
#[path = "tests.rs"]
mod discovery_tests;
