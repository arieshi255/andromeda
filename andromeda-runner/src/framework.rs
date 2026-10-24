use std::ffi::{CString, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use andromeda_common::config::{StartupConfig, startup_config::StartupStr};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{PCSTR, PCWSTR};

type InjectEntrypoint = unsafe extern "system" fn(StartupConfig) -> bool;

pub struct Framework {
  payload: HMODULE,
  d3d11: HMODULE,
  pub path: PathBuf
}

#[derive(Debug)]
pub struct FrameworkError(pub String);

impl std::fmt::Display for FrameworkError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(&self.0)
  }
}

impl std::error::Error for FrameworkError {}

pub fn default_payload_path() -> Result<PathBuf, FrameworkError> {
  let executable =
    std::env::current_exe().map_err(|error| FrameworkError(format!("cannot locate runner executable: {error}")))?;
  let directory = executable
    .parent()
    .ok_or_else(|| FrameworkError(String::from("runner executable has no parent directory")))?;
  Ok(directory.join("andromeda.dll"))
}

pub fn load(path: &Path) -> Result<Framework, FrameworkError> {
  let full_path = absolute_path(path)?;
  let d3d11 = load_library(OsStr::new("d3d11.dll"))
    .map_err(|error| FrameworkError(format!("failed to load system d3d11.dll before payload: {error}")))?;
  let payload = load_library(full_path.as_os_str())
    .map_err(|error| FrameworkError(format!("failed to load framework {}: {error}", full_path.display())))?;
  let export_name = CString::new("inject_andromeda_entrypoint").unwrap();
  let export = unsafe { GetProcAddress(payload, PCSTR(export_name.as_ptr() as *const u8)) }.ok_or_else(|| {
    FrameworkError(format!(
      "framework {} has no inject_andromeda_entrypoint export",
      full_path.display()
    ))
  })?;
  let entrypoint: InjectEntrypoint = unsafe { std::mem::transmute(export) };
  let process_name = std::env::current_exe()
    .ok()
    .and_then(|executable| executable.file_name().map(|name| name.to_string_lossy().into_owned()))
    .unwrap_or_default();
  let version = String::new();
  let config = StartupConfig {
    process_name: StartupStr {
      ptr: process_name.as_bytes().as_ptr(),
      len: process_name.len()
    },
    version: StartupStr {
      ptr: version.as_bytes().as_ptr(),
      len: version.len()
    }
  };

  let initialized = unsafe { entrypoint(config) };
  if !initialized {
    return Err(FrameworkError(format!(
      "framework {} entrypoint returned false",
      full_path.display()
    )));
  }

  Ok(Framework {
    payload,
    d3d11,
    path: full_path
  })
}

fn absolute_path(path: &Path) -> Result<PathBuf, FrameworkError> {
  if path.is_absolute() {
    Ok(path.to_path_buf())
  } else {
    std::env::current_dir()
      .map(|directory| directory.join(path))
      .map_err(|error| FrameworkError(format!("cannot resolve framework path: {error}")))
  }
}

fn load_library(path: &OsStr) -> Result<HMODULE, String> {
  let wide: Vec<u16> = path.encode_wide().chain(std::iter::once(0)).collect();
  unsafe {
    LoadLibraryW(PCWSTR::from_raw(wide.as_ptr()))
      .map_err(|error| format!("LoadLibraryW failed for {}: {error}", path.to_string_lossy()))
  }
}

#[cfg(test)]
mod tests {
  use super::absolute_path;
  use std::path::PathBuf;

  #[test]
  fn relative_payload_paths_become_absolute_from_current_directory() {
    let path = absolute_path(&PathBuf::from("payload/测试.dll")).unwrap();
    assert!(path.is_absolute());
    assert!(path.ends_with("payload/测试.dll"));
  }
}
