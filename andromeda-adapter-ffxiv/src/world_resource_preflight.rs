//! Fixture-only scalar checks for the selected World SqPack resources.
//!
//! This module deliberately stops before resource decoding.  In particular, a
//! standard entry is accepted only when every block takes ironworks' loose-data
//! path.  Compressed blocks are rejected rather than passed to ironworks' stock
//! inflater, whose `read_to_end` call is not an output allocation bound.

use std::io::{self, Read, Seek, SeekFrom};

const SQPACK_MAGIC: &[u8; 8] = b"SqPack\0\0";
const SQPACK_HEADER_LEN: u64 = 16;
const INDEX_HEADER_LEN: u64 = 1024;
const INDEX_ENTRY_LEN: u64 = 16;
const STANDARD_HEADER_LEN: u64 = 24;
const BLOCK_INFO_LEN: u64 = 8;
const BLOCK_HEADER_LEN: u64 = 16;
const MAX_COMPRESSED_BLOCK_SIZE: u32 = 16_000;
pub(crate) const MAX_SELECTED_INDEX_BYTES: usize = 1024 * 1024;
// These are fixture-lane budgets, not claims of production admission.  The
// range limits are the approved physical selected ranges; output limits are
// the approved decoded World-slice budgets.
pub(crate) const MAX_SELECTED_ROOT_EXL_RANGE_BYTES: u64 = 49_932;
pub(crate) const MAX_SELECTED_WORLD_EXH_RANGE_BYTES: u64 = 195;
pub(crate) const MAX_SELECTED_WORLD_EXD_RANGE_BYTES: u64 = 11_172;
pub(crate) const MAX_SELECTED_ROOT_EXL_BYTES: u32 = 256 * 1024;
pub(crate) const MAX_SELECTED_WORLD_EXH_BYTES: u32 = 4 * 1024;
pub(crate) const MAX_SELECTED_WORLD_EXD_BYTES: u32 = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SelectedIndexEntry {
  pub(crate) hash: u64,
  pub(crate) data_file_id: u8,
  pub(crate) offset: u64
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StandardPreflight {
  pub(crate) raw_file_size: u32,
  pub(crate) block_count: u32,
  pub(crate) block_data_base: u32,
  pub(crate) payload_bytes: u64
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StandardPreflightLimits {
  pub(crate) max_range_bytes: u64,
  pub(crate) max_raw_file_size: u32,
  pub(crate) max_block_count: u32
}

impl StandardPreflightLimits {
  pub(crate) const FIXTURE: Self = Self {
    max_range_bytes: 64 * 1024 * 1024,
    max_raw_file_size: 64 * 1024 * 1024,
    max_block_count: 4096
  };

  pub(crate) const SELECTED_ROOT_EXL: Self = Self {
    max_range_bytes: MAX_SELECTED_ROOT_EXL_RANGE_BYTES,
    max_raw_file_size: MAX_SELECTED_ROOT_EXL_BYTES,
    max_block_count: 1024
  };

  pub(crate) const SELECTED_WORLD_EXH: Self = Self {
    max_range_bytes: MAX_SELECTED_WORLD_EXH_RANGE_BYTES,
    max_raw_file_size: MAX_SELECTED_WORLD_EXH_BYTES,
    max_block_count: 1024
  };

  pub(crate) const SELECTED_WORLD_EXD: Self = Self {
    max_range_bytes: MAX_SELECTED_WORLD_EXD_RANGE_BYTES,
    max_raw_file_size: MAX_SELECTED_WORLD_EXD_BYTES,
    max_block_count: 4096
  };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WorldResourcePreflightError {
  InputExceedsCap,
  Truncated,
  InvalidMagic,
  ArithmeticOverflow,
  InvalidIndexHeader,
  InvalidIndexTable,
  SelectedEntryMissing,
  DuplicateSelectedHash,
  SelectedEntryNotDat0,
  DuplicateSelectedOffset,
  InvalidStandardKind,
  InvalidStandardHeader,
  RawFileSizeExceedsCap,
  BlockCountExceedsCap,
  InvalidBlockTable,
  InvalidBlockHeader,
  InvalidBlockExtent,
  OverlappingBlocks,
  CompressedOutputRejected,
  DeclaredSizeMismatch,
  InvalidInitialSeek,
  SeekOutsideSelectedRange,
  ReadOutsideSelectedRange,
  Reader(io::ErrorKind)
}

fn read_u16(bytes: &[u8], offset: u64) -> Result<u16, WorldResourcePreflightError> {
  let end = offset
    .checked_add(2)
    .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
  let slice = bytes
    .get(offset as usize..end as usize)
    .ok_or(WorldResourcePreflightError::Truncated)?;
  Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32(bytes: &[u8], offset: u64) -> Result<u32, WorldResourcePreflightError> {
  let end = offset
    .checked_add(4)
    .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
  let slice = bytes
    .get(offset as usize..end as usize)
    .ok_or(WorldResourcePreflightError::Truncated)?;
  Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn checked_extent(start: u64, length: u64, bound: u64) -> Result<u64, WorldResourcePreflightError> {
  let end = start
    .checked_add(length)
    .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
  if end > bound {
    return Err(WorldResourcePreflightError::InvalidBlockExtent);
  }
  Ok(end)
}

/// Validate the selected index and return the three unique dat0 locations.
///
/// The index layout is the one used by ironworks 0.4.1: the SqPack header's
/// `size` points at a 1024-byte index header, whose index-data section contains
/// 16-byte hash/metadata entries.  No index or data bytes are copied.
pub(crate) fn preflight_selected_index(
  index: &[u8],
  selected_hashes: [u64; 3],
  max_index_bytes: usize
) -> Result<[SelectedIndexEntry; 3], WorldResourcePreflightError> {
  if index.len() > MAX_SELECTED_INDEX_BYTES || index.len() > max_index_bytes {
    return Err(WorldResourcePreflightError::InputExceedsCap);
  }
  if index.len() < SQPACK_HEADER_LEN as usize {
    return Err(WorldResourcePreflightError::Truncated);
  }
  if index.get(..SQPACK_MAGIC.len()) != Some(SQPACK_MAGIC.as_slice()) {
    return Err(WorldResourcePreflightError::InvalidMagic);
  }

  let header_offset = u64::from(read_u32(index, 8)?);
  if header_offset < SQPACK_HEADER_LEN {
    return Err(WorldResourcePreflightError::InvalidIndexHeader);
  }
  let header_end = header_offset
    .checked_add(INDEX_HEADER_LEN)
    .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
  if header_end > index.len() as u64 {
    return Err(WorldResourcePreflightError::InvalidIndexHeader);
  }

  let table_offset = u64::from(read_u32(index, header_offset + 8)?);
  let table_size = u64::from(read_u32(index, header_offset + 12)?);
  let table_end = table_offset
    .checked_add(table_size)
    .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
  if table_offset < header_end || table_end > index.len() as u64 || table_size % INDEX_ENTRY_LEN != 0 {
    return Err(WorldResourcePreflightError::InvalidIndexTable);
  }

  let mut found = [None; 3];
  let count = table_size / INDEX_ENTRY_LEN;
  for entry_number in 0..count {
    let entry_offset = table_offset
      .checked_add(
        entry_number
          .checked_mul(INDEX_ENTRY_LEN)
          .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?
      )
      .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
    let hash = u64::from_le_bytes(
      index[entry_offset as usize..(entry_offset + 8) as usize]
        .try_into()
        .map_err(|_| WorldResourcePreflightError::Truncated)?
    );
    for (selected_number, selected_hash) in selected_hashes.iter().enumerate() {
      if hash == *selected_hash {
        if found[selected_number].is_some() {
          return Err(WorldResourcePreflightError::DuplicateSelectedHash);
        }
        let metadata = read_u32(index, entry_offset + 12)?;
        if metadata & 1 != 0 {
          return Err(WorldResourcePreflightError::SelectedEntryNotDat0);
        }
        let data_file_id = ((metadata & 0b1110) >> 1) as u8;
        if data_file_id != 0 {
          return Err(WorldResourcePreflightError::SelectedEntryNotDat0);
        }
        let offset = u64::from(metadata & !0xF)
          .checked_mul(8)
          .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
        found[selected_number] = Some(SelectedIndexEntry {
          hash,
          data_file_id,
          offset
        });
      }
    }
  }

  let entries = [
    found[0].ok_or(WorldResourcePreflightError::SelectedEntryMissing)?,
    found[1].ok_or(WorldResourcePreflightError::SelectedEntryMissing)?,
    found[2].ok_or(WorldResourcePreflightError::SelectedEntryMissing)?
  ];
  for left in 0..entries.len() {
    for right in (left + 1)..entries.len() {
      if entries[left].offset == entries[right].offset {
        return Err(WorldResourcePreflightError::DuplicateSelectedOffset);
      }
    }
  }
  Ok(entries)
}

/// Validate exactly three selected standard dat ranges without decoding them.
pub(crate) fn preflight_standard_ranges(
  ranges: [&[u8]; 3],
  limits: StandardPreflightLimits
) -> Result<[StandardPreflight; 3], WorldResourcePreflightError> {
  Ok([
    preflight_standard_entry(ranges[0], limits)?,
    preflight_standard_entry(ranges[1], limits)?,
    preflight_standard_entry(ranges[2], limits)?
  ])
}

/// Validate one immutable standard entry range.  The fixed 24-byte prefix is
/// followed by the 8-byte block table; `header_size` is the variable,
/// entry-relative block-data base.  Only loose blocks are accepted; this
/// function never invokes an inflater or allocates by declaration.
pub(crate) fn preflight_standard_entry(
  range: &[u8],
  limits: StandardPreflightLimits
) -> Result<StandardPreflight, WorldResourcePreflightError> {
  if range.len() as u64 > limits.max_range_bytes {
    return Err(WorldResourcePreflightError::InputExceedsCap);
  }
  if range.len() < STANDARD_HEADER_LEN as usize {
    return Err(WorldResourcePreflightError::Truncated);
  }
  let header_size = read_u32(range, 0)?;
  if u64::from(header_size) < STANDARD_HEADER_LEN || u64::from(header_size) > range.len() as u64 {
    return Err(WorldResourcePreflightError::InvalidStandardHeader);
  }
  if read_u32(range, 4)? != 2 {
    return Err(WorldResourcePreflightError::InvalidStandardKind);
  }
  let raw_file_size = read_u32(range, 8)?;
  if raw_file_size > limits.max_raw_file_size {
    return Err(WorldResourcePreflightError::RawFileSizeExceedsCap);
  }
  let block_count = read_u32(range, 20)?;
  if block_count > limits.max_block_count {
    return Err(WorldResourcePreflightError::BlockCountExceedsCap);
  }

  let table_size_u32 = block_count
    .checked_mul(BLOCK_INFO_LEN as u32)
    .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
  let table_end_u32 = (STANDARD_HEADER_LEN as u32)
    .checked_add(table_size_u32)
    .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
  let table_end = u64::from(table_end_u32);
  if table_end > u64::from(header_size) || table_end > range.len() as u64 {
    return Err(WorldResourcePreflightError::InvalidBlockTable);
  }

  let mut payload_bytes = 0u64;
  for block_number in 0..block_count {
    let info_offset = STANDARD_HEADER_LEN
      .checked_add(
        u64::from(block_number)
          .checked_mul(BLOCK_INFO_LEN)
          .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?
      )
      .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
    let block_offset = u64::from(read_u32(range, info_offset)?);
    let info_decompressed = u32::from(read_u16(range, info_offset + 6)?);
    let block_start = u64::from(header_size)
      .checked_add(block_offset)
      .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
    if block_start < table_end {
      return Err(WorldResourcePreflightError::InvalidBlockExtent);
    }
    let block_end_header = checked_extent(block_start, BLOCK_HEADER_LEN, range.len() as u64)?;
    let header_compressed = read_u32(range, block_start + 8)?;
    let header_decompressed = read_u32(range, block_start + 12)?;
    if header_decompressed != info_decompressed {
      return Err(WorldResourcePreflightError::DeclaredSizeMismatch);
    }
    // ironworks treats <= 16000 as compressed and sends it to DeflateDecoder.
    // Reject that path explicitly: the stock reader's read_to_end is unbounded.
    if header_compressed <= MAX_COMPRESSED_BLOCK_SIZE {
      return Err(WorldResourcePreflightError::CompressedOutputRejected);
    }
    let block_end = checked_extent(block_end_header, u64::from(header_decompressed), range.len() as u64)?;
    if block_end < block_end_header {
      return Err(WorldResourcePreflightError::ArithmeticOverflow);
    }
    for prior in 0..block_number {
      let prior_info = STANDARD_HEADER_LEN
        .checked_add(
          u64::from(prior)
            .checked_mul(BLOCK_INFO_LEN)
            .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?
        )
        .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
      let prior_start = u64::from(header_size)
        .checked_add(u64::from(read_u32(range, prior_info)?))
        .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
      let prior_decompressed = u64::from(read_u16(range, prior_info + 6)?);
      let prior_end = checked_extent(
        prior_start,
        BLOCK_HEADER_LEN
          .checked_add(prior_decompressed)
          .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?,
        range.len() as u64
      )?;
      if block_start < prior_end && prior_start < block_end {
        return Err(WorldResourcePreflightError::OverlappingBlocks);
      }
    }
    payload_bytes = payload_bytes
      .checked_add(u64::from(header_decompressed))
      .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
  }
  if payload_bytes != u64::from(raw_file_size) {
    return Err(WorldResourcePreflightError::DeclaredSizeMismatch);
  }
  Ok(StandardPreflight {
    raw_file_size,
    block_count,
    block_data_base: header_size,
    payload_bytes
  })
}

/// A `Read + Seek` view whose only legal bytes are one already-selected range.
/// The caller must first seek to the range's absolute start.  It never creates
/// a buffer proportional to the declared data size.
pub(crate) struct SelectedRangeCursor<R> {
  reader: R,
  start: u64,
  end: u64,
  position: u64,
  started: bool
}

impl<R> SelectedRangeCursor<R> {
  pub(crate) fn new(reader: R, start: u64, length: u64) -> Result<Self, WorldResourcePreflightError> {
    let end = start
      .checked_add(length)
      .ok_or(WorldResourcePreflightError::ArithmeticOverflow)?;
    Ok(Self {
      reader,
      start,
      end,
      position: start,
      started: false
    })
  }
}

impl<R: Read + Seek> Read for SelectedRangeCursor<R> {
  fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
    if !self.started {
      return Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        "selected range was not anchored"
      ));
    }
    if self.position == self.end || buffer.is_empty() {
      return Ok(0);
    }
    let remaining = self.end - self.position;
    let permitted = remaining.min(buffer.len() as u64) as usize;
    let read = self.reader.read(&mut buffer[..permitted])?;
    self.position = self
      .position
      .checked_add(u64::try_from(read).map_err(|_| io::Error::other("reader count overflow"))?)
      .ok_or_else(|| io::Error::other("selected range position overflow"))?;
    if self.position > self.end {
      return Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "reader crossed selected range"
      ));
    }
    Ok(read)
  }
}

impl<R: Read + Seek> Seek for SelectedRangeCursor<R> {
  fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
    let target = match from {
      SeekFrom::Start(offset) => offset,
      SeekFrom::Current(delta) => signed_seek(self.position, delta)?,
      SeekFrom::End(delta) => signed_seek(self.end, delta)?
    };
    if !self.started {
      if target != self.start {
        return Err(io::Error::new(
          io::ErrorKind::InvalidInput,
          "first seek must anchor selected range"
        ));
      }
      self.started = true;
    } else if target < self.start || target > self.end {
      return Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        "seek leaves selected range"
      ));
    }
    self.reader.seek(SeekFrom::Start(target))?;
    self.position = target;
    Ok(target)
  }
}

fn signed_seek(base: u64, delta: i64) -> io::Result<u64> {
  if delta >= 0 {
    base.checked_add(delta as u64)
  } else {
    base.checked_sub(delta.unsigned_abs())
  }
  .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "seek arithmetic overflow"))
}
