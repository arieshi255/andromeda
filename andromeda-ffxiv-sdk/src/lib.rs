//! Typed extension over the generic Andromeda SDK for the game player table.
//!
//! Import [`FfxivHostExt`] explicitly when a plugin opts into this game API;
//! the base SDK remains game-agnostic.

use core::mem::{offset_of, size_of};
use core::ptr;
use std::marker::PhantomData;
use std::rc::Rc;

use andromeda_abi::{header_matches, header_prefix_size};
use andromeda_ffxiv_api::{AnFfxivPlayerSnapshotFn, AnFfxivPlayerSnapshotV1, AnFfxivPlayerV1, FFXIV_PLAYER_MAJOR};
use andromeda_sdk::{Host, Interface, Result, Status};

const INTERFACE_NAME: &str = "game.ffxiv.player";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlayerSnapshot {
  pub sampled_at_ns: u64,
  pub sequence: u64,
  pub module_generation: u64,
  pub entity_id: u32,
  pub health: u32,
  pub max_health: u32,
  pub mana: u32,
  pub max_mana: u32,
  pub current_world: u16,
  pub home_world: u16,
  pub class_job: u8,
  pub level: u8,
  pub flags: u32,
  pub name: String
}

pub struct FfxivPlayer<'a> {
  table: Interface<'a>,
  _not_send: PhantomData<Rc<()>>
}

/// Extension trait for plugins that opt into the game-specific player table.
pub trait FfxivHostExt<'a> {
  fn ffxiv_player(&self) -> Result<FfxivPlayer<'a>>;
}

impl<'a> FfxivHostExt<'a> for Host<'a> {
  fn ffxiv_player(&self) -> Result<FfxivPlayer<'a>> {
    let table = self.query_interface(
      INTERFACE_NAME,
      FFXIV_PLAYER_MAJOR,
      0,
      size_of::<AnFfxivPlayerV1>() as u32
    )?;
    Ok(FfxivPlayer {
      table,
      _not_send: PhantomData
    })
  }
}

impl FfxivPlayer<'_> {
  pub fn snapshot(&self) -> Result<PlayerSnapshot> {
    let snapshot = unsafe {
      self
        .table
        .read::<Option<AnFfxivPlayerSnapshotFn>>(offset_of!(AnFfxivPlayerV1, snapshot))?
    }
    .ok_or(Status(andromeda_abi::AN_STATUS_UNSUPPORTED))?;
    let mut output = core::mem::MaybeUninit::<AnFfxivPlayerSnapshotV1>::uninit();
    let status = unsafe {
      snapshot(
        self.table.session_context(),
        output.as_mut_ptr(),
        size_of::<AnFfxivPlayerSnapshotV1>() as u32
      )
    };
    if status != andromeda_abi::AN_OK {
      return Err(Status(status));
    }
    parse_snapshot(output.as_ptr(), size_of::<AnFfxivPlayerSnapshotV1>() as u32)
  }
}

fn parse_snapshot(raw: *const AnFfxivPlayerSnapshotV1, capacity: u32) -> Result<PlayerSnapshot> {
  if raw.is_null() {
    return Err(Status(andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL));
  }

  let header = raw.cast::<andromeda_ffxiv_api::AnHeader>();
  let Some(struct_size) = (unsafe { header_prefix_size(header, capacity) }) else {
    return Err(Status(andromeda_abi::AN_STATUS_VERSION));
  };
  if capacity < size_of::<AnFfxivPlayerSnapshotV1>() as u32 ||
    !(unsafe { header_matches(header, struct_size, FFXIV_PLAYER_MAJOR, 0) })
  {
    return Err(Status(if capacity < size_of::<AnFfxivPlayerSnapshotV1>() as u32 {
      andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL
    } else {
      andromeda_abi::AN_STATUS_VERSION
    }));
  }
  let bytes = raw.cast::<u8>();
  let read = |offset: usize, length: usize| -> Result<()> {
    if offset > struct_size as usize || length > struct_size as usize - offset {
      Err(Status(andromeda_abi::AN_STATUS_UNSUPPORTED))
    } else {
      Ok(())
    }
  };
  let reserved = {
    read(offset_of!(AnFfxivPlayerSnapshotV1, reserved), size_of::<[u8; 2]>())?;
    unsafe {
      ptr::read_unaligned(
        bytes
          .add(offset_of!(AnFfxivPlayerSnapshotV1, reserved))
          .cast::<[u8; 2]>()
      )
    }
  };
  if reserved != [0; 2] {
    return Err(Status(andromeda_abi::AN_STATUS_INVALID_ARGUMENT));
  }
  read(offset_of!(AnFfxivPlayerSnapshotV1, name_len), size_of::<u32>())?;
  let name_len = unsafe { ptr::read_unaligned(bytes.add(offset_of!(AnFfxivPlayerSnapshotV1, name_len)).cast::<u32>()) };
  if name_len > 64 {
    return Err(Status(andromeda_abi::AN_STATUS_INVALID_ARGUMENT));
  }
  read(offset_of!(AnFfxivPlayerSnapshotV1, name_utf8), size_of::<[u8; 64]>())?;
  let name_utf8 = unsafe {
    ptr::read_unaligned(
      bytes
        .add(offset_of!(AnFfxivPlayerSnapshotV1, name_utf8))
        .cast::<[u8; 64]>()
    )
  };
  let name = core::str::from_utf8(&name_utf8[..name_len as usize])
    .map_err(|_| Status(andromeda_abi::AN_STATUS_INVALID_ARGUMENT))?
    .to_owned();
  let read_copy = |offset: usize, size: usize| -> Result<()> { read(offset, size) };
  macro_rules! field {
    ($name:ident, $ty:ty) => {{
      read_copy(offset_of!(AnFfxivPlayerSnapshotV1, $name), size_of::<$ty>())?;
      unsafe { ptr::read_unaligned(bytes.add(offset_of!(AnFfxivPlayerSnapshotV1, $name)).cast::<$ty>()) }
    }};
  }
  let flags = field!(flags, u32);
  Ok(PlayerSnapshot {
    sampled_at_ns: field!(sampled_at_ns, u64),
    sequence: field!(sequence, u64),
    module_generation: field!(module_generation, u64),
    entity_id: field!(entity_id, u32),
    health: field!(health, u32),
    max_health: field!(max_health, u32),
    mana: field!(mana, u32),
    max_mana: field!(max_mana, u32),
    current_world: field!(current_world, u16),
    home_world: field!(home_world, u16),
    class_job: field!(class_job, u8),
    level: field!(level, u8),
    flags,
    name
  })
}

#[cfg(test)]
mod tests;
