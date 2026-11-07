use super::*;

fn section(name: &[u8; 8], size: u32, rva: u32) -> [u8; 40] {
  let mut bytes = [0; 40];
  bytes[..8].copy_from_slice(name);
  bytes[8..12].copy_from_slice(&size.to_le_bytes());
  bytes[12..16].copy_from_slice(&rva.to_le_bytes());
  bytes[16..20].copy_from_slice(&0x800u32.to_le_bytes());
  bytes
}

#[test]
fn text_uses_exact_name_rva_and_virtual_size_not_raw_size_or_permissions() {
  let mut sections = section(b"text\0\0\0\0", 0x444, 0x3000).to_vec();
  sections.extend_from_slice(&section(b".text\0\0\0", 0x321, 0x1000));
  assert_eq!(
    text_section(&sections, 0x400, 0x5000),
    Some(SectionRange {
      offset: 0x1000,
      length: 0x321
    })
  );
}

#[test]
fn missing_duplicate_empty_truncated_and_out_of_image_text_are_rejected() {
  let good = section(b".text\0\0\0", 0x1000, 0x1000);
  assert_eq!(
    text_section(&section(b"text\0\0\0\0", 0x1000, 0x1000), 0x400, 0x5000),
    None
  );
  assert_eq!(text_section(&[good, good].concat(), 0x400, 0x5000), None);
  assert_eq!(text_section(&good[..39], 0x400, 0x5000), None);
  for (length, offset) in [(0, 0x1000), (1, 0x100), (0x2000, 0x4000), (u32::MAX, 0x1000)] {
    assert_eq!(
      text_section(&section(b".text\0\0\0", length, offset), 0x400, 0x5000),
      None
    );
  }
}

#[test]
fn loaded_section_table_bounds_and_optional_header_size_are_checked() {
  let mut image = vec![0u8; 0x1000];
  let nt_offset = 0x80;
  image[nt_offset + 6..nt_offset + 8].copy_from_slice(&1u16.to_le_bytes());
  image[nt_offset + 20..nt_offset + 22].copy_from_slice(&0x100u16.to_le_bytes());
  image[nt_offset + 84..nt_offset + 88].copy_from_slice(&0x400u32.to_le_bytes());
  let table = nt_offset + 24 + 0x100;
  image[table..table + 40].copy_from_slice(&section(b".text\0\0\0", 0x321, 0x1000));
  let read = |image: &[u8]| {
    read_text_section(
      image.as_ptr() as u64,
      0x5000,
      0x1000,
      nt_offset as u64,
      &image[nt_offset..nt_offset + 136]
    )
  };
  assert_eq!(
    read(&image),
    Some(SectionRange {
      offset: 0x1000,
      length: 0x321
    })
  );
  for (offset, value) in [(6, 0u16), (6, 97), (20, 0xffff), (20, 0)] {
    let mut changed = image.clone();
    changed[nt_offset + offset..nt_offset + offset + 2].copy_from_slice(&value.to_le_bytes());
    assert_eq!(read(&changed), None);
  }
  for size in [0u32, table as u32 + 39, 0x1001, 0x6000] {
    let mut changed = image.clone();
    changed[nt_offset + 84..nt_offset + 88].copy_from_slice(&size.to_le_bytes());
    assert_eq!(read(&changed), None);
  }
  println!("PE_TEXT_RANGE_BODY_DONE exact_name=verified virtual_size=verified malformed_headers=rejected");
}
