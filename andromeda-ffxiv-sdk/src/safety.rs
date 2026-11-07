//! Schema-independent bounded-data and SeString decoding helpers.

use andromeda_abi::{AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AnStatus};

/// Accepts a status from a capability's sizing/probe call.
///
/// A probe may report [`AN_STATUS_BUFFER_TOO_SMALL`] while returning the
/// required capacities; all other non-success statuses are forwarded.
pub fn accept_probe(status: AnStatus) -> Result<(), AnStatus> {
  if status == AN_OK || status == AN_STATUS_BUFFER_TOO_SMALL {
    Ok(())
  } else {
    Err(status)
  }
}

/// Accepts only a successful status from a capability's final data call.
pub fn require_ok(status: AnStatus) -> Result<(), AnStatus> {
  if status == AN_OK { Ok(()) } else { Err(status) }
}

/// The failure classes returned by the bounded decoding helpers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SafetyError {
  /// The input is malformed or cannot be represented safely.
  Malformed,
  /// The input exceeds the caller-supplied resource limit or policy.
  LimitExceeded
}

/// Policy for validating the record count in [`bounded_counts`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BoundedCountsPolicy {
  /// Maximum combined bytes occupied by records and their byte payload.
  pub max_output_bytes: usize,
  /// Whether a zero record count is invalid for the caller's operation.
  pub reject_zero_records: bool
}

/// Returns the byte span identified by an offset and length, rejecting
/// integer conversion, arithmetic, and slice-bound violations.
pub fn bounded_span(bytes: &[u8], offset: u64, len: u64) -> Result<&[u8], SafetyError> {
  let start = usize::try_from(offset).map_err(|_| SafetyError::Malformed)?;
  let length = usize::try_from(len).map_err(|_| SafetyError::Malformed)?;
  let end = start.checked_add(length).ok_or(SafetyError::Malformed)?;
  bytes.get(start..end).ok_or(SafetyError::Malformed)
}

/// Validates native record and payload counts against a caller-supplied
/// policy and returns them in platform-sized form.
pub fn bounded_counts(
  count: u32,
  bytes: u64,
  record_size: usize,
  policy: BoundedCountsPolicy
) -> Result<(usize, usize), SafetyError> {
  let records = usize::try_from(count).map_err(|_| SafetyError::LimitExceeded)?;
  let bytes = usize::try_from(bytes).map_err(|_| SafetyError::LimitExceeded)?;
  let record_bytes = records.checked_mul(record_size).ok_or(SafetyError::LimitExceeded)?;
  if (policy.reject_zero_records && records == 0) ||
    record_bytes.checked_add(bytes).ok_or(SafetyError::LimitExceeded)? > policy.max_output_bytes
  {
    return Err(SafetyError::LimitExceeded);
  }
  Ok((records, bytes))
}

/// Decodes display text from a SeString payload, skipping framed payloads
/// and rejecting malformed framing, invalid UTF-8, and control characters.
pub fn decode_text(bytes: &[u8]) -> Result<String, SafetyError> {
  let mut output = String::new();
  let mut cursor = 0;
  while cursor < bytes.len() {
    if bytes[cursor] == 0x02 {
      cursor += 1;
      let _kind = *bytes.get(cursor).ok_or(SafetyError::Malformed)?;
      cursor += 1;
      let length = packed_integer(bytes, &mut cursor)? as usize;
      let end = cursor.checked_add(length).ok_or(SafetyError::Malformed)?;
      if end >= bytes.len() || bytes[end] != 0x03 {
        return Err(SafetyError::Malformed);
      }
      cursor = end + 1;
      continue;
    }
    if bytes[cursor] == 0x03 {
      return Err(SafetyError::Malformed);
    }
    let start = cursor;
    while cursor < bytes.len() && bytes[cursor] != 0x02 && bytes[cursor] != 0x03 {
      cursor += 1;
    }
    let text = core::str::from_utf8(&bytes[start..cursor]).map_err(|_| SafetyError::Malformed)?;
    if text.chars().any(char::is_control) {
      return Err(SafetyError::Malformed);
    }
    output.push_str(text);
  }
  Ok(output)
}

/// Decodes one SeString packed integer and advances `cursor` past it.
pub fn packed_integer(bytes: &[u8], cursor: &mut usize) -> Result<u32, SafetyError> {
  let marker = *bytes.get(*cursor).ok_or(SafetyError::Malformed)?;
  *cursor += 1;
  match marker {
    1..=0xcf => Ok(u32::from(marker - 1)),
    0xf2 => {
      let end = (*cursor).checked_add(2).ok_or(SafetyError::Malformed)?;
      let value = bytes.get(*cursor..end).ok_or(SafetyError::Malformed)?;
      *cursor = end;
      Ok(u32::from(u16::from_be_bytes([value[0], value[1]])))
    }
    0xf6 => {
      let end = (*cursor).checked_add(3).ok_or(SafetyError::Malformed)?;
      let value = bytes.get(*cursor..end).ok_or(SafetyError::Malformed)?;
      *cursor = end;
      Ok((u32::from(value[0]) << 16) | (u32::from(value[1]) << 8) | u32::from(value[2]))
    }
    _ => Err(SafetyError::Malformed)
  }
}
