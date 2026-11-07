//! First-party signature and signed `rel32` semantics.
//!
//! This is deliberately a small address arithmetic module.  It does not use
//! or translate an upstream resolver.  A provider supplies the bytes and the
//! context owns target-domain validation.

use super::error::RelativeError;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelativeFollow<'a> {
  None,
  /// Follow exactly one E8/E9 instruction at the signature address using
  /// displacement offset 1 and instruction length 5.
  Auto,
  /// Follow each signed displacement in order. Every hop uses the current
  /// address and computes `current + offset + 4 + signed_disp32`.
  Explicit {
    offsets: &'a [u16]
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Signature<'a> {
  bytes: &'a [u8],
  mask: &'a [u8],
  follow: RelativeFollow<'a>
}

impl<'a> Signature<'a> {
  pub const fn new(bytes: &'a [u8], mask: &'a [u8]) -> Self {
    Self {
      bytes,
      mask,
      follow: RelativeFollow::None
    }
  }

  pub const fn with_follow(mut self, follow: RelativeFollow<'a>) -> Self {
    self.follow = follow;
    self
  }

  pub const fn bytes(&self) -> &'a [u8] {
    self.bytes
  }

  pub const fn mask(&self) -> &'a [u8] {
    self.mask
  }

  pub const fn follow(&self) -> RelativeFollow<'a> {
    self.follow
  }

  pub fn matches(&self, candidate: &[u8]) -> bool {
    self.bytes.len() == self.mask.len() &&
      candidate.len() >= self.bytes.len() &&
      self
        .bytes
        .iter()
        .zip(self.mask)
        .zip(candidate)
        .all(|((&expected, &mask), &actual)| mask == 0 || expected == actual)
  }
}

/// Follow the relative target from `start`. `read` is called at the current
/// location and is intentionally independent of any memory or module type.
pub fn follow_relative<'a, F>(start: u64, mode: RelativeFollow<'a>, mut read: F) -> Result<u64, RelativeError>
where
  F: FnMut(u64, &mut [u8]) -> Result<(), RelativeError>
{
  match mode {
    RelativeFollow::None => Ok(start),
    RelativeFollow::Auto => {
      let mut opcode = [0u8; 1];
      read(start, &mut opcode)?;
      if opcode[0] != 0xe8 && opcode[0] != 0xe9 {
        return Ok(start);
      }
      one_relative_hop(start, 1, 4, &mut read)
    }
    RelativeFollow::Explicit { offsets } => {
      let mut current = start;
      for offset in offsets {
        current = one_relative_hop(current, u64::from(*offset), 4, &mut read)?;
      }
      Ok(current)
    }
  }
}

fn one_relative_hop<F>(
  current: u64,
  displacement_offset: u64,
  instruction_length: u64,
  read: &mut F
) -> Result<u64, RelativeError>
where
  F: FnMut(u64, &mut [u8]) -> Result<(), RelativeError>
{
  let displacement_address = current
    .checked_add(displacement_offset)
    .ok_or(RelativeError::AddressOverflow)?;
  let mut bytes = [0u8; 4];
  read(displacement_address, &mut bytes)?;
  let displacement = i64::from(i32::from_le_bytes(bytes));
  let next = current
    .checked_add(displacement_offset)
    .and_then(|address| address.checked_add(instruction_length))
    .ok_or(RelativeError::AddressOverflow)?;
  let result = i128::from(next) + i128::from(displacement);
  if result < 0 {
    return Err(RelativeError::NegativeAddress);
  }
  u64::try_from(result).map_err(|_| RelativeError::AddressOverflow)
}
