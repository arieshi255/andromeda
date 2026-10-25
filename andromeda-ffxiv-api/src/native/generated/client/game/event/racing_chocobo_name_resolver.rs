// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RacingChocoboNameResolver {
  pub __storage: [u8; 184]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
  #[doc = "source-name: Callback"]
  pub const CALLBACK_OFFSET: usize = 160;
  #[doc = "source-name: Callback"]
  pub unsafe fn callback(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_OFFSET).cast())
  }
  #[doc = "source-name: Callback"]
  pub unsafe fn set_callback(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CALLBACK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
  #[doc = "source-name: CallbackArg"]
  pub const CALLBACK_ARG_OFFSET: usize = 176;
  #[doc = "source-name: CallbackArg"]
  pub unsafe fn callback_arg(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_ARG_OFFSET).cast())
  }
  #[doc = "source-name: CallbackArg"]
  pub unsafe fn set_callback_arg(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CALLBACK_ARG_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
  #[doc = "source-name: CallbackThisArg"]
  pub const CALLBACK_THIS_ARG_OFFSET: usize = 168;
  #[doc = "source-name: CallbackThisArg"]
  pub unsafe fn callback_this_arg(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_THIS_ARG_OFFSET).cast())
  }
  #[doc = "source-name: CallbackThisArg"]
  pub unsafe fn set_callback_this_arg(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CALLBACK_THIS_ARG_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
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
impl RacingChocoboNameResolver {
  #[doc = "source-name: FirstNameId"]
  pub const FIRST_NAME_ID_OFFSET: usize = 90;
  #[doc = "source-name: FirstNameId"]
  pub unsafe fn first_name_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FIRST_NAME_ID_OFFSET).cast())
  }
  #[doc = "source-name: FirstNameId"]
  pub unsafe fn set_first_name_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FIRST_NAME_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
  #[doc = "source-name: HasComposedName"]
  pub const HAS_COMPOSED_NAME_OFFSET: usize = 88;
  #[doc = "source-name: HasComposedName"]
  pub unsafe fn has_composed_name(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAS_COMPOSED_NAME_OFFSET).cast())
  }
  #[doc = "source-name: HasComposedName"]
  pub unsafe fn set_has_composed_name(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HAS_COMPOSED_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
  #[doc = "source-name: LastNameId"]
  pub const LAST_NAME_ID_OFFSET: usize = 92;
  #[doc = "source-name: LastNameId"]
  pub unsafe fn last_name_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_NAME_ID_OFFSET).cast())
  }
  #[doc = "source-name: LastNameId"]
  pub unsafe fn set_last_name_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LAST_NAME_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
  #[doc = "source-name: Sheet"]
  pub const SHEET_OFFSET: usize = 72;
  #[doc = "source-name: Sheet"]
  pub unsafe fn sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_OFFSET).cast())
  }
  #[doc = "source-name: Sheet"]
  pub unsafe fn set_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
  #[doc = "source-name: Unk30"]
  pub const UNK30_OFFSET: usize = 48;
  #[doc = "source-name: Unk30"]
  pub unsafe fn unk30(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK30_OFFSET).cast())
  }
  #[doc = "source-name: Unk30"]
  pub unsafe fn set_unk30(&mut self, value: isize) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK30_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::event::racing_chocobo_name_resolver_members::RacingChocoboNameResolverVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::racing_chocobo_name_resolver_members::RacingChocoboNameResolverVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
  #[doc = "source-name: WaiterCallback"]
  pub const WAITER_CALLBACK_OFFSET: usize = 64;
  #[doc = "source-name: WaiterCallback"]
  pub unsafe fn waiter_callback(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WAITER_CALLBACK_OFFSET).cast())
  }
  #[doc = "source-name: WaiterCallback"]
  pub unsafe fn set_waiter_callback(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WAITER_CALLBACK_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
  #[doc = "source-name: WaiterCallbackCalled"]
  pub const WAITER_CALLBACK_CALLED_OFFSET: usize = 80;
  #[doc = "source-name: WaiterCallbackCalled"]
  pub unsafe fn waiter_callback_called(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WAITER_CALLBACK_CALLED_OFFSET).cast())
  }
  #[doc = "source-name: WaiterCallbackCalled"]
  pub unsafe fn set_waiter_callback_called(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WAITER_CALLBACK_CALLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
  #[doc = "source-name: WaiterCallbackThisArg"]
  pub const WAITER_CALLBACK_THIS_ARG_OFFSET: usize = 56;
  #[doc = "source-name: WaiterCallbackThisArg"]
  pub unsafe fn waiter_callback_this_arg(&self) -> *mut crate::native::client::game::event::RacingChocoboNameResolver {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WAITER_CALLBACK_THIS_ARG_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WaiterCallbackThisArg"]
  pub unsafe fn set_waiter_callback_this_arg(
    &mut self,
    value: *mut crate::native::client::game::event::RacingChocoboNameResolver
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WAITER_CALLBACK_THIS_ARG_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
  #[doc = "source-name: _fullName"]
  pub const _FULL_NAME_OFFSET: usize = 94;
  #[doc = "source-name: _fullName"]
  pub unsafe fn _full_name(&self) -> [u8; 64] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FULL_NAME_OFFSET).cast())
  }
  #[doc = "source-name: _fullName"]
  pub unsafe fn set__full_name(&mut self, value: [u8; 64]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FULL_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RacingChocoboNameResolver {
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
impl RacingChocoboNameResolver {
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
impl RacingChocoboNameResolver {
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
impl RacingChocoboNameResolver {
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
impl RacingChocoboNameResolver {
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
impl RacingChocoboNameResolver {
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
impl RacingChocoboNameResolver {
  pub const CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(void),None:pointer(void))->void";
  pub const CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::RacingChocoboNameResolver {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_fef865740e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::event::RacingChocoboNameResolver, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fef865740e0d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::game::event::RacingChocoboNameResolver = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::RacingChocoboNameResolver {
  /// source-name: Resolve
  /// Generated native callable for Resolve.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn resolve_065f21cf3e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    first_name_id: u16,
    last_name_id: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_065f21cf3e2d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, u16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, first_name_id, last_name_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::RacingChocoboNameResolver {
  /// source-name: SetCallback
  /// Generated native callable for SetCallback.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  /// Function-pointer values are nullable Win64 callbacks; callback code, state, userdata, and backing modules must remain valid for every later native use, including uses after registration returns.
  /// The caller must explicitly unregister and quiesce native retention before releasing callback resources; no automatic lifetime or unwind guarantee is provided.
  pub unsafe fn set_callback_b2d72b0770<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    callback: Option<unsafe extern "win64" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> ()>,
    callback_this_arg: *mut core::ffi::c_void,
    callback_arg: *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b2d72b077029>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        Option<unsafe extern "win64" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> ()>,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, callback, callback_this_arg, callback_arg) });
    }
  }
}