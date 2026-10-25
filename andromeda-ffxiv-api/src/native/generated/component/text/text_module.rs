// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TextModule {
  pub __storage: [u8; 1296]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextModule {
  #[doc = "source-name: ExcelModuleInterface"]
  pub const EXCEL_MODULE_INTERFACE_OFFSET: usize = 104;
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
impl TextModule {
  #[doc = "source-name: FixedSheetInterface"]
  pub const FIXED_SHEET_INTERFACE_OFFSET: usize = 1144;
  #[doc = "source-name: FixedSheetInterface"]
  pub unsafe fn fixed_sheet_interface(
    &self
  ) -> *mut crate::native::component::text::text_module_interface_members::FixedSheetInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FIXED_SHEET_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: FixedSheetInterface"]
  pub unsafe fn set_fixed_sheet_interface(
    &mut self,
    value: *mut crate::native::component::text::text_module_interface_members::FixedSheetInterface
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
impl TextModule {
  #[doc = "source-name: Localize"]
  pub const LOCALIZE_OFFSET: usize = 112;
  #[doc = "source-name: Localize"]
  pub unsafe fn localize(&self) -> crate::native::component::text::Localize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOCALIZE_OFFSET).cast())
  }
  #[doc = "source-name: Localize"]
  pub unsafe fn set_localize(&mut self, value: crate::native::component::text::Localize) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOCALIZE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextModule {
  #[doc = "source-name: MacroDecoder"]
  pub const MACRO_DECODER_OFFSET: usize = 8;
  #[doc = "source-name: MacroDecoder"]
  pub unsafe fn macro_decoder(&self) -> crate::native::component::text::MacroDecoder {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MACRO_DECODER_OFFSET).cast())
  }
  #[doc = "source-name: MacroDecoder"]
  pub unsafe fn set_macro_decoder(&mut self, value: crate::native::component::text::MacroDecoder) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MACRO_DECODER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextModule {
  #[doc = "source-name: MacroEncoder"]
  pub const MACRO_ENCODER_OFFSET: usize = 152;
  #[doc = "source-name: MacroEncoder"]
  pub unsafe fn macro_encoder(&self) -> crate::native::component::text::MacroEncoder {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MACRO_ENCODER_OFFSET).cast())
  }
  #[doc = "source-name: MacroEncoder"]
  pub unsafe fn set_macro_encoder(&mut self, value: crate::native::component::text::MacroEncoder) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MACRO_ENCODER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextModule {
  #[doc = "source-name: MacroEncoderResult"]
  pub const MACRO_ENCODER_RESULT_OFFSET: usize = 1040;
  #[doc = "source-name: MacroEncoderResult"]
  pub unsafe fn macro_encoder_result(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MACRO_ENCODER_RESULT_OFFSET).cast())
  }
  #[doc = "source-name: MacroEncoderResult"]
  pub unsafe fn set_macro_encoder_result(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MACRO_ENCODER_RESULT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextModule {
  #[doc = "source-name: TextModuleInterface"]
  pub const TEXT_MODULE_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: TextModuleInterface"]
  pub unsafe fn text_module_interface(&self) -> crate::native::component::text::TextModuleInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_MODULE_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: TextModuleInterface"]
  pub unsafe fn set_text_module_interface(&mut self, value: crate::native::component::text::TextModuleInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TEXT_MODULE_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextModule {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::text::text_module_members::TextModuleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::text::text_module_members::TextModuleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextModule {
  #[doc = "source-name: _tempSheetCellString"]
  pub const _TEMP_SHEET_CELL_STRING_OFFSET: usize = 1152;
  #[doc = "source-name: _tempSheetCellString"]
  pub unsafe fn _temp_sheet_cell_string(&self) -> [u8; 64] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TEMP_SHEET_CELL_STRING_OFFSET).cast())
  }
  #[doc = "source-name: _tempSheetCellString"]
  pub unsafe fn set__temp_sheet_cell_string(&mut self, value: [u8; 64]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_TEMP_SHEET_CELL_STRING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextModule {
  #[doc = "source-name: TextModuleInterface.VirtualTable"]
  pub const BASE_TEXT_MODULE_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: TextModuleInterface.VirtualTable"]
  pub unsafe fn base_text_module_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::text::text_module_interface_members::TextModuleInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_TEXT_MODULE_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextModule {
  #[doc = "source-name: MacroDecoder.DecoderFuncs"]
  pub const BASE_MACRO_DECODER_DECODER_FUNCS_OFFSET: usize = 16;
  #[doc = "source-name: MacroDecoder.DecoderFuncs"]
  pub unsafe fn base_macro_decoder_decoder_funcs_ptr(&self) -> *const crate::native::std::StdVector__nint {
    (self as *const Self as *const u8)
      .add(Self::BASE_MACRO_DECODER_DECODER_FUNCS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextModule {
  #[doc = "source-name: MacroDecoder.GlobalParameters"]
  pub const BASE_MACRO_DECODER_GLOBAL_PARAMETERS_OFFSET: usize = 64;
  #[doc = "source-name: MacroDecoder.GlobalParameters"]
  pub unsafe fn base_macro_decoder_global_parameters_ptr(
    &self
  ) -> *const crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter {
    (self as *const Self as *const u8)
      .add(Self::BASE_MACRO_DECODER_GLOBAL_PARAMETERS_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::text::TextModule {
  /// source-name: FormatSheetValue
  /// Generated native callable for FormatSheetValue.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn format_sheet_value_7c5378c0c4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    sheet: *mut crate::native::common::component::excel::ExcelSheet,
    row_id: i32,
    col_index: i32,
    local_parameters: *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
    output: *mut crate::native::client::system::string::Utf8String,
    is_row_index: u8
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7c5378c0c433>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::component::excel::ExcelSheet,
        i32,
        i32,
        *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
        *mut crate::native::client::system::string::Utf8String,
        u8
      ) -> i32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          sheet,
          row_id,
          col_index,
          local_parameters,
          output,
          is_row_index
        )
      });
    }
  }
}