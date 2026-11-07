//! Read-only, identity-at-open groundwork for a future archive reader.
//!
//! This module is deliberately unwired. It does not locate an installation, open a
//! production archive, or authorize a data/profile pairing. The handle is retained
//! through metadata capture and bounded reading so callers can compare the bytes
//! they admit with the object they opened.

use std::ffi::OsStr;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::FromRawHandle;
use std::path::Path;
use std::sync::Mutex;

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::{
  CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_READ,
  FILE_ID_INFO, FILE_SHARE_READ, FILE_STANDARD_INFO, FileAttributeTagInfo, FileIdInfo, FileStandardInfo,
  GetFileInformationByHandleEx, OPEN_EXISTING
};
use windows::core::PCWSTR;

#[derive(Debug)]
pub(crate) enum ArchiveIdentityError {
  InvalidPath,
  Open(windows::core::Error),
  Metadata(windows::core::Error),
  UnknownIdentity,
  ReparsePoint,
  Directory,
  DeletePending,
  HardLink,
  InvalidLength,
  SizeLimit,
  ContentChanged,
  Read(std::io::Error),
  RangeOverflow,
  RangeOutOfBounds,
  ShortRead,
  LockPoisoned
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ArchiveIdentity {
  pub(crate) volume_serial_number: u64,
  pub(crate) file_id: [u8; 16]
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct HandleMetadata {
  pub(crate) identity: ArchiveIdentity,
  pub(crate) attributes: u32,
  pub(crate) directory: bool,
  pub(crate) delete_pending: bool,
  pub(crate) number_of_links: u32,
  pub(crate) length: u64
}

impl ArchiveIdentity {
  fn is_known(self) -> bool {
    self.volume_serial_number != 0 && self.file_id != [0; 16]
  }

  pub(crate) fn same_object(self, other: Self) -> Result<bool, ArchiveIdentityError> {
    if !self.is_known() || !other.is_known() {
      return Err(ArchiveIdentityError::UnknownIdentity);
    }
    Ok(self == other)
  }
}

/// A leaf opened with read access and only `FILE_SHARE_READ`.
///
/// `FILE_ID_INFO` is an object identity, not a content generation. In particular,
/// a replacement operation may preserve an identifier on some file systems. The
/// identity and the bytes therefore remain separate admission inputs. The share
/// pin blocks ordinary later opens requesting write or delete access while this
/// handle remains live; it is not a general race-proof or ancestor-containment
/// guarantee.
pub(crate) struct ArchiveHandle {
  file: Mutex<File>,
  identity: ArchiveIdentity,
  length: u64
}

impl ArchiveHandle {
  pub(crate) fn open(path: &Path) -> Result<Self, ArchiveIdentityError> {
    let wide = wide_path(path)?;
    let handle = unsafe {
      CreateFileW(
        PCWSTR(wide.as_ptr()),
        FILE_GENERIC_READ.0,
        FILE_SHARE_READ,
        None,
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
        None
      )
    }
    .map_err(ArchiveIdentityError::Open)?;

    Self::from_owned_handle(handle)
  }

  pub(crate) fn from_owned_handle(handle: HANDLE) -> Result<Self, ArchiveIdentityError> {
    let metadata = match metadata_for_handle(handle) {
      Ok(metadata) => metadata,
      Err(error) => {
        unsafe {
          CloseHandle(handle).ok();
        }
        return Err(error);
      }
    };
    Self::from_owned_handle_with_metadata(handle, metadata)
  }

  #[cfg(any(test, feature = "host-test-seam"))]
  pub(crate) fn from_owned_handle_for_wine_fixture(handle: HANDLE) -> Result<Self, ArchiveIdentityError> {
    let metadata = match metadata_for_wine_fixture_handle(handle) {
      Ok(metadata) => metadata,
      Err(error) => {
        unsafe {
          CloseHandle(handle).ok();
        }
        return Err(error);
      }
    };
    Self::from_owned_handle_with_metadata(handle, metadata)
  }

  fn from_owned_handle_with_metadata(handle: HANDLE, metadata: HandleMetadata) -> Result<Self, ArchiveIdentityError> {
    if metadata.attributes & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
      unsafe {
        CloseHandle(handle).ok();
      }
      return Err(ArchiveIdentityError::ReparsePoint);
    }
    if metadata.directory {
      unsafe {
        CloseHandle(handle).ok();
      }
      return Err(ArchiveIdentityError::Directory);
    }
    if metadata.delete_pending {
      unsafe {
        CloseHandle(handle).ok();
      }
      return Err(ArchiveIdentityError::DeletePending);
    }
    if metadata.number_of_links != 1 {
      unsafe {
        CloseHandle(handle).ok();
      }
      return Err(ArchiveIdentityError::HardLink);
    }

    // Ownership transfers exactly once here. All reads borrow this File through
    // the mutex, so concurrent callers cannot seek or read through the same OS
    // file pointer at the same time.
    let file = unsafe { File::from_raw_handle(handle.0) };
    Ok(Self {
      file: Mutex::new(file),
      identity: metadata.identity,
      length: metadata.length
    })
  }

  pub(crate) fn identity(&self) -> ArchiveIdentity {
    self.identity
  }

  pub(crate) fn length(&self) -> u64 {
    self.length
  }

  pub(crate) fn read_bounded(&self, max_bytes: usize) -> Result<Vec<u8>, ArchiveIdentityError> {
    let length = usize::try_from(self.length).map_err(|_| ArchiveIdentityError::SizeLimit)?;
    if length > max_bytes {
      return Err(ArchiveIdentityError::SizeLimit);
    }

    let mut file = self.file.lock().map_err(|_| ArchiveIdentityError::LockPoisoned)?;
    file.seek(SeekFrom::Start(0)).map_err(ArchiveIdentityError::Read)?;
    let mut bytes = vec![0; length];
    file.read_exact(&mut bytes).map_err(ArchiveIdentityError::Read)?;

    // Do not allocate a byte beyond the caller's cap. A one-byte stack probe
    // detects growth after the length captured from this same live handle.
    let mut extra = [0; 1];
    if file.read(&mut extra).map_err(ArchiveIdentityError::Read)? != 0 {
      return Err(ArchiveIdentityError::ContentChanged);
    }
    Ok(bytes)
  }

  pub(crate) fn read_bounded_range(
    &self,
    offset: u64,
    length: usize,
    max_bytes: usize
  ) -> Result<Vec<u8>, ArchiveIdentityError> {
    if length > max_bytes {
      return Err(ArchiveIdentityError::SizeLimit);
    }
    let length_u64 = u64::try_from(length).map_err(|_| ArchiveIdentityError::RangeOverflow)?;
    let end = offset
      .checked_add(length_u64)
      .ok_or(ArchiveIdentityError::RangeOverflow)?;
    if end > self.length {
      return Err(ArchiveIdentityError::RangeOutOfBounds);
    }

    let mut file = self.file.lock().map_err(|_| ArchiveIdentityError::LockPoisoned)?;
    file.seek(SeekFrom::Start(offset)).map_err(ArchiveIdentityError::Read)?;
    let mut bytes = vec![0; length];
    match file.read_exact(&mut bytes) {
      Ok(()) => Ok(bytes),
      Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => Err(ArchiveIdentityError::ShortRead),
      Err(error) => Err(ArchiveIdentityError::Read(error))
    }
  }
}

pub(crate) fn metadata_for_handle(handle: HANDLE) -> Result<HandleMetadata, ArchiveIdentityError> {
  let metadata = query_metadata_for_handle(handle)?;
  if !metadata.identity.is_known() {
    return Err(ArchiveIdentityError::UnknownIdentity);
  }
  Ok(metadata)
}

#[cfg(any(test, feature = "host-test-seam"))]
pub(crate) fn metadata_for_wine_fixture_handle(handle: HANDLE) -> Result<HandleMetadata, ArchiveIdentityError> {
  let metadata = query_metadata_for_handle(handle)?;
  if metadata.identity.file_id == [0; 16] {
    return Err(ArchiveIdentityError::UnknownIdentity);
  }
  Ok(metadata)
}

fn query_metadata_for_handle(handle: HANDLE) -> Result<HandleMetadata, ArchiveIdentityError> {
  let mut attributes = windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_TAG_INFO::default();
  let mut standard = FILE_STANDARD_INFO::default();
  let mut id = FILE_ID_INFO::default();
  unsafe {
    GetFileInformationByHandleEx(
      handle,
      FileAttributeTagInfo,
      (&mut attributes as *mut windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_TAG_INFO).cast::<std::ffi::c_void>(),
      std::mem::size_of_val(&attributes) as u32
    )
    .and_then(|()| {
      GetFileInformationByHandleEx(
        handle,
        FileStandardInfo,
        (&mut standard as *mut FILE_STANDARD_INFO).cast::<std::ffi::c_void>(),
        std::mem::size_of_val(&standard) as u32
      )
    })
    .and_then(|()| {
      GetFileInformationByHandleEx(
        handle,
        FileIdInfo,
        (&mut id as *mut FILE_ID_INFO).cast::<std::ffi::c_void>(),
        std::mem::size_of_val(&id) as u32
      )
    })
  }
  .map_err(ArchiveIdentityError::Metadata)?;

  let identity = ArchiveIdentity {
    volume_serial_number: id.VolumeSerialNumber,
    file_id: id.FileId.Identifier
  };
  if standard.EndOfFile < 0 {
    return Err(ArchiveIdentityError::InvalidLength);
  }
  Ok(HandleMetadata {
    identity,
    attributes: attributes.FileAttributes,
    directory: standard.Directory,
    delete_pending: standard.DeletePending,
    number_of_links: standard.NumberOfLinks,
    length: standard.EndOfFile as u64
  })
}

fn wide_path(path: &Path) -> Result<Vec<u16>, ArchiveIdentityError> {
  let wide: Vec<u16> = OsStr::new(path).encode_wide().collect();
  if wide.contains(&0) {
    return Err(ArchiveIdentityError::InvalidPath);
  }
  let mut terminated = wide;
  terminated.push(0);
  Ok(terminated)
}
