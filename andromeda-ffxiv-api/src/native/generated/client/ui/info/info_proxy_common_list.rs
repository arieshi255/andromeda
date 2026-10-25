// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyCommonList {
  pub __storage: [u8; 208]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: CharData"]
  pub const CHAR_DATA_OFFSET: usize = 176;
  #[doc = "source-name: CharData"]
  pub unsafe fn char_data(
    &self
  ) -> *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHAR_DATA_OFFSET).cast())
  }
  #[doc = "source-name: CharData"]
  pub unsafe fn set_char_data(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHAR_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: CharacterManagerInterface"]
  pub const CHARACTER_MANAGER_INTERFACE_OFFSET: usize = 32;
  #[doc = "source-name: CharacterManagerInterface"]
  pub unsafe fn character_manager_interface(
    &self
  ) -> crate::native::client::game::character::CharacterManagerInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CHARACTER_MANAGER_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CharacterManagerInterface"]
  pub unsafe fn set_character_manager_interface(
    &mut self,
    value: crate::native::client::game::character::CharacterManagerInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARACTER_MANAGER_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: DataSize"]
  pub const DATA_SIZE_OFFSET: usize = 162;
  #[doc = "source-name: DataSize"]
  pub unsafe fn data_size(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: DataSize"]
  pub unsafe fn set_data_size(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_SIZE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: DictSize"]
  pub const DICT_SIZE_OFFSET: usize = 164;
  #[doc = "source-name: DictSize"]
  pub unsafe fn dict_size(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DICT_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: DictSize"]
  pub unsafe fn set_dict_size(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DICT_SIZE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: FilterGroup"]
  pub const FILTER_GROUP_OFFSET: usize = 192;
  #[doc = "source-name: FilterGroup"]
  pub unsafe fn filter_group(&self) -> crate::native::client::ui::info::info_proxy_common_list_members::DisplayGroup {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: FilterGroup"]
  pub unsafe fn set_filter_group(
    &mut self,
    value: crate::native::client::ui::info::info_proxy_common_list_members::DisplayGroup
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FILTER_GROUP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: IndexData"]
  pub const INDEX_DATA_OFFSET: usize = 184;
  #[doc = "source-name: IndexData"]
  pub unsafe fn index_data(
    &self
  ) -> *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterIndex {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INDEX_DATA_OFFSET).cast())
  }
  #[doc = "source-name: IndexData"]
  pub unsafe fn set_index_data(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterIndex
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INDEX_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: InfoProxyPageInterface"]
  pub const INFO_PROXY_PAGE_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyPageInterface"]
  pub unsafe fn info_proxy_page_interface(&self) -> crate::native::client::ui::info::InfoProxyPageInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INFO_PROXY_PAGE_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InfoProxyPageInterface"]
  pub unsafe fn set_info_proxy_page_interface(
    &mut self,
    value: crate::native::client::ui::info::InfoProxyPageInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_PAGE_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: MoveSelector"]
  pub const MOVE_SELECTOR_OFFSET: usize = 196;
  #[doc = "source-name: MoveSelector"]
  pub unsafe fn move_selector(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOVE_SELECTOR_OFFSET).cast())
  }
  #[doc = "source-name: MoveSelector"]
  pub unsafe fn set_move_selector(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOVE_SELECTOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: NumberArrayEntryCountIndex"]
  pub const NUMBER_ARRAY_ENTRY_COUNT_INDEX_OFFSET: usize = 166;
  #[doc = "source-name: NumberArrayEntryCountIndex"]
  pub unsafe fn number_array_entry_count_index(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::NUMBER_ARRAY_ENTRY_COUNT_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: NumberArrayEntryCountIndex"]
  pub unsafe fn set_number_array_entry_count_index(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUMBER_ARRAY_ENTRY_COUNT_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: NumberArrayEntryCountIndex2"]
  pub const NUMBER_ARRAY_ENTRY_COUNT_INDEX2_OFFSET: usize = 168;
  #[doc = "source-name: NumberArrayEntryCountIndex2"]
  pub unsafe fn number_array_entry_count_index2(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::NUMBER_ARRAY_ENTRY_COUNT_INDEX2_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: NumberArrayEntryCountIndex2"]
  pub unsafe fn set_number_array_entry_count_index2(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUMBER_ARRAY_ENTRY_COUNT_INDEX2_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: NumberArrayIndex"]
  pub const NUMBER_ARRAY_INDEX_OFFSET: usize = 160;
  #[doc = "source-name: NumberArrayIndex"]
  pub unsafe fn number_array_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUMBER_ARRAY_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: NumberArrayIndex"]
  pub unsafe fn set_number_array_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUMBER_ARRAY_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: SortGroup"]
  pub const SORT_GROUP_OFFSET: usize = 202;
  #[doc = "source-name: SortGroup"]
  pub unsafe fn sort_group(&self) -> crate::native::client::ui::info::info_proxy_common_list_members::Sorting {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SORT_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: SortGroup"]
  pub unsafe fn set_sort_group(
    &mut self,
    value: crate::native::client::ui::info::info_proxy_common_list_members::Sorting
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SORT_GROUP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: StringArrayGroupsCountIndex"]
  pub const STRING_ARRAY_GROUPS_COUNT_INDEX_OFFSET: usize = 170;
  #[doc = "source-name: StringArrayGroupsCountIndex"]
  pub unsafe fn string_array_groups_count_index(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::STRING_ARRAY_GROUPS_COUNT_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: StringArrayGroupsCountIndex"]
  pub unsafe fn set_string_array_groups_count_index(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::STRING_ARRAY_GROUPS_COUNT_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: StringArrayIndex"]
  pub const STRING_ARRAY_INDEX_OFFSET: usize = 161;
  #[doc = "source-name: StringArrayIndex"]
  pub unsafe fn string_array_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STRING_ARRAY_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: StringArrayIndex"]
  pub unsafe fn set_string_array_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STRING_ARRAY_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: UnkString"]
  pub const UNK_STRING_OFFSET: usize = 56;
  #[doc = "source-name: UnkString"]
  pub unsafe fn unk_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_STRING_OFFSET).cast())
  }
  #[doc = "source-name: UnkString"]
  pub unsafe fn set_unk_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_STRING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::info::info_proxy_common_list_members::InfoProxyCommonListVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_common_list_members::InfoProxyCommonListVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: InfoProxyPageInterface.CurrentRequestId"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_CURRENT_REQUEST_ID_OFFSET: usize = 25;
  #[doc = "source-name: InfoProxyPageInterface.CurrentRequestId"]
  pub unsafe fn base_info_proxy_page_interface_current_request_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_CURRENT_REQUEST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: InfoProxyPageInterface.EntryCount"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_ENTRY_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: InfoProxyPageInterface.EntryCount"]
  pub unsafe fn base_info_proxy_page_interface_entry_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_ENTRY_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: InfoProxyPageInterface.InfoProxyInterface"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_INFO_PROXY_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyPageInterface.InfoProxyInterface"]
  pub unsafe fn base_info_proxy_page_interface_info_proxy_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::info::InfoProxyInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_INFO_PROXY_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: InfoProxyPageInterface.NextRequestId"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_NEXT_REQUEST_ID_OFFSET: usize = 24;
  #[doc = "source-name: InfoProxyPageInterface.NextRequestId"]
  pub unsafe fn base_info_proxy_page_interface_next_request_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_NEXT_REQUEST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: InfoProxyPageInterface.UIModule"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: InfoProxyPageInterface.UIModule"]
  pub unsafe fn base_info_proxy_page_interface_ui_module_ptr(&self) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: InfoProxyPageInterface.VirtualTable"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyPageInterface.VirtualTable"]
  pub unsafe fn base_info_proxy_page_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_page_interface_members::InfoProxyPageInterfaceVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCommonList {
  #[doc = "source-name: CharacterManagerInterface.VirtualTable"]
  pub const BASE_CHARACTER_MANAGER_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 32;
  #[doc = "source-name: CharacterManagerInterface.VirtualTable"]  pub unsafe fn base_character_manager_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::character::character_manager_interface_members::CharacterManagerInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MANAGER_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCommonList {
  /// source-name: ApplyFilters
  /// Generated native callable for ApplyFilters.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn apply_filters_cd43093873<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cd43093873cb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCommonList {
  /// source-name: ClearData
  /// Generated native callable for ClearData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_data_111247739f<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_111247739f1a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCommonList {
  /// source-name: GetContentIdForEntry
  /// Generated native callable for GetContentIdForEntry.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_content_id_for_entry_aa5afd7d83<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    idx: u32
  ) -> Result<u64, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_aa5afd7d837a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u64 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, idx) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCommonList {
  /// source-name: GetEntry
  /// Generated native callable for GetEntry.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_entry_335901dd15<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    idx: u32
  ) -> Result<
    *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_335901dd15ba>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, idx) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCommonList {
  /// source-name: GetEntryByContentId
  /// Generated native callable for GetEntryByContentId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_entry_by_content_id_ae95fddf2c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    content_id: u64,
    name_crc32: u32,
    a4: u8
  ) -> Result<
    *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ae95fddf2c14>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64, u32, u8) -> *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, content_id, name_crc32, a4) });
    }
  }
}