use std::{
  fs::{File, OpenOptions},
  io::{Read, Seek, SeekFrom},
  os::windows::fs::OpenOptionsExt,
  path::Path
};

use windows::Win32::Security::Cryptography::{
  BCRYPT_ALG_HANDLE, BCRYPT_HASH_HANDLE, BCRYPT_SHA256_ALGORITHM, BCryptCloseAlgorithmProvider, BCryptCreateHash,
  BCryptDestroyHash, BCryptFinishHash, BCryptHashData, BCryptOpenAlgorithmProvider
};

const FILE_SHARE_READ: u32 = 0x0000_0001;
const MAX_MODULE_FILE_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_BOUNDED_HASH_BYTES: usize = 1024 * 1024;
const HASH_CHUNK_BYTES: usize = 64 * 1024;

struct Algorithm(BCRYPT_ALG_HANDLE);

impl Drop for Algorithm {
  fn drop(&mut self) {
    unsafe {
      let _ = BCryptCloseAlgorithmProvider(self.0, 0);
    }
  }
}

struct Hash(BCRYPT_HASH_HANDLE);

impl Drop for Hash {
  fn drop(&mut self) {
    unsafe {
      let _ = BCryptDestroyHash(self.0);
    }
  }
}

fn open_module_file(path: &Path) -> std::io::Result<File> {
  OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(path)
}

/// Inspects PE identity and hashes the same share-protected file handle.  The
/// one-gigabyte cap keeps a replaced or malformed path from becoming an
/// unbounded hashing operation.
pub fn inspect_file(path: &Path) -> std::io::Result<((u32, u32, u64), [u8; 32])> {
  let mut file = open_module_file(path)?;
  let length = file.metadata()?.len();
  ensure_bounded_length_value(length)?;
  let identity = read_pe_identity(&mut file, length)?;
  file.seek(SeekFrom::Start(0))?;
  let digest = sha256_reader(&mut file)?;
  Ok((identity, digest))
}

pub fn sha256_file(path: &Path) -> std::io::Result<[u8; 32]> {
  let mut file = open_module_file(path)?;
  ensure_bounded_length(&file)?;
  sha256_reader(&mut file)
}

/// Hashes caller-owned in-memory bytes without opening or reading a file.
///
/// This helper is intentionally bounded separately from the existing module
/// file hash cap.  It is a computation primitive only; callers remain
/// responsible for admission authorization and any decompression limits.
pub fn sha256_bounded_bytes(bytes: &[u8]) -> std::io::Result<[u8; 32]> {
  if bytes.len() > MAX_BOUNDED_HASH_BYTES {
    return Err(std::io::Error::other("in-memory hash exceeds bounded size"));
  }

  let mut algorithm = BCRYPT_ALG_HANDLE::default();
  let status =
    unsafe { BCryptOpenAlgorithmProvider(&mut algorithm, BCRYPT_SHA256_ALGORITHM, None, Default::default()) };
  if status.0 != 0 {
    return Err(std::io::Error::other("BCryptOpenAlgorithmProvider failed"));
  }
  let algorithm = Algorithm(algorithm);
  let mut hash = BCRYPT_HASH_HANDLE::default();
  let status = unsafe { BCryptCreateHash(algorithm.0, &mut hash, None, None, 0) };
  if status.0 != 0 {
    return Err(std::io::Error::other("BCryptCreateHash failed"));
  }
  let hash = Hash(hash);
  for chunk in bytes.chunks(HASH_CHUNK_BYTES) {
    let status = unsafe { BCryptHashData(hash.0, chunk, 0) };
    if status.0 != 0 {
      return Err(std::io::Error::other("BCryptHashData failed"));
    }
  }
  let mut output = [0u8; 32];
  let status = unsafe { BCryptFinishHash(hash.0, &mut output, 0) };
  if status.0 != 0 {
    return Err(std::io::Error::other("BCryptFinishHash failed"));
  }
  drop(hash);
  drop(algorithm);
  Ok(output)
}

pub fn pe_file_identity(path: &Path) -> std::io::Result<(u32, u32, u64)> {
  let mut file = open_module_file(path)?;
  let length = file.metadata()?.len();
  ensure_bounded_length_value(length)?;
  read_pe_identity(&mut file, length)
}

fn read_pe_identity(file: &mut File, length: u64) -> std::io::Result<(u32, u32, u64)> {
  ensure_bounded_length_value(length)?;
  if length < 64 {
    return Err(std::io::Error::other("truncated DOS header"));
  }
  file.seek(SeekFrom::Start(0))?;
  let mut dos = [0u8; 64];
  file.read_exact(&mut dos)?;
  if u16::from_le_bytes([dos[0], dos[1]]) != 0x5a4d {
    return Err(std::io::Error::other("invalid DOS header"));
  }
  let offset = i32::from_le_bytes([dos[0x3c], dos[0x3d], dos[0x3e], dos[0x3f]]);
  if offset < 0 || offset as u64 > length.saturating_sub(136) || offset as u64 > 1024 * 1024 {
    return Err(std::io::Error::other("invalid PE offset"));
  }
  file.seek(SeekFrom::Start(offset as u64))?;
  let mut nt = [0u8; 136];
  file.read_exact(&mut nt)?;
  if u32::from_le_bytes([nt[0], nt[1], nt[2], nt[3]]) != 0x0000_4550 || u16::from_le_bytes([nt[24], nt[25]]) != 0x20b {
    return Err(std::io::Error::other("invalid PE header"));
  }
  let machine = u16::from_le_bytes([nt[4], nt[5]]) as u32;
  let timestamp = u32::from_le_bytes([nt[8], nt[9], nt[10], nt[11]]);
  let size = u32::from_le_bytes([nt[24 + 56], nt[24 + 57], nt[24 + 58], nt[24 + 59]]) as u64;
  Ok((machine, timestamp, size))
}

fn ensure_bounded_length(file: &File) -> std::io::Result<()> {
  ensure_bounded_length_value(file.metadata()?.len())
}

fn ensure_bounded_length_value(length: u64) -> std::io::Result<()> {
  if length == 0 || length > MAX_MODULE_FILE_BYTES {
    return Err(std::io::Error::other("module file exceeds bounded inspection size"));
  }
  Ok(())
}

fn sha256_reader(file: &mut File) -> std::io::Result<[u8; 32]> {
  let mut algorithm = BCRYPT_ALG_HANDLE::default();
  let status =
    unsafe { BCryptOpenAlgorithmProvider(&mut algorithm, BCRYPT_SHA256_ALGORITHM, None, Default::default()) };
  if status.0 != 0 {
    return Err(std::io::Error::other("BCryptOpenAlgorithmProvider failed"));
  }
  let algorithm = Algorithm(algorithm);
  let mut hash = BCRYPT_HASH_HANDLE::default();
  let status = unsafe { BCryptCreateHash(algorithm.0, &mut hash, None, None, 0) };
  if status.0 != 0 {
    return Err(std::io::Error::other("BCryptCreateHash failed"));
  }
  let hash = Hash(hash);
  let mut buffer = [0u8; 64 * 1024];
  loop {
    let count = file.read(&mut buffer)?;
    if count == 0 {
      break;
    }
    let status = unsafe { BCryptHashData(hash.0, &buffer[..count], 0) };
    if status.0 != 0 {
      return Err(std::io::Error::other("BCryptHashData failed"));
    }
  }
  let mut output = [0u8; 32];
  let status = unsafe { BCryptFinishHash(hash.0, &mut output, 0) };
  if status.0 != 0 {
    return Err(std::io::Error::other("BCryptFinishHash failed"));
  }
  drop(hash);
  drop(algorithm);
  Ok(output)
}

#[cfg(test)]
mod tests {
  use super::{MAX_BOUNDED_HASH_BYTES, inspect_file, sha256_bounded_bytes, sha256_file};
  use std::{
    fs::{self, OpenOptions},
    io::Write,
    os::windows::fs::OpenOptionsExt,
    time::{SystemTime, UNIX_EPOCH}
  };

  #[test]
  fn sha256_matches_known_vector() {
    let path = std::env::temp_dir().join(format!(
      "andromeda-sha256-{}.bin",
      SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    fs::write(&path, b"abc").unwrap();
    let digest = sha256_file(&path).unwrap();
    let expected = [
      0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22, 0x23, 0xb0, 0x03, 0x61,
      0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00, 0x15, 0xad
    ];
    assert_eq!(digest, expected);
    let _ = fs::remove_file(path);
  }

  #[test]
  fn bounded_bytes_matches_known_vectors_and_detects_mutation() {
    let over_cap = vec![0u8; MAX_BOUNDED_HASH_BYTES + 1];
    assert!(sha256_bounded_bytes(&over_cap).is_err());

    let empty = sha256_bounded_bytes(b"").unwrap();
    assert_eq!(
      empty,
      [
        0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f, 0xb9, 0x24, 0x27, 0xae,
        0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b, 0x78, 0x52, 0xb8, 0x55
      ]
    );

    let abc = sha256_bounded_bytes(b"abc").unwrap();
    assert_eq!(
      abc,
      [
        0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22, 0x23, 0xb0, 0x03,
        0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00, 0x15, 0xad
      ]
    );

    assert_ne!(abc, sha256_bounded_bytes(b"abd").unwrap());
  }

  #[test]
  fn inspect_rejects_non_pe_without_reopening_path() {
    let path = std::env::temp_dir().join(format!(
      "andromeda-inspect-{}.bin",
      SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    fs::write(&path, b"not a PE").unwrap();
    assert!(inspect_file(&path).is_err());
    let _ = fs::remove_file(path);
  }

  #[test]
  fn inspect_reads_one_valid_pe_and_file_share_blocks_replacement() {
    let path = std::env::temp_dir().join(format!(
      "andromeda-pe-{}.bin",
      SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    let mut image = vec![0u8; 512];
    image[0] = b'M';
    image[1] = b'Z';
    image[0x3c..0x40].copy_from_slice(&0x80i32.to_le_bytes());
    image[0x80..0x84].copy_from_slice(&0x0000_4550u32.to_le_bytes());
    image[0x84..0x86].copy_from_slice(&0x8664u16.to_le_bytes());
    image[0x88..0x8c].copy_from_slice(&0x1234_5678u32.to_le_bytes());
    image[0x98..0x9a].copy_from_slice(&0x20bu16.to_le_bytes());
    image[0xD0..0xD4].copy_from_slice(&512u32.to_le_bytes());
    fs::write(&path, &image).unwrap();

    let (identity, digest) = inspect_file(&path).expect("single-handle PE inspection");
    assert_eq!(identity, (0x8664, 0x1234_5678, 512));
    assert_eq!(digest, sha256_file(&path).unwrap());

    let held = OpenOptions::new()
      .read(true)
      .share_mode(super::FILE_SHARE_READ)
      .open(&path)
      .unwrap();
    let renamed = path.with_extension("renamed");
    assert!(fs::rename(&path, &renamed).is_err());
    assert!(OpenOptions::new().write(true).open(&path).is_err());
    assert!(fs::remove_file(&path).is_err());
    drop(held);
    let mut replacement = OpenOptions::new().write(true).open(&path).unwrap();
    replacement.write_all(b"replacement").unwrap();
    drop(replacement);
    let _ = fs::remove_file(path);
    let _ = fs::remove_file(renamed);
  }
}
