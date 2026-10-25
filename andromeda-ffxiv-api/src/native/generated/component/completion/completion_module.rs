// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CompletionModule {
  pub __storage: [u8; 888]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: CategoryData"]
  pub const CATEGORY_DATA_OFFSET: usize = 48;
  #[doc = "source-name: CategoryData"]
  pub unsafe fn category_data(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_completion_categorydata{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CATEGORY_DATA_OFFSET).cast())
  }
  #[doc = "source-name: CategoryData"]
  pub unsafe fn set_category_data(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_completion_categorydata
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CATEGORY_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: CategoryNames"]
  pub const CATEGORY_NAMES_OFFSET: usize = 72;
  #[doc = "source-name: CategoryNames"]
  pub unsafe fn category_names(&self) -> crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CATEGORY_NAMES_OFFSET).cast())
  }
  #[doc = "source-name: CategoryNames"]
  pub unsafe fn set_category_names(
    &mut self,
    value: crate::native::std::StdVector__interopgenerator_runtime_cstringpointer
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CATEGORY_NAMES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: CloseIconMacro"]
  pub const CLOSE_ICON_MACRO_OFFSET: usize = 784;
  #[doc = "source-name: CloseIconMacro"]
  pub unsafe fn close_icon_macro(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLOSE_ICON_MACRO_OFFSET).cast())
  }
  #[doc = "source-name: CloseIconMacro"]
  pub unsafe fn set_close_icon_macro(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLOSE_ICON_MACRO_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: CompanionNames"]
  pub const COMPANION_NAMES_OFFSET: usize = 632;
  #[doc = "source-name: CompanionNames"]
  pub unsafe fn companion_names(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPANION_NAMES_OFFSET).cast())
  }
  #[doc = "source-name: CompanionNames"]
  pub unsafe fn set_companion_names(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPANION_NAMES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: CompletionModuleInterface"]
  pub const COMPLETION_MODULE_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: CompletionModuleInterface"]
  pub unsafe fn completion_module_interface(&self) -> crate::native::component::completion::CompletionModuleInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::COMPLETION_MODULE_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CompletionModuleInterface"]
  pub unsafe fn set_completion_module_interface(
    &mut self,
    value: crate::native::component::completion::CompletionModuleInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COMPLETION_MODULE_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: ExcelLanguageEvent"]
  pub const EXCEL_LANGUAGE_EVENT_OFFSET: usize = 16;
  #[doc = "source-name: ExcelLanguageEvent"]
  pub unsafe fn excel_language_event(&self) -> crate::native::component::excel::ExcelLanguageEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_LANGUAGE_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: ExcelLanguageEvent"]
  pub unsafe fn set_excel_language_event(&mut self, value: crate::native::component::excel::ExcelLanguageEvent) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXCEL_LANGUAGE_EVENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: ExcelModuleInterface"]
  pub const EXCEL_MODULE_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: ExcelModuleInterface"]
  pub unsafe fn excel_module_interface(&self) -> *mut crate::native::component::excel::ExcelModuleInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_MODULE_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ExcelModuleInterface"]
  pub unsafe fn set_excel_module_interface(
    &mut self,
    value: *mut crate::native::component::excel::ExcelModuleInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXCEL_MODULE_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: FixedSheetInterface"]
  pub const FIXED_SHEET_INTERFACE_OFFSET: usize = 8;
  #[doc = "source-name: FixedSheetInterface"]
  pub unsafe fn fixed_sheet_interface(
    &self
  ) -> crate::native::component::text::text_module_interface_members::FixedSheetInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FIXED_SHEET_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: FixedSheetInterface"]
  pub unsafe fn set_fixed_sheet_interface(
    &mut self,
    value: crate::native::component::text::text_module_interface_members::FixedSheetInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FIXED_SHEET_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: OpenIconMacro"]
  pub const OPEN_ICON_MACRO_OFFSET: usize = 680;
  #[doc = "source-name: OpenIconMacro"]
  pub unsafe fn open_icon_macro(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OPEN_ICON_MACRO_OFFSET).cast())
  }
  #[doc = "source-name: OpenIconMacro"]
  pub unsafe fn set_open_icon_macro(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OPEN_ICON_MACRO_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: RaptureTextModule"]
  pub const RAPTURE_TEXT_MODULE_OFFSET: usize = 32;
  #[doc = "source-name: RaptureTextModule"]
  pub unsafe fn rapture_text_module(&self) -> *mut crate::native::client::ui::misc::RaptureTextModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RAPTURE_TEXT_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: RaptureTextModule"]
  pub unsafe fn set_rapture_text_module(&mut self, value: *mut crate::native::client::ui::misc::RaptureTextModule) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RAPTURE_TEXT_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: SheetNames"]
  pub const SHEET_NAMES_OFFSET: usize = 656;
  #[doc = "source-name: SheetNames"]
  pub unsafe fn sheet_names(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_component_completion_completionmodule_sheetname {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_NAMES_OFFSET).cast())
  }
  #[doc = "source-name: SheetNames"]
  pub unsafe fn set_sheet_names(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_component_completion_completionmodule_sheetname
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_NAMES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: Unk138"]
  pub const UNK138_OFFSET: usize = 312;
  #[doc = "source-name: Unk138"]
  pub unsafe fn unk138(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK138_OFFSET).cast())
  }
  #[doc = "source-name: Unk138"]
  pub unsafe fn set_unk138(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK138_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: Unk1A0"]
  pub const UNK1A0_OFFSET: usize = 416;
  #[doc = "source-name: Unk1A0"]
  pub unsafe fn unk1a0(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1A0_OFFSET).cast())
  }
  #[doc = "source-name: Unk1A0"]
  pub unsafe fn set_unk1a0(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: Unk208"]
  pub const UNK208_OFFSET: usize = 520;
  #[doc = "source-name: Unk208"]
  pub unsafe fn unk208(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK208_OFFSET).cast())
  }
  #[doc = "source-name: Unk208"]
  pub unsafe fn set_unk208(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK208_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: Unk28"]
  pub const UNK28_OFFSET: usize = 40;
  #[doc = "source-name: Unk28"]
  pub unsafe fn unk28(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK28_OFFSET).cast())
  }
  #[doc = "source-name: Unk28"]
  pub unsafe fn set_unk28(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK28_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: Unk29"]
  pub const UNK29_OFFSET: usize = 41;
  #[doc = "source-name: Unk29"]
  pub unsafe fn unk29(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK29_OFFSET).cast())
  }
  #[doc = "source-name: Unk29"]
  pub unsafe fn set_unk29(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK29_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: Unk60"]
  pub const UNK60_OFFSET: usize = 96;
  #[doc = "source-name: Unk60"]
  pub unsafe fn unk60(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_component_completion_categorydata_completiondatastruct
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK60_OFFSET).cast())
  }
  #[doc = "source-name: Unk60"]
  pub unsafe fn set_unk60(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_component_completion_categorydata_completiondatastruct
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK60_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: Unk78"]
  pub const UNK78_OFFSET: usize = 120;
  #[doc = "source-name: Unk78"]
  pub unsafe fn unk78(&self) -> crate::native::std::StdVector__byte {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK78_OFFSET).cast())
  }
  #[doc = "source-name: Unk78"]
  pub unsafe fn set_unk78(&mut self, value: crate::native::std::StdVector__byte) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK78_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: UnkD0"]
  pub const UNK_D0_OFFSET: usize = 208;
  #[doc = "source-name: UnkD0"]
  pub unsafe fn unk_d0(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_D0_OFFSET).cast())
  }
  #[doc = "source-name: UnkD0"]
  pub unsafe fn set_unk_d0(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_D0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionModule {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::completion::completion_module_members::CompletionModuleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::completion::completion_module_members::CompletionModuleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::completion::CompletionModule {
  /// source-name: ClearCompletionData
  /// Generated native callable for ClearCompletionData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_completion_data_bdec7bea75<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bdec7bea7569>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::completion::CompletionModule {
  /// source-name: GetSelection
  /// Generated native callable for GetSelection.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_selection_0c0e4b6158<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    data_structs: *mut crate::native::component::completion::category_data_members::CompletionDataStruct,
    index: i32,
    output_string: *mut crate::native::client::system::string::Utf8String,
    output_display_string: *mut crate::native::client::system::string::Utf8String
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0c0e4b615899>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::completion::category_data_members::CompletionDataStruct,
        i32,
        *mut crate::native::client::system::string::Utf8String,
        *mut crate::native::client::system::string::Utf8String
      ) -> i32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          data_structs,
          index,
          output_string,
          output_display_string
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::completion::CompletionModule {
  /// source-name: Update
  /// Generated native callable for Update.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_0f48881e07<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    completion_sheet_name: *mut crate::native::client::system::string::Utf8String,
    open_icon_macro: *mut crate::native::client::system::string::Utf8String,
    close_icon_macro: *mut crate::native::client::system::string::Utf8String,
    a5: isize
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0f48881e0765>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String,
        *mut crate::native::client::system::string::Utf8String,
        *mut crate::native::client::system::string::Utf8String,
        isize
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          completion_sheet_name,
          open_icon_macro,
          close_icon_macro,
          a5
        )
      });
    }
  }
}