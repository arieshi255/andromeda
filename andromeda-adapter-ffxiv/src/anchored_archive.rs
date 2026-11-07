//! Fixture-only anchored directory handles for a future World slice reader.
//!
//! The initial root path is resolved once by `CreateFileW`; descendants are opened
//! only by `NtCreateFile` with a retained parent handle and one validated component.
//! This is not production wiring, does not prove that the initial path resolution is
//! race-free, and makes no ancestor-containment or native-Windows claim.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::Wdk::Foundation::OBJECT_ATTRIBUTES;
use windows::Wdk::Storage::FileSystem::{
  FILE_DIRECTORY_FILE, FILE_NON_DIRECTORY_FILE, FILE_OPEN, FILE_OPEN_REPARSE_POINT, FILE_SYNCHRONOUS_IO_NONALERT,
  NtCreateFile
};
use windows::Win32::Foundation::{
  CloseHandle, HANDLE, OBJ_CASE_INSENSITIVE, OBJ_DONT_REPARSE, STATUS_SUCCESS, UNICODE_STRING
};
use windows::Win32::Storage::FileSystem::{
  CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_BACKUP_SEMANTICS, FILE_GENERIC_READ, FILE_READ_ATTRIBUTES,
  FILE_SHARE_READ, FILE_TRAVERSE, OPEN_EXISTING, SYNCHRONIZE
};
#[cfg(test)]
use windows::Win32::Storage::FileSystem::{FILE_SHARE_DELETE, FILE_SHARE_WRITE};
use windows::Win32::System::IO::IO_STATUS_BLOCK;
use windows::core::{PCWSTR, PWSTR};

#[cfg(any(test, feature = "host-test-seam"))]
use crate::archive_identity::metadata_for_wine_fixture_handle;
use crate::archive_identity::{
  ArchiveHandle, ArchiveIdentity, ArchiveIdentityError, HandleMetadata, metadata_for_handle
};

const MAX_COMPONENT_UTF16: usize = 255;

#[derive(Debug)]
pub(crate) enum AnchoredArchiveError {
  InvalidRootPath,
  InvalidComponent,
  ComponentTooLong,
  RootOpen(windows::core::Error),
  NtOpen(i32),
  Metadata(ArchiveIdentityError),
  WrongKind,
  ReparsePoint,
  DeletePending,
  HardLink
}

struct OwnedHandle(HANDLE);

impl OwnedHandle {
  fn new(handle: HANDLE) -> Self {
    Self(handle)
  }

  fn raw(&self) -> HANDLE {
    self.0
  }
}

impl Drop for OwnedHandle {
  fn drop(&mut self) {
    unsafe {
      CloseHandle(self.0).ok();
    }
  }
}

pub(crate) struct AnchoredArchive {
  root: OwnedHandle,
  identity: ArchiveIdentity
}

pub(crate) struct AnchoredDirectory {
  handle: OwnedHandle,
  identity: ArchiveIdentity
}

impl AnchoredArchive {
  pub(crate) fn open_root(path: &Path) -> Result<Self, AnchoredArchiveError> {
    Self::open_root_with_share(path, FILE_SHARE_READ)
  }

  #[cfg(test)]
  pub(crate) fn open_root_for_fixture_swap(path: &Path) -> Result<Self, AnchoredArchiveError> {
    // This permissive mode exists only to demonstrate retained-parent behavior
    // while a fixture swaps the path. It is not a production fallback.
    Self::open_root_with_share(path, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
  }

  #[cfg(any(test, feature = "host-test-seam"))]
  pub(crate) fn open_root_for_wine_fixture(path: &Path) -> Result<Self, AnchoredArchiveError> {
    Self::open_root_with_metadata(path, FILE_SHARE_READ, metadata_for_wine_fixture_handle)
  }

  fn open_root_with_share(
    path: &Path,
    share: windows::Win32::Storage::FileSystem::FILE_SHARE_MODE
  ) -> Result<Self, AnchoredArchiveError> {
    Self::open_root_with_metadata(path, share, metadata_for_handle)
  }

  fn open_root_with_metadata(
    path: &Path,
    share: windows::Win32::Storage::FileSystem::FILE_SHARE_MODE,
    metadata_for: fn(HANDLE) -> Result<HandleMetadata, ArchiveIdentityError>
  ) -> Result<Self, AnchoredArchiveError> {
    let wide = wide_path(path)?;
    // Deliberately omit FILE_FLAG_OPEN_REPARSE_POINT: this one initial open may
    // follow a legitimate root alias. The resulting target identity is retained.
    let handle = unsafe {
      CreateFileW(
        PCWSTR(wide.as_ptr()),
        (FILE_READ_ATTRIBUTES | FILE_TRAVERSE | SYNCHRONIZE).0,
        share,
        None,
        OPEN_EXISTING,
        FILE_FLAG_BACKUP_SEMANTICS | FILE_ATTRIBUTE_NORMAL,
        None
      )
    }
    .map_err(AnchoredArchiveError::RootOpen)?;
    let owned = OwnedHandle::new(handle);
    let metadata = metadata_for(owned.raw()).map_err(AnchoredArchiveError::Metadata)?;
    if !metadata.directory {
      return Err(AnchoredArchiveError::WrongKind);
    }
    if metadata.attributes & windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
      return Err(AnchoredArchiveError::ReparsePoint);
    }
    if metadata.delete_pending {
      return Err(AnchoredArchiveError::DeletePending);
    }
    if metadata.number_of_links != 1 {
      return Err(AnchoredArchiveError::HardLink);
    }
    Ok(Self {
      root: owned,
      identity: metadata.identity
    })
  }

  pub(crate) fn identity(&self) -> ArchiveIdentity {
    self.identity
  }

  pub(crate) fn open_directory(&self, component: &str) -> Result<AnchoredDirectory, AnchoredArchiveError> {
    AnchoredDirectory::open_relative(self.root.raw(), component)
  }

  /// Open one direct child while retaining the root as the ancestry anchor.
  /// This is used for the installation marker; callers must pass the same
  /// `AnchoredArchive` on to the SqPack resource rather than reopening the
  /// game root by path.
  pub(crate) fn open_file(&self, component: &str) -> Result<ArchiveHandle, AnchoredArchiveError> {
    let handle = open_relative_handle(self.root.raw(), component, false)?;
    ArchiveHandle::from_owned_handle(handle).map_err(AnchoredArchiveError::Metadata)
  }

  #[cfg(any(test, feature = "host-test-seam"))]
  pub(crate) fn open_directory_for_wine_fixture(
    &self,
    component: &str
  ) -> Result<AnchoredDirectory, AnchoredArchiveError> {
    AnchoredDirectory::open_relative_for_wine_fixture(self.root.raw(), component)
  }

  #[cfg(any(test, feature = "host-test-seam"))]
  pub(crate) fn open_file_for_wine_fixture(&self, component: &str) -> Result<ArchiveHandle, AnchoredArchiveError> {
    let handle = open_relative_handle(self.root.raw(), component, false)?;
    ArchiveHandle::from_owned_handle_for_wine_fixture(handle).map_err(AnchoredArchiveError::Metadata)
  }
}

impl AnchoredDirectory {
  pub(crate) fn identity(&self) -> ArchiveIdentity {
    self.identity
  }

  pub(crate) fn open_directory(&self, component: &str) -> Result<Self, AnchoredArchiveError> {
    Self::open_relative(self.handle.raw(), component)
  }

  #[cfg(any(test, feature = "host-test-seam"))]
  pub(crate) fn open_directory_for_wine_fixture(&self, component: &str) -> Result<Self, AnchoredArchiveError> {
    Self::open_relative_for_wine_fixture(self.handle.raw(), component)
  }

  pub(crate) fn open_leaf(&self, component: &str) -> Result<ArchiveHandle, AnchoredArchiveError> {
    let handle = open_relative_handle(self.handle.raw(), component, false)?;
    ArchiveHandle::from_owned_handle(handle).map_err(AnchoredArchiveError::Metadata)
  }

  #[cfg(any(test, feature = "host-test-seam"))]
  pub(crate) fn open_leaf_for_wine_fixture(&self, component: &str) -> Result<ArchiveHandle, AnchoredArchiveError> {
    let handle = open_relative_handle(self.handle.raw(), component, false)?;
    ArchiveHandle::from_owned_handle_for_wine_fixture(handle).map_err(AnchoredArchiveError::Metadata)
  }

  fn open_relative(parent: HANDLE, component: &str) -> Result<Self, AnchoredArchiveError> {
    Self::open_relative_with_metadata(parent, component, metadata_for_handle)
  }

  #[cfg(any(test, feature = "host-test-seam"))]
  fn open_relative_for_wine_fixture(parent: HANDLE, component: &str) -> Result<Self, AnchoredArchiveError> {
    Self::open_relative_with_metadata(parent, component, metadata_for_wine_fixture_handle)
  }

  fn open_relative_with_metadata(
    parent: HANDLE,
    component: &str,
    metadata_for: fn(HANDLE) -> Result<HandleMetadata, ArchiveIdentityError>
  ) -> Result<Self, AnchoredArchiveError> {
    let handle = open_relative_handle(parent, component, true)?;
    let owned = OwnedHandle::new(handle);
    let metadata = metadata_for(owned.raw()).map_err(AnchoredArchiveError::Metadata)?;
    if !metadata.directory {
      return Err(AnchoredArchiveError::WrongKind);
    }
    if metadata.attributes & windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
      return Err(AnchoredArchiveError::ReparsePoint);
    }
    if metadata.delete_pending {
      return Err(AnchoredArchiveError::DeletePending);
    }
    if metadata.number_of_links != 1 {
      return Err(AnchoredArchiveError::HardLink);
    }
    Ok(Self {
      identity: metadata.identity,
      handle: owned
    })
  }
}

fn open_relative_handle(parent: HANDLE, component: &str, directory: bool) -> Result<HANDLE, AnchoredArchiveError> {
  let mut name_storage = validated_component(component)?;
  let name = UNICODE_STRING {
    Length: (name_storage.len() * 2) as u16,
    MaximumLength: (name_storage.len() * 2) as u16,
    Buffer: PWSTR(name_storage.as_mut_ptr())
  };
  let attributes = OBJ_CASE_INSENSITIVE | OBJ_DONT_REPARSE;
  let object_attributes = OBJECT_ATTRIBUTES {
    Length: std::mem::size_of::<OBJECT_ATTRIBUTES>() as u32,
    RootDirectory: parent,
    ObjectName: &name,
    Attributes: attributes,
    SecurityDescriptor: std::ptr::null(),
    SecurityQualityOfService: std::ptr::null()
  };
  let desired = if directory {
    FILE_READ_ATTRIBUTES | FILE_TRAVERSE | SYNCHRONIZE
  } else {
    FILE_GENERIC_READ
  };
  let options = if directory { FILE_DIRECTORY_FILE } else { FILE_NON_DIRECTORY_FILE } |
    FILE_OPEN_REPARSE_POINT |
    FILE_SYNCHRONOUS_IO_NONALERT;
  let mut handle = HANDLE::default();
  let mut io_status = IO_STATUS_BLOCK::default();
  let status = unsafe {
    NtCreateFile(
      &mut handle,
      desired,
      &object_attributes,
      &mut io_status,
      None,
      FILE_ATTRIBUTE_NORMAL,
      FILE_SHARE_READ,
      FILE_OPEN,
      options,
      None,
      0
    )
  };
  if status != STATUS_SUCCESS {
    return Err(AnchoredArchiveError::NtOpen(status.0));
  }
  Ok(handle)
}

fn validated_component(component: &str) -> Result<Vec<u16>, AnchoredArchiveError> {
  if component.is_empty() || component == "." || component == ".." {
    return Err(AnchoredArchiveError::InvalidComponent);
  }
  let encoded: Vec<u16> = component.encode_utf16().collect();
  if encoded.len() > MAX_COMPONENT_UTF16 {
    return Err(AnchoredArchiveError::ComponentTooLong);
  }
  if component.contains('\0') || component.contains('/') || component.contains('\\') {
    return Err(AnchoredArchiveError::InvalidComponent);
  }
  Ok(encoded)
}

fn wide_path(path: &Path) -> Result<Vec<u16>, AnchoredArchiveError> {
  let wide: Vec<u16> = OsStr::new(path).encode_wide().collect();
  if wide.contains(&0) {
    return Err(AnchoredArchiveError::InvalidRootPath);
  }
  let mut terminated = wide;
  terminated.push(0);
  Ok(terminated)
}
