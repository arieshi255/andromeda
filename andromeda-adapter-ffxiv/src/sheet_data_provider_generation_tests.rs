#[test]
#[ignore = "requires the approved installed Wine sheet root"]
fn cached_table_keeps_same_session_reads_generation_bound() {
  let fixture = fixture();
  let table = table(&fixture);
  let metadata = metadata(&fixture, table);
  assert_eq!(metadata.generation, fixture.generation);
  let (values, bytes) = row_values(&fixture, table.row_values.unwrap(), "World", 0, 21, AN_FFXIV_NO_SUBROW);
  let name = values.iter().find(|value| value.ordinal == 1).expect("World.Name value");
  assert_eq!(span(&bytes, name.bytes_offset, name.bytes_len), b"Ravana");

  let mut stale_count = u32::MAX;
  let mut stale_required = u64::MAX;
  assert_eq!(
    unsafe {
      table.metadata.unwrap()(
        context(&fixture),
        fixture.generation + 1,
        ptr::null_mut(),
        0,
        ptr::null_mut(),
        0,
        &mut stale_count,
        &mut stale_required
      )
    },
    AN_STATUS_STALE
  );
  assert_eq!(stale_count, u32::MAX);
  assert_eq!(stale_required, u64::MAX);

  fixture.data.set_marker_observation_for_test("retired-marker");
  let mut retired_count = u32::MAX;
  let mut retired_required = u64::MAX;
  assert_eq!(
    unsafe {
      table.row_values.unwrap()(
        context(&fixture),
        fixture.generation,
        AnStr {
          ptr: b"World".as_ptr(),
          len: 5
        },
        0,
        21,
        AN_FFXIV_NO_SUBROW,
        ptr::null_mut(),
        0,
        ptr::null_mut(),
        0,
        &mut retired_count,
        &mut retired_required
      )
    },
    AN_STATUS_NOT_READY
  );
  assert_eq!(retired_count, u32::MAX);
  assert_eq!(retired_required, u64::MAX);
}
