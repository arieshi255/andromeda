use super::world_resource_preflight::{
  MAX_SELECTED_INDEX_BYTES, SelectedRangeCursor, StandardPreflightLimits, WorldResourcePreflightError,
  preflight_selected_index, preflight_standard_entry, preflight_standard_ranges
};
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::sync::{
  Arc,
  atomic::{AtomicUsize, Ordering}
};

fn put_u16(bytes: &mut [u8], offset: usize, value: u16) {
  bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn put_u32(bytes: &mut [u8], offset: usize, value: u32) {
  bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn selected_index() -> (Vec<u8>, [u64; 3]) {
  let header_offset = 16usize;
  let table_offset = header_offset + 1024;
  let hashes = [0x1111_u64, 0x2222_u64, 0x3333_u64];
  let mut bytes = vec![0u8; table_offset + 3 * 16];
  bytes[..8].copy_from_slice(b"SqPack\0\0");
  put_u32(&mut bytes, 8, header_offset as u32);
  put_u32(&mut bytes, header_offset + 8, table_offset as u32);
  put_u32(&mut bytes, header_offset + 12, 3 * 16);
  for (number, hash) in hashes.iter().enumerate() {
    let offset = table_offset + number * 16;
    bytes[offset..offset + 8].copy_from_slice(&hash.to_le_bytes());
    // FileMetadata's offset is (metadata & !0xf) * 8.  The selected
    // locations are therefore deliberately 128-byte aligned.
    put_u32(&mut bytes, offset + 12, (16 + number as u32 * 16) | 0);
  }
  (bytes, hashes)
}

fn standard_range(payload: &[u8]) -> Vec<u8> {
  // Independently hand-specified fixture layout: H=64, table [24, 32),
  // BlockInfo.offset=8, block header at 72, payload at 88.  Do not derive
  // these addresses from the validator's calculations.
  let block_start = 72;
  let payload_start = 88;
  let mut bytes = vec![0u8; payload_start + payload.len()];
  put_u32(&mut bytes, 0, 64);
  put_u32(&mut bytes, 4, 2);
  put_u32(&mut bytes, 8, payload.len() as u32);
  put_u32(&mut bytes, 20, 1);
  put_u32(&mut bytes, 24, 8);
  put_u16(&mut bytes, 28, 1);
  put_u16(&mut bytes, 30, payload.len() as u16);
  // BlockHeader.size is intentionally opaque: ironworks reads but does not
  // interpret it.  The two declared sizes below are the checked fields.
  put_u32(&mut bytes, block_start, 0);
  put_u32(&mut bytes, block_start + 8, 32_000);
  put_u32(&mut bytes, block_start + 12, payload.len() as u32);
  bytes[payload_start..].copy_from_slice(payload);
  bytes
}

fn two_block_range(first: &[u8], second: &[u8]) -> Vec<u8> {
  // Independent N=2 fixture: H=64, table [24, 40), block headers at 72 and
  // 120, with deliberate gaps before and between the blocks.
  let mut bytes = vec![0u8; 136 + second.len()];
  put_u32(&mut bytes, 0, 64);
  put_u32(&mut bytes, 4, 2);
  put_u32(&mut bytes, 8, (first.len() + second.len()) as u32);
  put_u32(&mut bytes, 20, 2);
  put_u32(&mut bytes, 24, 8);
  put_u16(&mut bytes, 28, 7);
  put_u16(&mut bytes, 30, first.len() as u16);
  put_u32(&mut bytes, 32, 56);
  put_u16(&mut bytes, 36, 9);
  put_u16(&mut bytes, 38, second.len() as u16);
  put_u32(&mut bytes, 72 + 8, 32_000);
  put_u32(&mut bytes, 72 + 12, first.len() as u32);
  bytes[88..88 + first.len()].copy_from_slice(first);
  put_u32(&mut bytes, 120 + 8, 32_000);
  put_u32(&mut bytes, 120 + 12, second.len() as u32);
  bytes[136..].copy_from_slice(second);
  bytes
}

fn old_h24_range(payload: &[u8]) -> Vec<u8> {
  let mut bytes = vec![0u8; 56 + payload.len()];
  put_u32(&mut bytes, 0, 24);
  put_u32(&mut bytes, 4, 2);
  put_u32(&mut bytes, 8, payload.len() as u32);
  put_u32(&mut bytes, 20, 1);
  put_u32(&mut bytes, 24, 8);
  put_u16(&mut bytes, 28, 1);
  put_u16(&mut bytes, 30, payload.len() as u16);
  put_u32(&mut bytes, 40 + 8, 32_000);
  put_u32(&mut bytes, 40 + 12, payload.len() as u32);
  bytes[56..].copy_from_slice(payload);
  bytes
}

#[test]
fn valid_index_and_three_loose_standard_ranges_pass() {
  let (index, hashes) = selected_index();
  let entries = preflight_selected_index(&index, hashes, index.len()).expect("selected index");
  assert_eq!(entries[0].offset, 128);
  assert_eq!(entries[1].offset, 256);
  assert_eq!(entries[2].offset, 384);
  assert_eq!(entries[0].data_file_id, 0);

  let first = standard_range(b"first");
  let second = standard_range(b"second");
  let third = standard_range(b"third");
  let result = preflight_standard_ranges([&first, &second, &third], StandardPreflightLimits::FIXTURE)
    .expect("three standard ranges");
  assert_eq!(result[0].payload_bytes, 5);
  assert_eq!(result[0].block_data_base, 64);
  assert_eq!(result[1].raw_file_size, 6);
  assert_eq!(result[2].block_count, 1);

  let two = two_block_range(b"one", b"two");
  let observed = preflight_standard_entry(&two, StandardPreflightLimits::FIXTURE).expect("two loose blocks");
  assert_eq!(observed.raw_file_size, 6);
  assert_eq!(observed.block_count, 2);
  assert_eq!(observed.block_data_base, 64);
  assert_eq!(observed.payload_bytes, 6);
}

#[test]
fn standard_layout_and_extent_mutations_fail_at_intended_branches() {
  let limits = StandardPreflightLimits::FIXTURE;

  let mut table_beyond_h = standard_range(b"payload");
  put_u32(&mut table_beyond_h, 0, 24);
  assert_eq!(
    preflight_standard_entry(&table_beyond_h, limits),
    Err(WorldResourcePreflightError::InvalidBlockTable)
  );

  let mut header_beyond_range = standard_range(b"payload");
  put_u32(&mut header_beyond_range, 0, u32::MAX);
  assert_eq!(
    preflight_standard_entry(&header_beyond_range, limits),
    Err(WorldResourcePreflightError::InvalidStandardHeader)
  );

  let old = old_h24_range(b"payload");
  assert_eq!(
    preflight_standard_entry(&old, limits),
    Err(WorldResourcePreflightError::InvalidBlockTable)
  );

  let mut zero_offset = standard_range(b"zero");
  let block_and_payload = zero_offset[72..].to_vec();
  zero_offset[64..64 + block_and_payload.len()].copy_from_slice(&block_and_payload);
  put_u32(&mut zero_offset, 24, 0);
  zero_offset.truncate(80 + 4);
  let zero_observed = preflight_standard_entry(&zero_offset, limits).expect("zero block offset");
  assert_eq!(zero_observed.payload_bytes, 4);

  let mut truncated = standard_range(b"payload");
  truncated.truncate(87);
  assert_eq!(
    preflight_standard_entry(&truncated, limits),
    Err(WorldResourcePreflightError::InvalidBlockExtent)
  );

  let mut overlap = two_block_range(b"one", b"two");
  put_u32(&mut overlap, 32, 8);
  assert_eq!(
    preflight_standard_entry(&overlap, limits),
    Err(WorldResourcePreflightError::OverlappingBlocks)
  );

  let mut table_size_mismatch = two_block_range(b"one", b"two");
  put_u16(&mut table_size_mismatch, 38, 99);
  assert_eq!(
    preflight_standard_entry(&table_size_mismatch, limits),
    Err(WorldResourcePreflightError::DeclaredSizeMismatch)
  );

  let mut header_size_mismatch = two_block_range(b"one", b"two");
  put_u32(&mut header_size_mismatch, 132, 99);
  assert_eq!(
    preflight_standard_entry(&header_size_mismatch, limits),
    Err(WorldResourcePreflightError::DeclaredSizeMismatch)
  );
}

#[test]
fn selected_caps_allow_just_under_and_reject_input_or_output_overages() {
  let cases = [
    StandardPreflightLimits::SELECTED_ROOT_EXL,
    StandardPreflightLimits::SELECTED_WORLD_EXH,
    StandardPreflightLimits::SELECTED_WORLD_EXD
  ];
  for limits in cases {
    let just_under_input = standard_range(&vec![0; limits.max_range_bytes as usize - 89]);
    assert!(preflight_standard_entry(&just_under_input, limits).is_ok());

    let just_over_input = vec![0; limits.max_range_bytes as usize + 1];
    assert_eq!(
      preflight_standard_entry(&just_over_input, limits),
      Err(WorldResourcePreflightError::InputExceedsCap)
    );

    let mut just_under_output = standard_range(b"x");
    put_u32(&mut just_under_output, 8, limits.max_raw_file_size - 1);
    assert_eq!(
      preflight_standard_entry(&just_under_output, limits),
      Err(WorldResourcePreflightError::DeclaredSizeMismatch)
    );

    let mut just_over_output = standard_range(b"x");
    put_u32(&mut just_over_output, 8, limits.max_raw_file_size + 1);
    assert_eq!(
      preflight_standard_entry(&just_over_output, limits),
      Err(WorldResourcePreflightError::RawFileSizeExceedsCap)
    );
  }
}

#[test]
fn index_mutations_fail_before_selection() {
  let (mut index, hashes) = selected_index();
  index[0] = b'X';
  assert_eq!(
    preflight_selected_index(&index, hashes, index.len()),
    Err(WorldResourcePreflightError::InvalidMagic)
  );

  let (mut index, hashes) = selected_index();
  put_u32(&mut index, 8, u32::MAX);
  assert_eq!(
    preflight_selected_index(&index, hashes, index.len()),
    Err(WorldResourcePreflightError::InvalidIndexHeader)
  );

  let (mut index, hashes) = selected_index();
  put_u32(&mut index, 16 + 8, u32::MAX);
  assert_eq!(
    preflight_selected_index(&index, hashes, index.len()),
    Err(WorldResourcePreflightError::InvalidIndexTable)
  );

  let (mut index, hashes) = selected_index();
  put_u32(&mut index, 16 + 12, 16);
  assert_eq!(
    preflight_selected_index(&index, hashes, index.len()),
    Err(WorldResourcePreflightError::SelectedEntryMissing)
  );

  let (mut index, hashes) = selected_index();
  let table_offset = 16 + 1024;
  let duplicate = index[table_offset..table_offset + 16].to_vec();
  index.extend_from_slice(&duplicate);
  put_u32(&mut index, 16 + 12, 4 * 16);
  assert_eq!(
    preflight_selected_index(&index, hashes, index.len()),
    Err(WorldResourcePreflightError::DuplicateSelectedHash)
  );

  let (mut index, hashes) = selected_index();
  put_u32(&mut index, table_offset + 12, 2);
  assert_eq!(
    preflight_selected_index(&index, hashes, index.len()),
    Err(WorldResourcePreflightError::SelectedEntryNotDat0)
  );

  let (mut index, hashes) = selected_index();
  let first_metadata = u32::from_le_bytes(index[table_offset + 12..table_offset + 16].try_into().unwrap());
  put_u32(&mut index, table_offset + 2 * 16 + 12, first_metadata);
  assert_eq!(
    preflight_selected_index(&index, hashes, index.len()),
    Err(WorldResourcePreflightError::DuplicateSelectedOffset)
  );

  let oversized = vec![0u8; MAX_SELECTED_INDEX_BYTES + 1];
  assert_eq!(
    preflight_selected_index(&oversized, hashes, usize::MAX),
    Err(WorldResourcePreflightError::InputExceedsCap)
  );
}

#[test]
fn standard_mutations_reject_kind_count_huge_raw_and_declarations() {
  let limits = StandardPreflightLimits::FIXTURE;
  let mut changed = standard_range(b"payload");
  put_u32(&mut changed, 4, 1);
  assert_eq!(
    preflight_standard_entry(&changed, limits),
    Err(WorldResourcePreflightError::InvalidStandardKind)
  );

  let mut overcount = standard_range(b"payload");
  put_u32(&mut overcount, 20, 2);
  put_u32(&mut overcount, 32, u32::MAX);
  assert_eq!(
    preflight_standard_entry(&overcount, limits),
    Err(WorldResourcePreflightError::InvalidBlockExtent)
  );

  let mut huge_raw = standard_range(b"payload");
  put_u32(&mut huge_raw, 8, limits.max_raw_file_size + 1);
  assert_eq!(
    preflight_standard_entry(&huge_raw, limits),
    Err(WorldResourcePreflightError::RawFileSizeExceedsCap)
  );

  let mut compressed = standard_range(b"payload");
  put_u16(&mut compressed, 28, 1);
  put_u32(&mut compressed, 72 + 8, 1);
  assert_eq!(
    preflight_standard_entry(&compressed, limits),
    Err(WorldResourcePreflightError::CompressedOutputRejected)
  );

  let mut declaration = standard_range(b"payload");
  put_u32(&mut declaration, 24, u32::MAX);
  assert_eq!(
    preflight_standard_entry(&declaration, limits),
    Err(WorldResourcePreflightError::InvalidBlockExtent)
  );

  let mut mismatch = standard_range(b"payload");
  put_u32(&mut mismatch, 8, 99);
  assert_eq!(
    preflight_standard_entry(&mismatch, limits),
    Err(WorldResourcePreflightError::DeclaredSizeMismatch)
  );
}

struct TrackingReader {
  inner: Cursor<Vec<u8>>,
  max_requested: Arc<AtomicUsize>,
  calls: Arc<AtomicUsize>
}

impl Read for TrackingReader {
  fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
    self.max_requested.fetch_max(buffer.len(), Ordering::Relaxed);
    self.calls.fetch_add(1, Ordering::Relaxed);
    self.inner.read(buffer)
  }
}

impl Seek for TrackingReader {
  fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
    self.inner.seek(position)
  }
}

#[test]
fn selected_range_cursor_reads_to_eof_without_crossing_range() {
  let max_requested = Arc::new(AtomicUsize::new(0));
  let calls = Arc::new(AtomicUsize::new(0));
  let source = TrackingReader {
    inner: Cursor::new(b"gap--selected-data--tail".to_vec()),
    max_requested: Arc::clone(&max_requested),
    calls: Arc::clone(&calls)
  };
  let mut cursor = SelectedRangeCursor::new(source, 5, 13).expect("cursor");
  let mut one = [0u8; 1];
  assert_eq!(
    cursor.read(&mut one).unwrap_err().kind(),
    std::io::ErrorKind::InvalidInput
  );
  assert!(cursor.seek(SeekFrom::Start(4)).is_err());
  assert_eq!(cursor.seek(SeekFrom::Start(5)).expect("anchor"), 5);
  cursor.read_exact(&mut one).expect("selected byte");
  assert_eq!(&one, b"s");
  let mut large = [0u8; 20];
  assert_eq!(cursor.read(&mut large).expect("remaining selected bytes"), 12);
  assert_eq!(&large[..12], b"elected-data");
  assert_eq!(cursor.read(&mut large).expect("selected-range eof"), 0);
  assert_eq!(max_requested.load(Ordering::Relaxed), 12);
  assert_eq!(calls.load(Ordering::Relaxed), 2);
  assert!(cursor.seek(SeekFrom::Start(19)).is_err());
  assert!(cursor.seek(SeekFrom::Current(5)).is_err());
  assert!(cursor.seek(SeekFrom::Current(-5)).is_ok());
  assert!(cursor.seek(SeekFrom::Current(-100)).is_err());
  assert!(cursor.seek(SeekFrom::End(1)).is_err());
}
