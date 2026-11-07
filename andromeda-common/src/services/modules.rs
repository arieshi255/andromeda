//! Module open/close/revoke operations and loader-handle ownership.

use super::{
  ABI_MAJOR, ABI_MINOR, hash,
  pe::parse_image,
  state::{Inner, ModuleHandleGuard, ModuleLease, RetainedModuleHandle, Session}
};
use andromeda_abi::{
  AN_OK, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY, AN_STATUS_REVOKED,
  AN_STATUS_STALE, AnHeader, AnModuleV1, AnStatus
};
use std::{
  collections::HashMap,
  ffi::OsString,
  os::windows::ffi::OsStringExt,
  path::PathBuf,
  sync::{Arc, atomic::Ordering}
};
use windows::{
  Win32::{
    Foundation::HMODULE,
    System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleExW}
  },
  core::PCWSTR
};

const MAX_SESSION_MODULES: usize = 64;

pub(super) struct ImageInfo {
  pub(super) size: u64,
  pub(super) timestamp: u32,
  pub(super) machine: u32,
  pub(super) text: Option<super::pe::SectionRange>
}

pub(super) fn open_module(inner: &Arc<Inner>, session_id: u64, name: &str) -> Result<AnModuleV1, AnStatus> {
  {
    let state = inner.state.lock().map_err(|_| AN_STATUS_NOT_READY)?;
    if state.revoked.contains(&session_id) {
      return Err(AN_STATUS_REVOKED);
    }
    if state
      .sessions
      .get(&session_id)
      .map_or(false, |session| session.modules.len() >= MAX_SESSION_MODULES)
    {
      return Err(AN_STATUS_NOT_READY);
    }
  }

  let module = Arc::new(resolve_module(
    name,
    inner.next_generation.fetch_add(1, Ordering::Relaxed)
  )?);
  let info = module.info;
  let mut state = inner.state.lock().map_err(|_| AN_STATUS_NOT_READY)?;
  if state.revoked.contains(&session_id) {
    return Err(AN_STATUS_REVOKED);
  }
  let session = state.sessions.entry(session_id).or_insert_with(|| Session {
    modules: HashMap::new()
  });
  if session.modules.len() >= MAX_SESSION_MODULES {
    return Err(AN_STATUS_NOT_READY);
  }
  session.modules.insert((info.handle, info.generation), module);
  Ok(info)
}

pub(super) fn close_module(inner: &Arc<Inner>, session_id: u64, handle: u64, generation: u64) -> AnStatus {
  let lease = {
    let Ok(mut state) = inner.state.lock() else {
      return AN_STATUS_NOT_READY;
    };
    if state.revoked.contains(&session_id) {
      return AN_STATUS_REVOKED;
    }
    let Some(session) = state.sessions.get_mut(&session_id) else {
      return AN_STATUS_STALE;
    };
    let Some(lease) = session.modules.remove(&(handle, generation)) else {
      return AN_STATUS_STALE;
    };
    lease
  };
  drop(lease);
  AN_OK
}

pub(super) fn retain_module(
  inner: &Arc<Inner>,
  session_id: u64,
  handle: u64,
  generation: u64
) -> Result<RetainedModuleHandle, AnStatus> {
  let state = inner.state.lock().map_err(|_| AN_STATUS_NOT_READY)?;
  if state.revoked.contains(&session_id) {
    return Err(AN_STATUS_REVOKED);
  }
  let session = state.sessions.get(&session_id).ok_or(AN_STATUS_STALE)?;
  let lease = session.modules.get(&(handle, generation)).ok_or(AN_STATUS_STALE)?;
  Ok(RetainedModuleHandle {
    lease: Arc::clone(lease)
  })
}

pub(super) fn revoke_session(inner: &Arc<Inner>, session_id: u64) {
  let session = if let Ok(mut state) = inner.state.lock() {
    let session = state.sessions.remove(&session_id);
    state.revoked.insert(session_id);
    if let Some(gate) = state.session_gates.get(&session_id) {
      gate.close();
    }
    if let Some(admissions) = state.admissions.remove(&session_id) {
      for admission in admissions {
        admission.close();
      }
    }
    session
  } else {
    None
  };
  // Do not run ModuleLease::drop/FreeLibrary while holding the state lock.
  drop(session);
}

pub(super) fn resolve_module(name: &str, generation: u64) -> Result<ModuleLease, AnStatus> {
  if name.bytes().any(|byte| byte == 0) || name.contains(['/', '\\']) {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  let mut module = HMODULE::default();
  let mut wide_name = name.encode_utf16().chain(std::iter::once(0)).collect::<Vec<_>>();
  unsafe {
    let result = if name.is_empty() {
      // With flags zero and a null name Windows returns the current
      // executable, not the DLL containing this Rust helper.
      GetModuleHandleExW(0, PCWSTR::null(), &mut module)
    } else {
      GetModuleHandleExW(0, PCWSTR(wide_name.as_mut_ptr()), &mut module)
    };
    result.map_err(|_| AN_STATUS_NOT_FOUND)?;
  }
  let guard = ModuleHandleGuard(Some(module));
  let path = module_path(module).ok_or(AN_STATUS_NOT_FOUND)?;
  if !name.is_empty() && !module_name_matches(name, &path) {
    return Err(AN_STATUS_NOT_FOUND);
  }
  let image = parse_image(module).ok_or(AN_STATUS_FAULT)?;
  let (file_identity, sha256) = hash::inspect_file(&path).map_err(|_| AN_STATUS_FAULT)?;
  if file_identity != (image.machine, image.timestamp, image.size) {
    return Err(AN_STATUS_FAULT);
  }
  let module = guard.into_inner();
  Ok(ModuleLease {
    module,
    text: image.text,
    info: AnModuleV1 {
      header: AnHeader {
        struct_size: size_of::<AnModuleV1>() as u32,
        major: ABI_MAJOR,
        minor: ABI_MINOR
      },
      handle: module.0 as usize as u64,
      generation,
      base: module.0 as usize as u64,
      size: image.size,
      timestamp: image.timestamp,
      machine: image.machine,
      sha256
    },
    path
  })
}

pub(super) fn module_path(module: HMODULE) -> Option<PathBuf> {
  let mut path = vec![0u16; 512];
  loop {
    let length = unsafe { GetModuleFileNameW(Some(module), &mut path) } as usize;
    if length == 0 {
      return None;
    }
    if length < path.len() - 1 {
      path.truncate(length);
      return Some(PathBuf::from(OsString::from_wide(&path)));
    }
    if path.len() >= 32768 {
      return None;
    }
    path.resize(path.len() * 2, 0);
  }
}

fn module_name_matches(requested: &str, path: &PathBuf) -> bool {
  let requested = requested.rsplit(['\\', '/']).next().unwrap_or(requested);
  path
    .file_name()
    .and_then(|name| name.to_str())
    .map_or(false, |actual| actual.eq_ignore_ascii_case(requested))
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::services::CommonServices;
  use andromeda_abi::{AN_OK, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_REVOKED, AN_STATUS_STALE};
  use windows::Win32::System::LibraryLoader::GetModuleHandleW;

  #[test]
  fn current_module_lease_reads_scans_hashes_and_revokes() {
    let services = CommonServices::new();
    let module = services.open_module(41, "").expect("current module lease");
    assert_eq!(module.machine, crate::services::pe::AMD64_MACHINE);
    assert_eq!(module.base, unsafe {
      GetModuleHandleW(None).expect("main executable").0 as u64
    });
    let mut mz = [0u8; 2];
    let (status, count) = unsafe { services.read(module.base, mz.as_mut_ptr(), mz.len() as u64) };
    assert_eq!((status, count), (AN_OK, 2));
    assert_eq!(mz, [b'M', b'Z']);
    let matches = services
      .scan(41, module.handle, module.generation, 0, 4096, &[b'M', b'Z'], &[1, 1], 1)
      .expect("unique DOS signature");
    assert_eq!(matches, vec![module.base]);
    assert_eq!(
      services
        .scan(41, module.handle, module.generation, 0, 1, &[0; 256], &[1; 256], 1)
        .unwrap_err()
        .status,
      andromeda_abi::AN_STATUS_NOT_FOUND
    );
    assert_eq!(
      services
        .scan(41, module.handle, module.generation, 0, 1, &[b'M'], &[1], 0)
        .unwrap_err()
        .status,
      AN_STATUS_INVALID_ARGUMENT
    );
    assert_eq!(
      services
        .scan(41, module.handle, module.generation, 0, 1, &[b'M'], &[2], 1)
        .unwrap_err()
        .status,
      AN_STATUS_INVALID_ARGUMENT
    );
    assert_eq!(
      services
        .scan(41, module.handle, module.generation, u64::MAX, 1, &[b'M'], &[1], 1)
        .unwrap_err()
        .status,
      AN_STATUS_INVALID_ARGUMENT
    );
    let pinned = {
      let state = services.inner.state.lock().unwrap();
      state
        .sessions
        .get(&41)
        .unwrap()
        .modules
        .get(&(module.handle, module.generation))
        .unwrap()
        .clone()
    };
    assert_eq!(pinned.path, module_path(pinned.module).expect("retained module path"));
    assert_eq!(services.close_module(41, module.handle, module.generation), AN_OK);
    assert!(
      module_path(pinned.module).is_some(),
      "in-flight Arc keeps module loaded"
    );
    drop(pinned);
    assert_eq!(
      services.close_module(41, module.handle, module.generation),
      AN_STATUS_STALE
    );
    assert_eq!(
      services.close_module(42, module.handle, module.generation),
      AN_STATUS_STALE
    );
    services.revoke_session(41);
    assert_eq!(services.open_module(41, "").unwrap_err(), AN_STATUS_REVOKED);
  }
}
