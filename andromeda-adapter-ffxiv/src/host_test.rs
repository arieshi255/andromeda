//! Explicit host-test seam for the real copied-data provider. This constructor
//! uses the existing Wine fixture admission, never the production factory.
use std::{ffi::c_void, path::Path, ptr, sync::Arc};

use andromeda_abi::{AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AnStatus, AnStr};
use andromeda_common::adapters::{InterfacePublication, SessionAccess, SharedOptionalSessionAttachment};
use andromeda_ffxiv_api::data_abi::{AN_FFXIV_NO_SUBROW, AnFfxivDataV1, AnFfxivFieldValueV1};

use crate::{sheet_admission::SheetDataLocal, sheet_data_provider::SheetDataProvider};

pub struct InstalledDataFixture {
  data: Arc<SheetDataLocal>,
  provider: Arc<SheetDataProvider>
}

impl InstalledDataFixture {
  pub fn from_env(access: Arc<dyn SessionAccess>, generation: u64) -> Result<Self, String> {
    let root = std::env::var_os("ANDROMEDA_FFXIV_SHEET_ROOT").ok_or("approved sheet fixture root missing")?;
    let data = Arc::new(
      crate::sheet_admission::admit_for_wine_fixture(Path::new(&root), generation)
        .map_err(|error| format!("sheet fixture admission: {error:?}"))?
    );
    let provider = SheetDataProvider::new(data.clone(), access);
    Ok(Self { data, provider })
  }

  pub fn publication(&self) -> InterfacePublication {
    self.provider.interface_publication()
  }

  pub fn attachment(&self) -> SharedOptionalSessionAttachment {
    self.provider.clone()
  }

  pub fn generation(&self) -> u64 {
    self.data.identity().runtime_generation
  }

  pub fn retire_marker(&self) {
    // The override is in memory; the installed marker and archives stay read-only.
    self.data.set_marker_observation_for_test("retired-fixture-generation");
  }

  pub fn deactivate(&self) {
    self.provider.deactivate();
  }

  /// Exercise the cached C callback, including its sizing contract and real row.
  /// # Safety
  /// `table` must be the table returned for this fixture's publication, and
  /// `context` must be a live host context (or its retained revoked tombstone).
  pub unsafe fn world_name(
    &self,
    table: *const c_void,
    context: *mut c_void,
    generation: u64
  ) -> Result<String, AnStatus> {
    let table = unsafe { &*table.cast::<AnFfxivDataV1>() };
    let call = table.row_values.ok_or(AN_STATUS_FAULT)?;
    let sheet = AnStr {
      ptr: b"World".as_ptr(),
      len: 5
    };
    let mut count = u32::MAX;
    let mut required = u64::MAX;
    let status = unsafe {
      call(
        context,
        generation,
        sheet,
        0,
        21,
        AN_FFXIV_NO_SUBROW,
        ptr::null_mut(),
        0,
        ptr::null_mut(),
        0,
        &mut count,
        &mut required
      )
    };
    if status != AN_STATUS_BUFFER_TOO_SMALL {
      // Admission failures must not touch plugin-owned output counters.
      assert_eq!((count, required), (u32::MAX, u64::MAX));
      return Err(status);
    }
    assert!(count > 0 && count <= 4096 && required <= 1024 * 1024);
    let mut values = vec![AnFfxivFieldValueV1::default(); count as usize];
    let mut bytes = vec![0; required as usize];
    let status = unsafe {
      call(
        context,
        generation,
        sheet,
        0,
        21,
        AN_FFXIV_NO_SUBROW,
        values.as_mut_ptr(),
        count,
        bytes.as_mut_ptr(),
        required,
        &mut count,
        &mut required
      )
    };
    if status != AN_OK {
      return Err(status);
    }
    let name = values.iter().find(|field| field.ordinal == 1).ok_or(AN_STATUS_FAULT)?;
    let start = usize::try_from(name.bytes_offset).map_err(|_| AN_STATUS_FAULT)?;
    let length = usize::try_from(name.bytes_len).map_err(|_| AN_STATUS_FAULT)?;
    let end = start.checked_add(length).ok_or(AN_STATUS_FAULT)?;
    let text = bytes.get(start..end).ok_or(AN_STATUS_FAULT)?;
    String::from_utf8(text.to_vec()).map_err(|_| AN_STATUS_FAULT)
  }
}
