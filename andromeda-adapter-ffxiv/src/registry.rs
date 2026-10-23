//! Gated, read-only game adapters.
//!
//! FFXIV remains unavailable until the host supplies an explicit, reviewed
//! build allowlist.  An observed version or digest is never trusted by this
//! module and no native game function is called here.

use std::{str::FromStr, sync::OnceLock, time::Instant};

use andromeda_abi::{
  AN_OK, AN_STATUS_AMBIGUOUS, AN_STATUS_FAULT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY, AnHeader, AnMemoryRegionV1,
  AnModuleV1, AnStatus
};
use andromeda_ffxiv_api::{AnFfxivPlayerSnapshotV1, FFXIV_PLAYER_FLAG_BEST_EFFORT};

use andromeda_common::services::CommonServices;

pub const FFXIV_EXE: &str = "ffxiv_dx11.exe";
const AMD64_MACHINE: u32 = 0x8664;
const FLAG_BEST_EFFORT: u32 = FFXIV_PLAYER_FLAG_BEST_EFFORT;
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
const SIGNATURE: [u8; 8] = [0x48, 0x8b, 0x2d, 0, 0, 0, 0, 0x75];
const SIGNATURE_MASK: [u8; 8] = [1, 1, 1, 0, 0, 0, 0, 1];
const CHAT_SIGNATURE: [u8; 22] = [
  0xe8, 0, 0, 0, 0, 0x83, 0xf8, 0, 0x74, 0, 0x83, 0xf8, 0, 0x0f, 0x85, 0, 0, 0, 0, 0x48, 0x8b, 0x06
];
const CHAT_SIGNATURE_MASK: [u8; 22] = [1, 0, 0, 0, 0, 1, 1, 0, 1, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0, 1, 1, 1];

/// Constants derived from the pinned MIT FFXIVClientStructs source profile.
/// The executable `.text` range is always parsed from the leased PE image;
/// these fields are not a manually supplied runtime scan range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceProfile {
  pub version: &'static str,
  pub source_commit: &'static str,
  pub name_offset: u64,
  pub entity_id_offset: u64,
  pub health_offset: u64,
  pub max_health_offset: u64,
  pub mana_offset: u64,
  pub max_mana_offset: u64,
  pub class_job_offset: u64,
  pub level_offset: u64,
  pub current_world_offset: u64,
  pub home_world_offset: u64
}

pub const FFXIV_SOURCE_COMMIT: &str = "cbc865fb8a24b434db4437daa565e024e4285f7b";
pub const FFXIV_SOURCE_URL: &str = "https://raw.githubusercontent.com/aers/FFXIVClientStructs/cbc865fb8a24b434db4437daa565e024e4285f7b/FFXIVClientStructs/FFXIV/Client/Game/Control/Control.cs";
/// Pinned MIT source reference for the ShellCommands member-function shape.
pub const FFXIV_CHAT_SOURCE_URL: &str = "https://raw.githubusercontent.com/aers/FFXIVClientStructs/cbc865fb8a24b434db4437daa565e024e4285f7b/FFXIVClientStructs/FFXIV/Client/UI/ShellCommands.cs";

pub const FFXIV_SOURCE_PROFILE: SourceProfile = SourceProfile {
  version: "2026.10.16.0000.0000",
  source_commit: FFXIV_SOURCE_COMMIT,
  name_offset: 0x30,
  entity_id_offset: 0x78,
  health_offset: 0x1ac,
  max_health_offset: 0x1b0,
  mana_offset: 0x1b4,
  max_mana_offset: 0x1b8,
  class_job_offset: 0x1ca,
  level_offset: 0x1cb,
  current_world_offset: 0x2360,
  home_world_offset: 0x2362
};

/// The production table is intentionally empty until a human-reviewed digest
/// is added.  Hosts may pass a separately owned reviewed table to
/// [`GameRegistry::from_services`].
pub const VERIFIED_FFXIV_BUILDS: &[VerifiedBuild] = &[];

#[derive(Default, Debug, PartialEq, Eq)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerifiedBuild {
  pub executable_name: &'static str,
  pub version: &'static str,
  pub machine: u32,
  pub sha256: [u8; 32],
  pub profile: SourceProfile
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
  Unavailable(AnStatus),
  Ready
}

/// Opaque verified native target metadata.  The retained `GameRegistry` owns
/// the `ServicesReader` lease that keeps this module resident for hook use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerifiedChatTarget {
  address: u64,
  base: u64,
  size: u64,
  generation: u64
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
}

pub trait MemoryReader: Send + Sync {
  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), AnStatus>;
  fn query(&self, address: u64) -> Result<AnMemoryRegionV1, AnStatus>;
  fn scan_exact(&self, start: u64, length: u64, pattern: &[u8], mask: &[u8], expected: u32) -> Result<u64, AnStatus>;
}

pub struct ServicesReader {
  services: CommonServices,
  session_id: u64,
  module: AnModuleV1
}

impl ServicesReader {
  pub fn new(services: CommonServices, session_id: u64, module: AnModuleV1) -> Self {
    Self {
      services,
      session_id,
      module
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
  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), AnStatus> {
    let (status, count) = unsafe { self.services.read(address, output.as_mut_ptr(), output.len() as u64) };
    if status != AN_OK {
      return Err(status);
    }
    if count == output.len() as u64 {
      Ok(())
    } else {
      Err(AN_STATUS_FAULT)
    }
  }

  fn query(&self, address: u64) -> Result<AnMemoryRegionV1, AnStatus> {
    self.services.query(address)
  }

  fn scan_exact(&self, start: u64, length: u64, pattern: &[u8], mask: &[u8], expected: u32) -> Result<u64, AnStatus> {
    let offset = start.checked_sub(self.module.base).ok_or(AN_STATUS_FAULT)?;
    let matches = self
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
      .map_err(|error| error.status)?;
    matches.first().copied().ok_or(AN_STATUS_NOT_FOUND)
  }
}

trait Clock: Send + Sync {
  fn now_ns(&self) -> u64;
}

struct MonotonicClock;

static MONOTONIC_EPOCH: OnceLock<Instant> = OnceLock::new();

impl Clock for MonotonicClock {
  fn now_ns(&self) -> u64 {
    let elapsed = MONOTONIC_EPOCH.get_or_init(Instant::now).elapsed();
    elapsed.as_nanos().min(u64::MAX as u128) as u64
  }
}

#[derive(Clone, Copy)]
struct TextRange {
  start: u64,
  length: u64
}

struct FfxivProvider<R> {
  reader: R,
  module: AnModuleV1,
  profile: SourceProfile,
  root_slot: u64,
  clock: Box<dyn Clock>
}

impl<R: MemoryReader> FfxivProvider<R> {
  fn resolve(reader: R, module: AnModuleV1, profile: SourceProfile) -> Result<Self, AnStatus> {
    Self::resolve_with_clock(reader, module, profile, MonotonicClock)
  }

  fn resolve_with_clock<C: Clock + 'static>(
    reader: R,
    module: AnModuleV1,
    profile: SourceProfile,
    clock: C
  ) -> Result<Self, AnStatus> {
    let text = parse_text_range(&reader, module)?;
    let match_address = reader.scan_exact(text.start, text.length, &SIGNATURE, &SIGNATURE_MASK, 1)?;
    let displacement_address = match_address.checked_add(3).ok_or(AN_STATUS_FAULT)?;
    let mut displacement_bytes = [0u8; 4];
    reader.read_exact(displacement_address, &mut displacement_bytes)?;
    let displacement = i32::from_le_bytes(displacement_bytes) as i128;
    let instruction_end = match_address.checked_add(7).ok_or(AN_STATUS_FAULT)? as i128;
    let slot = instruction_end + displacement;
    if slot < 0 || slot > u64::MAX as i128 {
      return Err(AN_STATUS_FAULT);
    }
    let slot = slot as u64;
    let module_end = module.base.checked_add(module.size).ok_or(AN_STATUS_FAULT)?;
    if slot < module.base || slot.checked_add(8).ok_or(AN_STATUS_FAULT)? > module_end {
      return Err(AN_STATUS_FAULT);
    }
    let region = reader.query(slot)?;
    if !covers_readable(region, slot, 8) {
      return Err(AN_STATUS_FAULT);
    }
    Ok(Self {
      reader,
      module,
      profile,
      root_slot: slot,
      clock: Box::new(clock)
    })
  }
}

trait SnapshotProvider: Send + Sync {
  fn snapshot(&self, sequence: &mut u64) -> Result<AnFfxivPlayerSnapshotV1, AnStatus>;

  fn verified_chat_target(&self) -> Result<VerifiedChatTarget, AnStatus> {
    Err(AN_STATUS_NOT_READY)
  }
}

impl<R: MemoryReader> SnapshotProvider for FfxivProvider<R> {
  fn snapshot(&self, sequence: &mut u64) -> Result<AnFfxivPlayerSnapshotV1, AnStatus> {
    let mut before = [0u8; 8];
    self.reader.read_exact(self.root_slot, &mut before)?;
    let player = u64::from_le_bytes(before);
    if player == 0 {
      return Err(AN_STATUS_NOT_READY);
    }
    let max_offset = self.profile.home_world_offset.checked_add(4).ok_or(AN_STATUS_FAULT)?;
    player.checked_add(max_offset).ok_or(AN_STATUS_FAULT)?;
    let mut bytes = vec![0u8; usize::try_from(max_offset).map_err(|_| AN_STATUS_FAULT)?];
    self.reader.read_exact(player, &mut bytes)?;
    let entity_id = read_u32(&bytes, self.profile.entity_id_offset)?;
    let mut after = [0u8; 8];
    self.reader.read_exact(self.root_slot, &mut after)?;
    let entity_address = player
      .checked_add(self.profile.entity_id_offset)
      .ok_or(AN_STATUS_FAULT)?;
    let mut entity_after = [0u8; 4];
    self.reader.read_exact(entity_address, &mut entity_after)?;
    if after != before || entity_id != u32::from_le_bytes(entity_after) {
      return Err(AN_STATUS_FAULT);
    }
    let name = fixed_utf8(&bytes, self.profile.name_offset, 64)?;
    let next_sequence = sequence.checked_add(1).ok_or(AN_STATUS_FAULT)?;
    let mut name_utf8 = [0u8; 64];
    name_utf8[..name.len()].copy_from_slice(name);
    let snapshot = AnFfxivPlayerSnapshotV1 {
      header: AnHeader {
        struct_size: std::mem::size_of::<AnFfxivPlayerSnapshotV1>() as u32,
        major: 1,
        minor: 0
      },
      sampled_at_ns: self.clock.now_ns(),
      sequence: next_sequence,
      module_generation: self.module.generation,
      entity_id,
      health: read_u32(&bytes, self.profile.health_offset)?,
      max_health: read_u32(&bytes, self.profile.max_health_offset)?,
      mana: read_u32(&bytes, self.profile.mana_offset)?,
      max_mana: read_u32(&bytes, self.profile.max_mana_offset)?,
      current_world: read_u16(&bytes, self.profile.current_world_offset)?,
      home_world: read_u16(&bytes, self.profile.home_world_offset)?,
      class_job: read_u8(&bytes, self.profile.class_job_offset)?,
      level: read_u8(&bytes, self.profile.level_offset)?,
      reserved: [0; 2],
      flags: FLAG_BEST_EFFORT,
      name_len: name.len() as u32,
      name_utf8
    };
    *sequence = next_sequence;
    Ok(snapshot)
  }

  fn verified_chat_target(&self) -> Result<VerifiedChatTarget, AnStatus> {
    self.resolve_chat_target()
  }
}

impl<R: MemoryReader> FfxivProvider<R> {
  fn resolve_chat_target(&self) -> Result<VerifiedChatTarget, AnStatus> {
    let text = parse_text_range(&self.reader, self.module)?;
    let match_address = self
      .reader
      .scan_exact(text.start, text.length, &CHAT_SIGNATURE, &CHAT_SIGNATURE_MASK, 1)?;
    let mut opcode = [0u8; 1];
    self.reader.read_exact(match_address, &mut opcode)?;
    if opcode[0] != 0xe8 {
      return Err(AN_STATUS_FAULT);
    }
    let displacement_address = match_address.checked_add(1).ok_or(AN_STATUS_FAULT)?;
    let mut displacement_bytes = [0u8; 4];
    self.reader.read_exact(displacement_address, &mut displacement_bytes)?;
    let displacement = i32::from_le_bytes(displacement_bytes) as i128;
    let call_end = match_address.checked_add(5).ok_or(AN_STATUS_FAULT)? as i128;
    let target = call_end + displacement;
    if target < text.start as i128 ||
      target >= text.start.checked_add(text.length).ok_or(AN_STATUS_FAULT)? as i128 ||
      target > u64::MAX as i128
    {
      return Err(AN_STATUS_FAULT);
    }
    let target = target as u64;
    let region = self.reader.query(target)?;
    if !covers_executable_readable(region, target, 1) {
      return Err(AN_STATUS_FAULT);
    }
    Ok(VerifiedChatTarget {
      address: target,
      base: self.module.base,
      size: self.module.size,
      generation: self.module.generation
    })
  }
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
  if u32::from_le_bytes([fixed[0], fixed[1], fixed[2], fixed[3]]) != 0x0000_4550 ||
    u16::from_le_bytes([fixed[4], fixed[5]]) != IMAGE_FILE_MACHINE_AMD64
  {
    return Err(AN_STATUS_FAULT);
  }
  let sections = u16::from_le_bytes([fixed[6], fixed[7]]) as usize;
  let optional_size = u16::from_le_bytes([fixed[20], fixed[21]]) as usize;
  if sections == 0 || sections > 96 || optional_size < 60 || optional_size > 0x1000 {
    return Err(AN_STATUS_FAULT);
  }
  let optional_offset = pe_offset.checked_add(24).ok_or(AN_STATUS_FAULT)?;
  let mut optional = vec![0u8; optional_size];
  read_module(reader, module, optional_offset, &mut optional)?;
  if u16::from_le_bytes([optional[0], optional[1]]) != IMAGE_NT_OPTIONAL_HDR64_MAGIC {
    return Err(AN_STATUS_FAULT);
  }
  let image_size = u32::from_le_bytes([optional[56], optional[57], optional[58], optional[59]]) as u64;
  if image_size == 0 || image_size != module.size {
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
    let virtual_size = u32::from_le_bytes([section[8], section[9], section[10], section[11]]) as u64;
    let virtual_address = u32::from_le_bytes([section[12], section[13], section[14], section[15]]) as u64;
    let characteristics = u32::from_le_bytes([section[36], section[37], section[38], section[39]]);
    if virtual_size == 0 ||
      virtual_size > MAX_TEXT_BYTES ||
      characteristics & (IMAGE_SCN_MEM_EXECUTE | IMAGE_SCN_MEM_READ) != (IMAGE_SCN_MEM_EXECUTE | IMAGE_SCN_MEM_READ)
    {
      return Err(AN_STATUS_FAULT);
    }
    let start = module.base.checked_add(virtual_address).ok_or(AN_STATUS_FAULT)?;
    if virtual_address.checked_add(virtual_size).ok_or(AN_STATUS_FAULT)? > module.size {
      return Err(AN_STATUS_FAULT);
    }
    let region = reader.query(start)?;
    if !covers_executable_readable(region, start, virtual_size) {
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
  let end = offset.checked_add(output.len() as u64).ok_or(AN_STATUS_FAULT)?;
  if end > module.size {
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

fn read_u8(bytes: &[u8], offset: u64) -> Result<u8, AnStatus> {
  bytes
    .get(usize::try_from(offset).map_err(|_| AN_STATUS_FAULT)?)
    .copied()
    .ok_or(AN_STATUS_FAULT)
}

fn read_u16(bytes: &[u8], offset: u64) -> Result<u16, AnStatus> {
  let bytes = read_bytes(bytes, offset, 2)?;
  Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn read_u32(bytes: &[u8], offset: u64) -> Result<u32, AnStatus> {
  let bytes = read_bytes(bytes, offset, 4)?;
  Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn read_bytes(bytes: &[u8], offset: u64, length: usize) -> Result<&[u8], AnStatus> {
  let start = usize::try_from(offset).map_err(|_| AN_STATUS_FAULT)?;
  let end = start.checked_add(length).ok_or(AN_STATUS_FAULT)?;
  bytes.get(start..end).ok_or(AN_STATUS_FAULT)
}

fn fixed_utf8(bytes: &[u8], offset: u64, length: usize) -> Result<&[u8], AnStatus> {
  let bytes = read_bytes(bytes, offset, length)?;
  let length = bytes.iter().position(|byte| *byte == 0).unwrap_or(bytes.len());
  std::str::from_utf8(&bytes[..length]).map_err(|_| AN_STATUS_FAULT)?;
  Ok(&bytes[..length])
}

pub struct GameRegistry {
  identity: Option<ObservedIdentity>,
  availability: Availability,
  source_profile: SourceProfile,
  provider: Option<Box<dyn SnapshotProvider>>,
  sequence: u64
}

impl GameRegistry {
  pub fn new() -> Self {
    Self {
      identity: None,
      availability: Availability::Unavailable(AN_STATUS_NOT_READY),
      source_profile: FFXIV_SOURCE_PROFILE,
      provider: None,
      sequence: 0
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

  pub fn snapshot(&mut self) -> Result<AnFfxivPlayerSnapshotV1, AnStatus> {
    let provider = self.provider.as_ref().ok_or(match self.availability {
      Availability::Unavailable(status) => status,
      Availability::Ready => AN_STATUS_NOT_READY
    })?;
    provider.snapshot(&mut self.sequence)
  }

  pub fn verified_chat_target(&self) -> Result<VerifiedChatTarget, AnStatus> {
    let provider = self.provider.as_ref().ok_or(match self.availability {
      Availability::Unavailable(status) => status,
      Availability::Ready => AN_STATUS_NOT_READY
    })?;
    provider.verified_chat_target()
  }

  pub fn from_services(
    services: CommonServices,
    session_id: u64,
    version: &str,
    allowlist: &[VerifiedBuild]
  ) -> Result<Self, AnStatus> {
    let module = services.open_module(session_id, "")?;
    let executable_name = match current_executable_name() {
      Some(name) => name,
      None => {
        let _ = services.close_module(session_id, module.handle, module.generation);
        return Err(AN_STATUS_FAULT);
      }
    };
    let identity = ObservedIdentity {
      executable_name,
      version: version.to_owned(),
      machine: module.machine,
      sha256: module.sha256
    };
    let reader = ServicesReader::new(services, session_id, module);
    Self::from_reader(identity, module, reader, allowlist)
  }

  fn from_reader<R: MemoryReader + 'static>(
    identity: ObservedIdentity,
    module: AnModuleV1,
    reader: R,
    allowlist: &[VerifiedBuild]
  ) -> Result<Self, AnStatus> {
    if identity.machine != module.machine || identity.sha256 != module.sha256 {
      return Err(AN_STATUS_FAULT);
    }
    let verified = allowlist.iter().find(|entry| identity_matches(&identity, entry));
    let Some(verified) = verified else {
      return Err(AN_STATUS_NOT_READY);
    };
    let provider = FfxivProvider::resolve(reader, module, verified.profile)?;
    Ok(Self {
      identity: Some(identity),
      availability: Availability::Ready,
      source_profile: verified.profile,
      provider: Some(Box::new(provider)),
      sequence: 0
    })
  }
}

impl Default for GameRegistry {
  fn default() -> Self {
    Self::new()
  }
}

fn valid_profile(profile: SourceProfile, version: &str) -> bool {
  profile.source_commit == FFXIV_SOURCE_COMMIT &&
    profile.version == version &&
    profile.name_offset == FFXIV_SOURCE_PROFILE.name_offset &&
    profile.entity_id_offset == FFXIV_SOURCE_PROFILE.entity_id_offset &&
    profile.health_offset == FFXIV_SOURCE_PROFILE.health_offset &&
    profile.max_health_offset == FFXIV_SOURCE_PROFILE.max_health_offset &&
    profile.mana_offset == FFXIV_SOURCE_PROFILE.mana_offset &&
    profile.max_mana_offset == FFXIV_SOURCE_PROFILE.max_mana_offset &&
    profile.class_job_offset == FFXIV_SOURCE_PROFILE.class_job_offset &&
    profile.level_offset == FFXIV_SOURCE_PROFILE.level_offset &&
    profile.current_world_offset == FFXIV_SOURCE_PROFILE.current_world_offset &&
    profile.home_world_offset == FFXIV_SOURCE_PROFILE.home_world_offset
}

fn identity_matches(identity: &ObservedIdentity, entry: &VerifiedBuild) -> bool {
  identity.sha256 != [0; 32] &&
    entry.sha256 != [0; 32] &&
    entry.executable_name.eq_ignore_ascii_case(FFXIV_EXE) &&
    identity.executable_name.eq_ignore_ascii_case(entry.executable_name) &&
    identity.version == entry.version &&
    identity.machine == entry.machine &&
    identity.sha256 == entry.sha256 &&
    entry.machine == AMD64_MACHINE &&
    valid_profile(entry.profile, entry.version)
}

fn current_executable_name() -> Option<String> {
  use windows::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW};
  let module = unsafe { GetModuleHandleW(None).ok()? };
  let mut buffer = vec![0u16; 1024];
  let length = unsafe { GetModuleFileNameW(Some(module), &mut buffer) } as usize;
  if length == 0 || length >= buffer.len() {
    return None;
  }
  String::from_utf16_lossy(&buffer[..length])
    .rsplit(['\\', '/'])
    .next()
    .map(ToOwned::to_owned)
}

/// Reads the adapter-owned version file only after the factory has accepted the
/// observed FFXIV executable name.  The bootstrap hint is diagnostic and is not
/// used as a trusted identity source.
pub fn read_game_version() -> Option<String> {
  let executable = std::env::current_exe().ok()?;
  let version_path = executable.parent()?.join("ffxivgame.ver");
  let value = std::fs::read_to_string(version_path).ok()?.trim().to_owned();
  value.parse::<FfxivGameVersion>().ok()?;
  (!value.is_empty()).then_some(value)
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering}
  };

  const BASE: u64 = 0x1_0000_00;
  const IMAGE_SIZE: usize = 0x6000;
  const TEXT_OFFSET: usize = 0x1000;
  const DATA_OFFSET: usize = 0x2000;
  const SLOT_OFFSET: usize = DATA_OFFSET + 0x80;
  const CHAT_OFFSET: usize = TEXT_OFFSET + 0x120;
  const CHAT_TARGET_OFFSET: usize = TEXT_OFFSET + 0x300;
  const PLAYER_ONE: usize = 0x3000;
  const PLAYER_TWO: usize = 0x3800;

  #[derive(Clone)]
  struct Fixture {
    bytes: Arc<Mutex<Vec<u8>>>,
    base: u64
  }

  impl Fixture {
    fn set_slot(&self, address: u64) {
      let mut bytes = self.bytes.lock().unwrap();
      bytes[SLOT_OFFSET..SLOT_OFFSET + 8].copy_from_slice(&address.to_le_bytes());
    }
  }

  impl MemoryReader for Fixture {
    fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), AnStatus> {
      let bytes = self.bytes.lock().unwrap();
      let start =
        usize::try_from(address.checked_sub(self.base).ok_or(AN_STATUS_FAULT)?).map_err(|_| AN_STATUS_FAULT)?;
      let end = start.checked_add(output.len()).ok_or(AN_STATUS_FAULT)?;
      output.copy_from_slice(bytes.get(start..end).ok_or(AN_STATUS_FAULT)?);
      Ok(())
    }

    fn query(&self, address: u64) -> Result<AnMemoryRegionV1, AnStatus> {
      let end = self.base + IMAGE_SIZE as u64;
      if address < self.base || address >= end {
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
      if pattern.is_empty() || pattern.len() != mask.len() {
        return Err(AN_STATUS_FAULT);
      }
      let bytes = self.bytes.lock().unwrap();
      let start = usize::try_from(start.checked_sub(self.base).ok_or(AN_STATUS_FAULT)?).map_err(|_| AN_STATUS_FAULT)?;
      let length = usize::try_from(length).map_err(|_| AN_STATUS_FAULT)?;
      let end = start.checked_add(length).ok_or(AN_STATUS_FAULT)?;
      let haystack = bytes.get(start..end).ok_or(AN_STATUS_FAULT)?;
      let mut found = None;
      for index in 0..=haystack.len().saturating_sub(pattern.len()) {
        if haystack[index..index + pattern.len()]
          .iter()
          .zip(pattern)
          .zip(mask)
          .all(|((actual, expected_byte), kind)| *kind == 0 || actual == expected_byte)
        {
          if found.is_some() || expected == 0 {
            return Err(AN_STATUS_AMBIGUOUS);
          }
          found = Some(start + index);
        }
      }
      if found.is_none() && expected != 0 {
        return Err(AN_STATUS_NOT_FOUND);
      }
      found.map(|offset| self.base + offset as u64).ok_or(AN_STATUS_NOT_FOUND)
    }
  }

  struct TestClock(AtomicU64);

  impl Clock for TestClock {
    fn now_ns(&self) -> u64 {
      self.0.fetch_add(1, Ordering::AcqRel)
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
    bytes[data + 12..data + 16].copy_from_slice(&(DATA_OFFSET as u32).to_le_bytes());
    bytes[data + 36..data + 40].copy_from_slice(&(IMAGE_SCN_MEM_READ | 0x8000_0000).to_le_bytes());
    let signature = TEXT_OFFSET + 0x20;
    bytes[signature..signature + SIGNATURE.len()].copy_from_slice(&SIGNATURE);
    let displacement = (SLOT_OFFSET as i64 - (signature as i64 + 7)) as i32;
    bytes[signature + 3..signature + 7].copy_from_slice(&displacement.to_le_bytes());
    bytes[CHAT_OFFSET..CHAT_OFFSET + CHAT_SIGNATURE.len()].copy_from_slice(&CHAT_SIGNATURE);
    let chat_displacement = (CHAT_TARGET_OFFSET as i64 - (CHAT_OFFSET as i64 + 5)) as i32;
    bytes[CHAT_OFFSET + 1..CHAT_OFFSET + 5].copy_from_slice(&chat_displacement.to_le_bytes());
    bytes[SLOT_OFFSET..SLOT_OFFSET + 8].copy_from_slice(&(BASE + PLAYER_ONE as u64).to_le_bytes());
    write_player(&mut bytes, PLAYER_ONE, "光の戦士", 1234, 900);
    write_player(&mut bytes, PLAYER_TWO, "別の冒険者", 5678, 700);
    Fixture {
      bytes: Arc::new(Mutex::new(bytes)),
      base: BASE
    }
  }

  fn write_player(bytes: &mut [u8], offset: usize, name: &str, entity: u32, health: u32) {
    bytes[offset + 0x30..offset + 0x30 + name.len()].copy_from_slice(name.as_bytes());
    bytes[offset + 0x78..offset + 0x7c].copy_from_slice(&entity.to_le_bytes());
    bytes[offset + 0x1ac..offset + 0x1b0].copy_from_slice(&health.to_le_bytes());
    bytes[offset + 0x1b0..offset + 0x1b4].copy_from_slice(&1000u32.to_le_bytes());
    bytes[offset + 0x1b4..offset + 0x1b8].copy_from_slice(&80u32.to_le_bytes());
    bytes[offset + 0x1b8..offset + 0x1bc].copy_from_slice(&100u32.to_le_bytes());
    bytes[offset + 0x1ca] = 19;
    bytes[offset + 0x1cb] = 90;
    bytes[offset + 0x2360..offset + 0x2362].copy_from_slice(&21u16.to_le_bytes());
    bytes[offset + 0x2362..offset + 0x2364].copy_from_slice(&22u16.to_le_bytes());
  }

  fn profile(version: &'static str) -> SourceProfile {
    SourceProfile {
      version,
      ..FFXIV_SOURCE_PROFILE
    }
  }

  #[test]
  fn default_registry_is_unavailable_without_verified_allowlist() {
    assert_eq!(
      GameRegistry::new().availability(),
      Availability::Unavailable(AN_STATUS_NOT_READY)
    );
    assert!(VERIFIED_FFXIV_BUILDS.is_empty());
  }

  #[test]
  fn fixture_binds_from_real_pe_text_and_allows_null_then_new_players() {
    let fixture = fixture();
    let provider = FfxivProvider::resolve_with_clock(
      fixture.clone(),
      module(),
      FFXIV_SOURCE_PROFILE,
      TestClock(AtomicU64::new(10))
    )
    .unwrap();
    let mut registry = GameRegistry {
      identity: None,
      availability: Availability::Ready,
      source_profile: FFXIV_SOURCE_PROFILE,
      provider: Some(Box::new(provider)),
      sequence: 0
    };
    let first = registry.snapshot().unwrap();
    assert_eq!(first.entity_id, 1234);
    assert_eq!(first.health, 900);
    assert_eq!(&first.name_utf8[..first.name_len as usize], "光の戦士".as_bytes());
    assert_eq!(first.flags, FLAG_BEST_EFFORT);
    assert!(first.sampled_at_ns >= 10);
    fixture.set_slot(BASE + PLAYER_TWO as u64);
    let second = registry.snapshot().unwrap();
    assert_eq!(second.entity_id, 5678);
    assert_eq!(second.sequence, 2);
  }

  #[test]
  fn null_binding_and_respawn_are_not_sticky_and_failed_reads_do_not_advance() {
    let fixture = fixture();
    fixture.set_slot(0);
    let provider = FfxivProvider::resolve_with_clock(
      fixture.clone(),
      module(),
      FFXIV_SOURCE_PROFILE,
      TestClock(AtomicU64::new(20))
    )
    .unwrap();
    let mut registry = GameRegistry {
      identity: None,
      availability: Availability::Ready,
      source_profile: FFXIV_SOURCE_PROFILE,
      provider: Some(Box::new(provider)),
      sequence: 0
    };
    assert_eq!(registry.snapshot().unwrap_err(), AN_STATUS_NOT_READY);
    assert_eq!(registry.sequence, 0);
    fixture.set_slot(BASE + PLAYER_TWO as u64);
    let snapshot = registry.snapshot().unwrap();
    assert_eq!(snapshot.entity_id, 5678);
    assert_eq!(snapshot.sequence, 1);
  }

  #[test]
  fn clock_is_monotonic_and_profiles_require_pinned_provenance() {
    let fixture = fixture();
    let provider =
      FfxivProvider::resolve_with_clock(fixture, module(), FFXIV_SOURCE_PROFILE, TestClock(AtomicU64::new(100)))
        .unwrap();
    let mut sequence = 0;
    let first = provider.snapshot(&mut sequence).unwrap();
    let second = provider.snapshot(&mut sequence).unwrap();
    assert!(second.sampled_at_ns >= first.sampled_at_ns);
    assert_eq!(first.module_generation, 9);
    let identity = ObservedIdentity {
      executable_name: FFXIV_EXE.to_owned(),
      version: FFXIV_SOURCE_PROFILE.version.to_owned(),
      machine: AMD64_MACHINE,
      sha256: [7; 32]
    };
    let entry = VerifiedBuild {
      executable_name: FFXIV_EXE,
      version: FFXIV_SOURCE_PROFILE.version,
      machine: AMD64_MACHINE,
      sha256: [7; 32],
      profile: FFXIV_SOURCE_PROFILE
    };
    assert!(identity_matches(&identity, &entry));
    assert!(!identity_matches(
      &identity,
      &VerifiedBuild {
        sha256: [0; 32],
        ..entry
      }
    ));
    assert!(!identity_matches(
      &identity,
      &VerifiedBuild {
        profile: profile("wrong"),
        ..entry
      }
    ));
  }

  #[test]
  fn two_fixture_identities_use_the_same_allowlisted_constructor() {
    let mut module_one = module();
    module_one.sha256 = [1; 32];
    let identity_one = ObservedIdentity {
      executable_name: FFXIV_EXE.to_owned(),
      version: FFXIV_SOURCE_PROFILE.version.to_owned(),
      machine: AMD64_MACHINE,
      sha256: [1; 32]
    };
    let entry_one = VerifiedBuild {
      executable_name: FFXIV_EXE,
      version: FFXIV_SOURCE_PROFILE.version,
      machine: AMD64_MACHINE,
      sha256: [1; 32],
      profile: FFXIV_SOURCE_PROFILE
    };
    let mut first = GameRegistry::from_reader(identity_one, module_one, fixture(), &[entry_one]).unwrap();
    assert_eq!(first.snapshot().unwrap().entity_id, 1234);
    let chat_target = first.verified_chat_target().unwrap();
    assert_eq!(chat_target.address(), BASE + CHAT_TARGET_OFFSET as u64);
    assert_eq!(chat_target.base(), BASE);
    assert_eq!(chat_target.size(), IMAGE_SIZE as u64);
    assert_eq!(chat_target.generation(), 9);

    let mut module_two = module();
    module_two.sha256 = [2; 32];
    let second_version = "2026.10.17.0000.0000";
    let identity_two = ObservedIdentity {
      executable_name: FFXIV_EXE.to_owned(),
      version: second_version.to_owned(),
      machine: AMD64_MACHINE,
      sha256: [2; 32]
    };
    let entry_two = VerifiedBuild {
      executable_name: FFXIV_EXE,
      version: second_version,
      machine: AMD64_MACHINE,
      sha256: [2; 32],
      profile: profile(second_version)
    };
    let mut second = GameRegistry::from_reader(identity_two, module_two, fixture(), &[entry_two]).unwrap();
    assert_eq!(second.snapshot().unwrap().entity_id, 1234);
  }

  #[test]
  fn unknown_identity_is_rejected_before_reader_access() {
    struct NoRead;

    impl MemoryReader for NoRead {
      fn read_exact(&self, _: u64, _: &mut [u8]) -> Result<(), AnStatus> {
        panic!("unknown identity must not read memory")
      }

      fn query(&self, _: u64) -> Result<AnMemoryRegionV1, AnStatus> {
        panic!("unknown identity must not query memory")
      }

      fn scan_exact(&self, _: u64, _: u64, _: &[u8], _: &[u8], _: u32) -> Result<u64, AnStatus> {
        panic!("unknown identity must not scan memory")
      }
    }

    let mut identity_module = module();
    identity_module.sha256 = [3; 32];
    let identity = ObservedIdentity {
      executable_name: FFXIV_EXE.to_owned(),
      version: "unknown".to_owned(),
      machine: AMD64_MACHINE,
      sha256: [3; 32]
    };
    assert_eq!(
      GameRegistry::from_reader(identity, identity_module, NoRead, &[]).unwrap_err_status(),
      AN_STATUS_NOT_READY
    );
  }

  #[test]
  fn malformed_pe_negative_rip_and_multiple_signatures_fail_closed() {
    let broken = fixture();
    broken.bytes.lock().unwrap()[0] = 0;
    assert_eq!(
      FfxivProvider::resolve(broken, module(), FFXIV_SOURCE_PROFILE).unwrap_err_status(),
      AN_STATUS_FAULT
    );

    let outside = fixture();
    let signature = TEXT_OFFSET + 0x20;
    outside.bytes.lock().unwrap()[signature + 3..signature + 7].copy_from_slice(&(-0x2000i32).to_le_bytes());
    assert_eq!(
      FfxivProvider::resolve(outside, module(), FFXIV_SOURCE_PROFILE).unwrap_err_status(),
      AN_STATUS_FAULT
    );

    let multiple = fixture();
    let second = TEXT_OFFSET + 0x100;
    multiple.bytes.lock().unwrap()[second..second + SIGNATURE.len()].copy_from_slice(&SIGNATURE);
    assert_eq!(
      FfxivProvider::resolve(multiple, module(), FFXIV_SOURCE_PROFILE).unwrap_err_status(),
      AN_STATUS_AMBIGUOUS
    );
  }

  #[test]
  fn chat_target_rejects_outside_and_ambiguous_member_calls() {
    let outside = fixture();
    outside.bytes.lock().unwrap()[CHAT_OFFSET + 1..CHAT_OFFSET + 5].copy_from_slice(&(-0x2000i32).to_le_bytes());
    let provider = FfxivProvider::resolve(outside, module(), FFXIV_SOURCE_PROFILE).unwrap();
    assert_eq!(provider.resolve_chat_target().unwrap_err_status(), AN_STATUS_FAULT);

    let ambiguous = fixture();
    let second = TEXT_OFFSET + 0x500;
    ambiguous.bytes.lock().unwrap()[second..second + CHAT_SIGNATURE.len()].copy_from_slice(&CHAT_SIGNATURE);
    let provider = FfxivProvider::resolve(ambiguous, module(), FFXIV_SOURCE_PROFILE).unwrap();
    assert_eq!(provider.resolve_chat_target().unwrap_err_status(), AN_STATUS_AMBIGUOUS);
  }

  trait ResolveErrorStatus {
    fn unwrap_err_status(self) -> AnStatus;
  }

  impl<T> ResolveErrorStatus for Result<T, AnStatus> {
    fn unwrap_err_status(self) -> AnStatus {
      self.err().expect("expected resolver error")
    }
  }
}
