// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ZoneSharedGroupManager {
  pub __storage: [u8; 1848]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneSharedGroupManager {
  #[doc = "source-name: ExcelSheetWaiter"]
  pub const EXCEL_SHEET_WAITER_OFFSET: usize = 0;
  #[doc = "source-name: ExcelSheetWaiter"]
  pub unsafe fn excel_sheet_waiter(&self) -> crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_SHEET_WAITER_OFFSET).cast())
  }
  #[doc = "source-name: ExcelSheetWaiter"]
  pub unsafe fn set_excel_sheet_waiter(&mut self, value: crate::native::common::component::excel::ExcelSheetWaiter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXCEL_SHEET_WAITER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneSharedGroupManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::zone_shared_group_manager_members::ZoneSharedGroupManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::zone_shared_group_manager_members::ZoneSharedGroupManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneSharedGroupManager {
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptorCount"]
  pub const BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTOR_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptorCount"]
  pub unsafe fn base_excel_sheet_waiter_row_descriptor_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTOR_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneSharedGroupManager {
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptors"]
  pub const BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTORS_OFFSET: usize = 32;
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptors"]
  pub unsafe fn base_excel_sheet_waiter_row_descriptors_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::excel_sheet_waiter_members::DescriptorRowWrapperEntry {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTORS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneSharedGroupManager {
  #[doc = "source-name: ExcelSheetWaiter.Rows"]
  pub const BASE_EXCEL_SHEET_WAITER_ROWS_OFFSET: usize = 40;
  #[doc = "source-name: ExcelSheetWaiter.Rows"]
  pub unsafe fn base_excel_sheet_waiter_rows_ptr(&self) -> *const *mut *mut crate::native::component::excel::ExcelRow {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROWS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneSharedGroupManager {
  #[doc = "source-name: ExcelSheetWaiter.SheetIndex"]
  pub const BASE_EXCEL_SHEET_WAITER_SHEET_INDEX_OFFSET: usize = 24;
  #[doc = "source-name: ExcelSheetWaiter.SheetIndex"]
  pub unsafe fn base_excel_sheet_waiter_sheet_index_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_SHEET_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneSharedGroupManager {
  #[doc = "source-name: ExcelSheetWaiter.UnkC"]
  pub const BASE_EXCEL_SHEET_WAITER_UNK_C_OFFSET: usize = 12;
  #[doc = "source-name: ExcelSheetWaiter.UnkC"]
  pub unsafe fn base_excel_sheet_waiter_unk_c_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_UNK_C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ZoneSharedGroupManager {
  #[doc = "source-name: ExcelSheetWaiter.VirtualTable"]
  pub const BASE_EXCEL_SHEET_WAITER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ExcelSheetWaiter.VirtualTable"]
  pub unsafe fn base_excel_sheet_waiter_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::excel_sheet_waiter_members::ExcelSheetWaiterVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ZoneSharedGroupManager {
  /// source-name: Refresh
  /// Generated native callable for Refresh.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn refresh_05549d8d18<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_05549d8d1897>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}