use andromeda_abi::{self as abi, AN_OK, AnFfxivPlayerSnapshotV1, AnFfxivPlayerV1};
use core::ffi::c_void;
use core::marker::PhantomData;
use core::mem::{offset_of, size_of};
use std::rc::Rc;

use crate::interface::{checked_output_header, read_field};
use crate::status::{Result, Status, invalid, unsupported};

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

fn parse_player_snapshot(raw: *const AnFfxivPlayerSnapshotV1, capacity: u32) -> Result<PlayerSnapshot> {
  let size = checked_output_header(raw, capacity)?;
  let bytes = raw.cast::<u8>();
  let reserved: [u8; 2] = read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, reserved))?;
  if reserved != [0; 2] {
    return Err(invalid());
  }
  let name_len: u32 = read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, name_len))?;
  if name_len > 64 {
    return Err(invalid());
  }
  let name_utf8: [u8; 64] = read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, name_utf8))?;
  let name = core::str::from_utf8(&name_utf8[..name_len as usize])
    .map_err(|_| invalid())?
    .to_owned();
  Ok(PlayerSnapshot {
    sampled_at_ns: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, sampled_at_ns))?,
    sequence: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, sequence))?,
    module_generation: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, module_generation))?,
    entity_id: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, entity_id))?,
    health: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, health))?,
    max_health: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, max_health))?,
    mana: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, mana))?,
    max_mana: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, max_mana))?,
    current_world: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, current_world))?,
    home_world: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, home_world))?,
    class_job: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, class_job))?,
    level: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, level))?,
    flags: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, flags))?,
    name
  })
}

pub struct FfxivPlayer<'a> {
  pub(crate) ptr: *const AnFfxivPlayerV1,
  pub(crate) size: u32,
  pub(crate) context: *mut c_void,
  pub(crate) _lifetime: PhantomData<&'a AnFfxivPlayerV1>,
  pub(crate) _not_send: PhantomData<Rc<()>>
}

impl FfxivPlayer<'_> {
  pub fn snapshot(&self) -> Result<PlayerSnapshot> {
    let snapshot = read_field::<Option<abi::AnFfxivPlayerSnapshotFn>>(
      self.ptr.cast::<u8>(),
      self.size,
      offset_of!(AnFfxivPlayerV1, snapshot)
    )?
    .ok_or(unsupported())?;
    let mut output = core::mem::MaybeUninit::<AnFfxivPlayerSnapshotV1>::uninit();
    let status = unsafe {
      snapshot(
        self.context,
        output.as_mut_ptr(),
        size_of::<AnFfxivPlayerSnapshotV1>() as u32
      )
    };
    if status != AN_OK {
      return Err(Status(status));
    }
    parse_player_snapshot(output.as_ptr(), size_of::<AnFfxivPlayerSnapshotV1>() as u32)
  }
}
