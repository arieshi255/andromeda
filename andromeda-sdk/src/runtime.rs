use crate::interface::{bytes_from_an_str, read_field};
use crate::status::Result;
use andromeda_abi::{AnRuntimeV1, AnStr};
use core::marker::PhantomData;
use core::mem::offset_of;
use std::rc::Rc;

/// A validated, borrowed runtime metadata table.
pub struct Runtime<'a> {
  pub(crate) ptr: *const AnRuntimeV1,
  pub(crate) size: u32,
  pub(crate) _lifetime: PhantomData<&'a AnRuntimeV1>,
  pub(crate) _not_send: PhantomData<Rc<()>>
}

impl<'a> Runtime<'a> {
  pub fn session_id(&self) -> Result<u64> {
    read_field(self.ptr.cast::<u8>(), self.size, offset_of!(AnRuntimeV1, session_id))
  }

  pub fn architecture(&self) -> Result<u32> {
    read_field(self.ptr.cast::<u8>(), self.size, offset_of!(AnRuntimeV1, architecture))
  }

  pub fn game_fingerprint(&self) -> Result<&'a [u8]> {
    let value: AnStr = read_field(
      self.ptr.cast::<u8>(),
      self.size,
      offset_of!(AnRuntimeV1, game_fingerprint)
    )?;
    unsafe { bytes_from_an_str(value) }
  }

  pub fn human_version(&self) -> Result<&'a [u8]> {
    let value: AnStr = read_field(self.ptr.cast::<u8>(), self.size, offset_of!(AnRuntimeV1, human_version))?;
    unsafe { bytes_from_an_str(value) }
  }
}
