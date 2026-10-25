// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExcelSheet {
  pub __storage: [u8; 256]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: Base"]
  pub const BASE_OFFSET: usize = 0;
  #[doc = "source-name: Base"]
  pub unsafe fn base(
    &self
  ) -> crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_common_component_excel_excelsheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BASE_OFFSET).cast())
  }
  #[doc = "source-name: Base"]
  pub unsafe fn set_base(
    &mut self,
    value: crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_common_component_excel_excelsheet
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BASE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: CachedAllocatedRowCount"]
  pub const CACHED_ALLOCATED_ROW_COUNT_OFFSET: usize = 168;
  #[doc = "source-name: CachedAllocatedRowCount"]
  pub unsafe fn cached_allocated_row_count(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CACHED_ALLOCATED_ROW_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CachedAllocatedRowCount"]
  pub unsafe fn set_cached_allocated_row_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CACHED_ALLOCATED_ROW_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: ColumnCount"]
  pub const COLUMN_COUNT_OFFSET: usize = 212;
  #[doc = "source-name: ColumnCount"]
  pub unsafe fn column_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLUMN_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ColumnCount"]
  pub unsafe fn set_column_count(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLUMN_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: ColumnDefinitions"]
  pub const COLUMN_DEFINITIONS_OFFSET: usize = 56;
  #[doc = "source-name: ColumnDefinitions"]
  pub unsafe fn column_definitions(
    &self
  ) -> *mut crate::native::common::component::excel::excel_sheet_members::ColumnInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLUMN_DEFINITIONS_OFFSET).cast())
  }
  #[doc = "source-name: ColumnDefinitions"]
  pub unsafe fn set_column_definitions(
    &mut self,
    value: *mut crate::native::common::component::excel::excel_sheet_members::ColumnInfo
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLUMN_DEFINITIONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: DataOffset"]
  pub const DATA_OFFSET_OFFSET: usize = 64;
  #[doc = "source-name: DataOffset"]
  pub unsafe fn data_offset(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: DataOffset"]
  pub unsafe fn set_data_offset(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: ExcelPages"]
  pub const EXCEL_PAGES_OFFSET: usize = 112;
  #[doc = "source-name: ExcelPages"]
  pub unsafe fn excel_pages(
    &self
  ) -> crate::native::common::component::excel::excel_sheet_members::LinkedListContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_PAGES_OFFSET).cast())
  }
  #[doc = "source-name: ExcelPages"]
  pub unsafe fn set_excel_pages(
    &mut self,
    value: crate::native::common::component::excel::excel_sheet_members::LinkedListContainer
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXCEL_PAGES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: ExcelPagesLinked"]
  pub const EXCEL_PAGES_LINKED_OFFSET: usize = 221;
  #[doc = "source-name: ExcelPagesLinked"]
  pub unsafe fn excel_pages_linked(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_PAGES_LINKED_OFFSET).cast())
  }
  #[doc = "source-name: ExcelPagesLinked"]
  pub unsafe fn set_excel_pages_linked(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXCEL_PAGES_LINKED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: Language"]
  pub const LANGUAGE_OFFSET: usize = 24;
  #[doc = "source-name: Language"]
  pub unsafe fn language(&self) -> crate::native::common::component::excel::ExcelLanguage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LANGUAGE_OFFSET).cast())
  }
  #[doc = "source-name: Language"]
  pub unsafe fn set_language(&mut self, value: crate::native::common::component::excel::ExcelLanguage) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LANGUAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: RowCount"]
  pub const ROW_COUNT_OFFSET: usize = 48;
  #[doc = "source-name: RowCount"]
  pub unsafe fn row_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROW_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: RowCount"]
  pub unsafe fn set_row_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROW_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: RowLength"]
  pub const ROW_LENGTH_OFFSET: usize = 68;
  #[doc = "source-name: RowLength"]
  pub unsafe fn row_length(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROW_LENGTH_OFFSET).cast())
  }
  #[doc = "source-name: RowLength"]
  pub unsafe fn set_row_length(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROW_LENGTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: RowResolver"]
  pub const ROW_RESOLVER_OFFSET: usize = 176;
  #[doc = "source-name: RowResolver"]
  pub unsafe fn row_resolver(&self) -> *mut crate::native::component::excel::IExcelPageRowResolver {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROW_RESOLVER_OFFSET).cast())
  }
  #[doc = "source-name: RowResolver"]
  pub unsafe fn set_row_resolver(&mut self, value: *mut crate::native::component::excel::IExcelPageRowResolver) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROW_RESOLVER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: SheetIndex"]
  pub const SHEET_INDEX_OFFSET: usize = 218;
  #[doc = "source-name: SheetIndex"]
  pub unsafe fn sheet_index(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SheetIndex"]
  pub unsafe fn set_sheet_index(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: SheetName"]
  pub const SHEET_NAME_OFFSET: usize = 32;
  #[doc = "source-name: SheetName"]
  pub unsafe fn sheet_name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_NAME_OFFSET).cast())
  }
  #[doc = "source-name: SheetName"]
  pub unsafe fn set_sheet_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: SheetNameVar"]
  pub const SHEET_NAME_VAR_OFFSET: usize = 32;
  #[doc = "source-name: SheetNameVar"]
  pub unsafe fn sheet_name_var(&self) -> crate::native::common::component::excel::ExcelSheetNameVar {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_NAME_VAR_OFFSET).cast())
  }
  #[doc = "source-name: SheetNameVar"]
  pub unsafe fn set_sheet_name_var(&mut self, value: crate::native::common::component::excel::ExcelSheetNameVar) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHEET_NAME_VAR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: StartColumn"]
  pub const START_COLUMN_OFFSET: usize = 214;
  #[doc = "source-name: StartColumn"]
  pub unsafe fn start_column(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::START_COLUMN_OFFSET).cast())
  }
  #[doc = "source-name: StartColumn"]
  pub unsafe fn set_start_column(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::START_COLUMN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: Variant"]
  pub const VARIANT_OFFSET: usize = 208;
  #[doc = "source-name: Variant"]
  pub unsafe fn variant(&self) -> crate::native::common::component::excel::ExcelVariant {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VARIANT_OFFSET).cast())
  }
  #[doc = "source-name: Variant"]
  pub unsafe fn set_variant(&mut self, value: crate::native::common::component::excel::ExcelVariant) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VARIANT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: Version"]
  pub const VERSION_OFFSET: usize = 216;
  #[doc = "source-name: Version"]
  pub unsafe fn version(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VERSION_OFFSET).cast())
  }
  #[doc = "source-name: Version"]
  pub unsafe fn set_version(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VERSION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: WaiterCount"]
  pub const WAITER_COUNT_OFFSET: usize = 248;
  #[doc = "source-name: WaiterCount"]
  pub unsafe fn waiter_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WAITER_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: WaiterCount"]
  pub unsafe fn set_waiter_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WAITER_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheet {
  #[doc = "source-name: Waiters"]
  pub const WAITERS_OFFSET: usize = 224;
  #[doc = "source-name: Waiters"]
  pub unsafe fn waiters(&self) -> crate::native::common::component::excel::excel_sheet_members::WaiterContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WAITERS_OFFSET).cast())
  }
  #[doc = "source-name: Waiters"]
  pub unsafe fn set_waiters(
    &mut self,
    value: crate::native::common::component::excel::excel_sheet_members::WaiterContainer
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WAITERS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::excel::ExcelSheet {
  /// source-name: AddWaiter
  /// Generated native callable for AddWaiter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_waiter_c06a808c64<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c06a808c64c8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::component::excel::ExcelSheetWaiter
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, waiter) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::excel::ExcelSheet {
  /// source-name: GetAllocatedRowCount
  /// Generated native callable for GetAllocatedRowCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_allocated_row_count_e34373e3df<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e34373e3df49>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::excel::ExcelSheet {
  /// source-name: GetRowByDescriptor
  /// Generated native callable for GetRowByDescriptor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_row_by_descriptor_8d70b6c679<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    descriptor: *mut crate::native::component::excel::ExcelRowDescriptor,
    out_error_code: *mut u32
  ) -> Result<*mut crate::native::component::excel::IExcelRowWrapper, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8d70b6c67911>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::excel::ExcelRowDescriptor,
        *mut u32
      )
        -> *mut crate::native::component::excel::IExcelRowWrapper =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, descriptor, out_error_code) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::excel::ExcelSheet {
  /// source-name: GetRowById
  /// Generated native callable for GetRowById.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_row_by_id_52a0373ad6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    row_id: u32,
    out_error_code: *mut u32
  ) -> Result<*mut crate::native::component::excel::IExcelRowWrapper, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_52a0373ad661>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut u32
      )
        -> *mut crate::native::component::excel::IExcelRowWrapper =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, row_id, out_error_code) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::excel::ExcelSheet {
  /// source-name: GetRowByIndex
  /// Generated native callable for GetRowByIndex.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_row_by_index_02545cace1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    row_index: u32,
    descriptor: *mut crate::native::component::excel::ExcelRowDescriptor
  ) -> Result<*mut crate::native::component::excel::IExcelRowWrapper, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_02545cace1f5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::component::excel::ExcelRowDescriptor
      )
        -> *mut crate::native::component::excel::IExcelRowWrapper =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, row_index, descriptor) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::excel::ExcelSheet {
  /// source-name: GetSubRowByDescriptor
  /// Generated native callable for GetSubRowByDescriptor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_sub_row_by_descriptor_284be1415f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    descriptor: *mut crate::native::component::excel::ExcelRowDescriptor,
    out_error_code: *mut u32
  ) -> Result<*mut crate::native::component::excel::IExcelRowWrapper, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_284be1415f75>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::excel::ExcelRowDescriptor,
        *mut u32
      )
        -> *mut crate::native::component::excel::IExcelRowWrapper =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, descriptor, out_error_code) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::excel::ExcelSheet {
  /// source-name: RemoveWaiter
  /// Generated native callable for RemoveWaiter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn remove_waiter_cd5347871e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cd5347871e3e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::component::excel::ExcelSheetWaiter
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, waiter) });
    }
  }
}