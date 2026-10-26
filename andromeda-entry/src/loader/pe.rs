use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const DOS_MAGIC: u16 = 0x5a4d;
const PE_MAGIC: u32 = 0x0000_4550;
const AMD64: u16 = 0x8664;
const OPTIONAL_MAGIC_PE32_PLUS: u16 = 0x20b;
pub(crate) const MAX_HEADER: usize = 64 * 1024;
const MAX_OPTIONAL_HEADER: usize = 4096;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Identity {
  pub(crate) file_size: u64,
  pub(crate) timestamp: u32,
  pub(crate) image_size: u32,
  pub(crate) entry_rva: u32,
  pub(crate) image_base: u64,
  pub(crate) section_alignment: u32,
  pub(crate) entry_section_rva: u32,
  pub(crate) entry_section_size: u32,
  pub(crate) entry_section_characteristics: u32,
  pub(crate) machine: u16
}

pub(crate) fn read_disk(path: &Path) -> Result<Identity, String> {
  let mut file = File::open(path).map_err(|error| format!("open {}: {error}", path.display()))?;
  let file_size = file
    .metadata()
    .map_err(|error| format!("stat {}: {error}", path.display()))?
    .len();
  let header = staged_header(0, |offset, size| {
    let offset = u64::try_from(offset).map_err(|_| "PE header file offset overflow".to_string())?;
    file
      .seek(SeekFrom::Start(offset))
      .map_err(|error| format!("read {}: {error}", path.display()))?;
    let mut bytes = vec![0; size];
    file
      .read_exact(&mut bytes)
      .map_err(|error| format!("read {}: {error}", path.display()))?;
    Ok(bytes)
  })?;
  parse(&header, file_size)
}

/// Read only the PE header extent declared by the image.  The callback is
/// deliberately staged: DOS, NT/COFF, optional header, then SizeOfHeaders.
/// This keeps remote reads bounded before SizeOfImage is known.
pub(crate) fn staged_header<F>(base: usize, mut read: F) -> Result<Vec<u8>, String>
where
  F: FnMut(usize, usize) -> Result<Vec<u8>, String>
{
  let dos = staged_read(&mut read, base, 64, "DOS header")?;
  let nt_offset = u32_at(&dos, 0x3c)? as usize;
  if nt_offset < 64 || nt_offset > MAX_HEADER - 24 {
    return Err("PE e_lfanew exceeds the bounded header extent".into());
  }
  let nt_address = base.checked_add(nt_offset).ok_or("PE NT header address overflow")?;
  let coff = staged_read(&mut read, nt_address, 24, "COFF header")?;
  if u32_at(&coff, 0)? != PE_MAGIC {
    return Err("missing PE signature".into());
  }
  let machine = u16_at(&coff, 4)?;
  let sections = u16_at(&coff, 6)? as usize;
  let optional_size = u16_at(&coff, 20)? as usize;
  if machine != AMD64 ||
    sections == 0 ||
    sections > 96 ||
    optional_size < 120 ||
    optional_size > MAX_OPTIONAL_HEADER ||
    optional_size > MAX_HEADER - nt_offset - 24
  {
    return Err("invalid bounded PE64 COFF declaration".into());
  }
  let optional_address = nt_address
    .checked_add(24)
    .ok_or("PE optional header address overflow")?;
  let optional = staged_read(&mut read, optional_address, optional_size, "optional header")?;
  if u16_at(&optional, 0)? != OPTIONAL_MAGIC_PE32_PLUS {
    return Err("invalid PE32+ optional header".into());
  }
  let image_size = u32_at(&optional, 56)? as usize;
  let headers_size = u32_at(&optional, 60)? as usize;
  let section_table_size = sections.checked_mul(40).ok_or("PE section table overflow")?;
  let known_header_end = nt_offset
    .checked_add(24)
    .and_then(|value| value.checked_add(optional_size))
    .and_then(|value| value.checked_add(section_table_size))
    .ok_or("PE known header extent overflow")?;
  if image_size == 0 || headers_size < known_header_end || headers_size > image_size || headers_size > MAX_HEADER {
    return Err("PE SizeOfHeaders/SizeOfImage bounds are invalid".into());
  }
  staged_read(&mut read, base, headers_size, "declared PE headers")
}

fn staged_read<F>(read: &mut F, address: usize, size: usize, stage: &str) -> Result<Vec<u8>, String>
where
  F: FnMut(usize, usize) -> Result<Vec<u8>, String>
{
  let bytes = read(address, size)?;
  if bytes.len() != size {
    return Err(format!("{stage} reader returned a short buffer"));
  }
  Ok(bytes)
}

pub(crate) fn parse(bytes: &[u8], file_size: u64) -> Result<Identity, String> {
  if bytes.len() < 0x40 || u16_at(bytes, 0)? != DOS_MAGIC {
    return Err("not a DOS PE image".into());
  }
  let nt_offset = u32_at(bytes, 0x3c)? as usize;
  let minimum = nt_offset.checked_add(24).ok_or("PE header overflow")?;
  if minimum > bytes.len() || u32_at(bytes, nt_offset)? != PE_MAGIC {
    return Err("missing PE signature".into());
  }
  let machine = u16_at(bytes, nt_offset + 4)?;
  let sections = u16_at(bytes, nt_offset + 6)? as usize;
  let optional_size = u16_at(bytes, nt_offset + 20)? as usize;
  if machine != AMD64 || sections == 0 || sections > 96 || optional_size < 120 {
    return Err("target is not a PE64 AMD64 image".into());
  }
  let optional = nt_offset.checked_add(24).ok_or("optional header overflow")?;
  if optional.checked_add(optional_size).ok_or("optional header overflow")? > bytes.len() ||
    u16_at(bytes, optional)? != OPTIONAL_MAGIC_PE32_PLUS
  {
    return Err("invalid PE32+ optional header".into());
  }
  let entry_rva = u32_at(bytes, optional + 16)?;
  let image_base = u64_at(bytes, optional + 24)?;
  let section_alignment = u32_at(bytes, optional + 32)?;
  let image_size = u32_at(bytes, optional + 56)?;
  let headers_size = u32_at(bytes, optional + 60)?;
  if entry_rva == 0 ||
    image_size < headers_size ||
    headers_size as usize > bytes.len() ||
    section_alignment == 0 ||
    entry_rva >= image_size ||
    (entry_rva as usize & 0xfff) + 14 > 0x1000
  {
    return Err("invalid PE image bounds".into());
  }
  let section_table = optional.checked_add(optional_size).ok_or("section table overflow")?;
  let section_table_size = sections.checked_mul(40).ok_or("section table overflow")?;
  if section_table
    .checked_add(section_table_size)
    .ok_or("section table overflow")? >
    bytes.len()
  {
    return Err("truncated PE section table".into());
  }
  let mut entry_section = None;
  for index in 0..sections {
    let section = section_table + index * 40;
    let virtual_size = u32_at(bytes, section + 8)? as u64;
    let virtual_address = u32_at(bytes, section + 12)? as u64;
    let raw_size = u32_at(bytes, section + 16)? as u64;
    let span = virtual_size.max(raw_size);
    let end = virtual_address.checked_add(span).ok_or("section bounds overflow")?;
    if end <= image_size as u64 &&
      (entry_rva as u64) >= virtual_address &&
      (entry_rva as u64).checked_add(14).ok_or("entry bounds overflow")? <= end
    {
      entry_section = Some((virtual_address as u32, span as u32, u32_at(bytes, section + 36)?));
      break;
    }
  }
  let (entry_section_rva, entry_section_size, entry_section_characteristics) =
    entry_section.ok_or("entrypoint is not inside a complete executable section")?;
  if entry_section_characteristics & 0x20 == 0 || entry_section_characteristics & 0x2000_0000 == 0 {
    return Err("entrypoint section is not executable code".into());
  }
  Ok(Identity {
    file_size,
    timestamp: u32_at(bytes, nt_offset + 8)?,
    image_size,
    entry_rva,
    image_base,
    section_alignment,
    entry_section_rva,
    entry_section_size,
    entry_section_characteristics,
    machine
  })
}

fn u16_at(bytes: &[u8], offset: usize) -> Result<u16, String> {
  let end = offset.checked_add(2).ok_or("PE read overflow")?;
  let value = bytes.get(offset..end).ok_or("truncated PE header")?;
  Ok(u16::from_le_bytes([value[0], value[1]]))
}

fn u32_at(bytes: &[u8], offset: usize) -> Result<u32, String> {
  let end = offset.checked_add(4).ok_or("PE read overflow")?;
  let value = bytes.get(offset..end).ok_or("truncated PE header")?;
  Ok(u32::from_le_bytes(value.try_into().unwrap()))
}

fn u64_at(bytes: &[u8], offset: usize) -> Result<u64, String> {
  let end = offset.checked_add(8).ok_or("PE read overflow")?;
  let value = bytes.get(offset..end).ok_or("truncated PE header")?;
  Ok(u64::from_le_bytes(value.try_into().unwrap()))
}

#[cfg(test)]
mod tests {
  use super::*;

  fn fake_image() -> Vec<u8> {
    let mut image = vec![0u8; 20 * 1024];
    image[0..2].copy_from_slice(&DOS_MAGIC.to_le_bytes());
    image[0x3c..0x40].copy_from_slice(&(0x80u32).to_le_bytes());
    image[0x80..0x84].copy_from_slice(&PE_MAGIC.to_le_bytes());
    image[0x84..0x86].copy_from_slice(&AMD64.to_le_bytes());
    image[0x86..0x88].copy_from_slice(&1u16.to_le_bytes());
    image[0x94..0x96].copy_from_slice(&240u16.to_le_bytes());
    let optional = 0x98;
    image[optional..optional + 2].copy_from_slice(&OPTIONAL_MAGIC_PE32_PLUS.to_le_bytes());
    image[optional + 16..optional + 20].copy_from_slice(&0x1000u32.to_le_bytes());
    image[optional + 24..optional + 32].copy_from_slice(&0x1400_0000_0u64.to_le_bytes());
    image[optional + 32..optional + 36].copy_from_slice(&0x1000u32.to_le_bytes());
    image[optional + 56..optional + 60].copy_from_slice(&0x5000u32.to_le_bytes());
    image[optional + 60..optional + 64].copy_from_slice(&0x400u32.to_le_bytes());
    let section = optional + 240;
    image[section + 8..section + 12].copy_from_slice(&0x1000u32.to_le_bytes());
    image[section + 12..section + 16].copy_from_slice(&0x1000u32.to_le_bytes());
    image[section + 16..section + 20].copy_from_slice(&0x1000u32.to_le_bytes());
    image[section + 36..section + 40].copy_from_slice(&0x6000_0020u32.to_le_bytes());
    image
  }

  #[test]
  fn rejects_non_amd64_and_truncated_headers() {
    assert!(parse(&[0; 64], 64).is_err());
    let mut bytes = vec![0; 0x200];
    bytes[0..2].copy_from_slice(&DOS_MAGIC.to_le_bytes());
    bytes[0x3c..0x40].copy_from_slice(&(0x40u32).to_le_bytes());
    bytes[0x40..0x44].copy_from_slice(&PE_MAGIC.to_le_bytes());
    bytes[0x44..0x46].copy_from_slice(&0x14cu16.to_le_bytes());
    assert!(parse(&bytes, bytes.len() as u64).is_err());
  }

  #[test]
  fn staged_header_never_reads_past_declared_headers() {
    let image = fake_image();
    let mut reads = Vec::new();
    let header = staged_header(0, |address, size| {
      reads.push((address, size));
      if address.checked_add(size).is_none() || address + size > 0x400 {
        return Err("fake reader read past SizeOfHeaders".into());
      }
      Ok(image[address..address + size].to_vec())
    })
    .unwrap();
    assert_eq!(header.len(), 0x400);
    assert_eq!(parse(&header, image.len() as u64).unwrap().entry_rva, 0x1000);
    assert!(reads.iter().all(|(address, size)| address + size <= 0x400));
  }

  #[test]
  fn staged_header_rejects_bad_offset_and_optional_bounds_before_large_read() {
    let mut image = fake_image();
    image[0x3c..0x40].copy_from_slice(&0x1_0000u32.to_le_bytes());
    let result = staged_header(0, |address, size| Ok(image[address..address + size].to_vec()));
    assert!(result.is_err());

    let mut image = fake_image();
    image[0x94..0x96].copy_from_slice(&u16::MAX.to_le_bytes());
    let result = staged_header(0, |address, size| {
      assert!(size <= 64);
      Ok(image[address..address + size].to_vec())
    });
    assert!(result.is_err());
  }

  #[test]
  fn read_disk_parses_sparse_large_file_without_whole_file_read_or_cap() {
    let path = std::env::temp_dir().join(format!("andromeda-pe-header-{}.exe", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
      .create_new(true)
      .write(true)
      .open(&path)
      .unwrap();
    let image = fake_image();
    std::io::Write::write_all(&mut file, &image[..0x400]).unwrap();
    file.set_len(128 * 1024 * 1024).unwrap();
    drop(file);

    let identity = read_disk(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(identity.file_size, 128 * 1024 * 1024);
    assert_eq!(identity.entry_rva, 0x1000);
  }
}
