use std::{fs, path::Path};

use windows::{
  Win32::{
    Foundation::HMODULE,
    System::LibraryLoader::{
      GetProcAddress, LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LoadLibraryExW
    }
  },
  core::{PCSTR, PCWSTR}
};

use super::model::*;

pub(super) unsafe fn load_module(path: &Path) -> Result<LoadedModule, ModuleLoadError> {
  use std::os::windows::ffi::OsStrExt;
  let wide = path.as_os_str().encode_wide().chain(Some(0)).collect::<Vec<_>>();
  // The canonical absolute path plus DLL-directory search flag keeps private
  // packaged dependencies beside this version without changing process-global
  // DLL search state.  Dependency declarations govern lifecycle order; they do
  // not rely on arbitrary plugin DllMain/linker side effects.
  let module: HMODULE = unsafe {
    LoadLibraryExW(
      PCWSTR(wide.as_ptr()),
      None,
      LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS
    )
  }
  .map_err(|error| ModuleLoadError {
    detail: error.to_string(),
    resident: false,
    incompatible: false
  })?;
  let Some(symbol) = (unsafe { GetProcAddress(module, PCSTR(b"andromeda_plugin_entry\0".as_ptr())) }) else {
    return Err(ModuleLoadError {
      detail: "andromeda_plugin_entry export not found".to_string(),
      resident: true,
      incompatible: true
    });
  };
  Ok(LoadedModule {
    _handle: module.0 as usize,
    entry: EntryAddress(symbol as usize)
  })
}

pub(super) fn validate_pe_amd64(path: &Path) -> Result<(), String> {
  let bytes = fs::read(path).map_err(|error| error.to_string())?;
  if bytes.len() < 0x40 || &bytes[0..2] != b"MZ" {
    return Err("not a PE image".to_string());
  }
  let pe_offset = read_u32(&bytes, 0x3c).ok_or_else(|| "truncated DOS header".to_string())? as usize;
  if read_u32(&bytes, pe_offset).ok_or_else(|| "truncated PE header".to_string())? != 0x0000_4550 {
    return Err("invalid PE signature".to_string());
  }
  let machine = read_u16(&bytes, pe_offset + 4).ok_or_else(|| "truncated COFF header".to_string())?;
  let optional_magic = read_u16(&bytes, pe_offset + 24).ok_or_else(|| "truncated optional header".to_string())?;
  if machine != PE_AMD64_MACHINE || optional_magic != PE32_PLUS_MAGIC {
    return Err("plugin must be Windows AMD64 PE32+".to_string());
  }
  Ok(())
}

pub(super) fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
  Some(u16::from_le_bytes([*bytes.get(offset)?, *bytes.get(offset + 1)?]))
}

pub(super) fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
  Some(u32::from_le_bytes([
    *bytes.get(offset)?,
    *bytes.get(offset + 1)?,
    *bytes.get(offset + 2)?,
    *bytes.get(offset + 3)?
  ]))
}
