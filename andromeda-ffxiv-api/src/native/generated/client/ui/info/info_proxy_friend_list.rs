// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyFriendList {
  pub __storage: [u8; 15080]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList"]
  pub const INFO_PROXY_COMMON_LIST_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyCommonList"]
  pub unsafe fn info_proxy_common_list(&self) -> crate::native::client::ui::info::InfoProxyCommonList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_PROXY_COMMON_LIST_OFFSET).cast())
  }
  #[doc = "source-name: InfoProxyCommonList"]
  pub unsafe fn set_info_proxy_common_list(&mut self, value: crate::native::client::ui::info::InfoProxyCommonList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_COMMON_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: Str2"]
  pub const STR2_OFFSET: usize = 240;
  #[doc = "source-name: Str2"]
  pub unsafe fn str2(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STR2_OFFSET).cast())
  }
  #[doc = "source-name: Str2"]
  pub unsafe fn set_str2(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STR2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: Str3"]
  pub const STR3_OFFSET: usize = 344;
  #[doc = "source-name: Str3"]
  pub unsafe fn str3(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STR3_OFFSET).cast())
  }
  #[doc = "source-name: Str3"]
  pub unsafe fn set_str3(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STR3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: Str4"]
  pub const STR4_OFFSET: usize = 448;
  #[doc = "source-name: Str4"]
  pub unsafe fn str4(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STR4_OFFSET).cast())
  }
  #[doc = "source-name: Str4"]
  pub unsafe fn set_str4(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STR4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: Str5"]
  pub const STR5_OFFSET: usize = 552;
  #[doc = "source-name: Str5"]
  pub unsafe fn str5(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STR5_OFFSET).cast())
  }
  #[doc = "source-name: Str5"]
  pub unsafe fn set_str5(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STR5_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::info::info_proxy_friend_list_members::InfoProxyFriendListVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_friend_list_members::InfoProxyFriendListVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: _names"]
  pub const _NAMES_OFFSET: usize = 656;
  #[doc = "source-name: _names"]
  pub unsafe fn _names(&self) -> [crate::native::client::ui::info::info_proxy_friend_list_members::NameBuffer; 200] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_NAMES_OFFSET).cast())
  }
  #[doc = "source-name: _names"]
  pub unsafe fn set__names(
    &mut self,
    value: [crate::native::client::ui::info::info_proxy_friend_list_members::NameBuffer; 200]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_NAMES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: _timeStamps"]
  pub const _TIME_STAMPS_OFFSET: usize = 14256;
  #[doc = "source-name: _timeStamps"]
  pub unsafe fn _time_stamps(&self) -> [i32; 200] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TIME_STAMPS_OFFSET).cast())
  }
  #[doc = "source-name: _timeStamps"]
  pub unsafe fn set__time_stamps(&mut self, value: [i32; 200]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_TIME_STAMPS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.CharData"]
  pub const BASE_INFO_PROXY_COMMON_LIST_CHAR_DATA_OFFSET: usize = 176;
  #[doc = "source-name: InfoProxyCommonList.CharData"]
  pub unsafe fn base_info_proxy_common_list_char_data_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_CHAR_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.CharacterManagerInterface"]
  pub const BASE_INFO_PROXY_COMMON_LIST_CHARACTER_MANAGER_INTERFACE_OFFSET: usize = 32;
  #[doc = "source-name: InfoProxyCommonList.CharacterManagerInterface"]
  pub unsafe fn base_info_proxy_common_list_character_manager_interface_ptr(
    &self
  ) -> *const crate::native::client::game::character::CharacterManagerInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_CHARACTER_MANAGER_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.CurrentRequestId"]
  pub const BASE_INFO_PROXY_COMMON_LIST_CURRENT_REQUEST_ID_OFFSET: usize = 25;
  #[doc = "source-name: InfoProxyCommonList.CurrentRequestId"]
  pub unsafe fn base_info_proxy_common_list_current_request_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_CURRENT_REQUEST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.DataSize"]
  pub const BASE_INFO_PROXY_COMMON_LIST_DATA_SIZE_OFFSET: usize = 162;
  #[doc = "source-name: InfoProxyCommonList.DataSize"]
  pub unsafe fn base_info_proxy_common_list_data_size_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_DATA_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.DictSize"]
  pub const BASE_INFO_PROXY_COMMON_LIST_DICT_SIZE_OFFSET: usize = 164;
  #[doc = "source-name: InfoProxyCommonList.DictSize"]
  pub unsafe fn base_info_proxy_common_list_dict_size_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_DICT_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.EntryCount"]
  pub const BASE_INFO_PROXY_COMMON_LIST_ENTRY_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: InfoProxyCommonList.EntryCount"]
  pub unsafe fn base_info_proxy_common_list_entry_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_ENTRY_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.FilterGroup"]
  pub const BASE_INFO_PROXY_COMMON_LIST_FILTER_GROUP_OFFSET: usize = 192;
  #[doc = "source-name: InfoProxyCommonList.FilterGroup"]
  pub unsafe fn base_info_proxy_common_list_filter_group_ptr(
    &self
  ) -> *const crate::native::client::ui::info::info_proxy_common_list_members::DisplayGroup {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_FILTER_GROUP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.IndexData"]
  pub const BASE_INFO_PROXY_COMMON_LIST_INDEX_DATA_OFFSET: usize = 184;
  #[doc = "source-name: InfoProxyCommonList.IndexData"]
  pub unsafe fn base_info_proxy_common_list_index_data_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterIndex {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_INDEX_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.InfoProxyPageInterface"]
  pub const BASE_INFO_PROXY_COMMON_LIST_INFO_PROXY_PAGE_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyCommonList.InfoProxyPageInterface"]
  pub unsafe fn base_info_proxy_common_list_info_proxy_page_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::info::InfoProxyPageInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_INFO_PROXY_PAGE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.MoveSelector"]
  pub const BASE_INFO_PROXY_COMMON_LIST_MOVE_SELECTOR_OFFSET: usize = 196;
  #[doc = "source-name: InfoProxyCommonList.MoveSelector"]
  pub unsafe fn base_info_proxy_common_list_move_selector_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_MOVE_SELECTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.NextRequestId"]
  pub const BASE_INFO_PROXY_COMMON_LIST_NEXT_REQUEST_ID_OFFSET: usize = 24;
  #[doc = "source-name: InfoProxyCommonList.NextRequestId"]
  pub unsafe fn base_info_proxy_common_list_next_request_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_NEXT_REQUEST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.NumberArrayEntryCountIndex"]
  pub const BASE_INFO_PROXY_COMMON_LIST_NUMBER_ARRAY_ENTRY_COUNT_INDEX_OFFSET: usize = 166;
  #[doc = "source-name: InfoProxyCommonList.NumberArrayEntryCountIndex"]
  pub unsafe fn base_info_proxy_common_list_number_array_entry_count_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_NUMBER_ARRAY_ENTRY_COUNT_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.NumberArrayEntryCountIndex2"]
  pub const BASE_INFO_PROXY_COMMON_LIST_NUMBER_ARRAY_ENTRY_COUNT_INDEX2_OFFSET: usize = 168;
  #[doc = "source-name: InfoProxyCommonList.NumberArrayEntryCountIndex2"]
  pub unsafe fn base_info_proxy_common_list_number_array_entry_count_index2_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_NUMBER_ARRAY_ENTRY_COUNT_INDEX2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.NumberArrayIndex"]
  pub const BASE_INFO_PROXY_COMMON_LIST_NUMBER_ARRAY_INDEX_OFFSET: usize = 160;
  #[doc = "source-name: InfoProxyCommonList.NumberArrayIndex"]
  pub unsafe fn base_info_proxy_common_list_number_array_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_NUMBER_ARRAY_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.SortGroup"]
  pub const BASE_INFO_PROXY_COMMON_LIST_SORT_GROUP_OFFSET: usize = 202;
  #[doc = "source-name: InfoProxyCommonList.SortGroup"]
  pub unsafe fn base_info_proxy_common_list_sort_group_ptr(
    &self
  ) -> *const crate::native::client::ui::info::info_proxy_common_list_members::Sorting {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_SORT_GROUP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.StringArrayGroupsCountIndex"]
  pub const BASE_INFO_PROXY_COMMON_LIST_STRING_ARRAY_GROUPS_COUNT_INDEX_OFFSET: usize = 170;
  #[doc = "source-name: InfoProxyCommonList.StringArrayGroupsCountIndex"]
  pub unsafe fn base_info_proxy_common_list_string_array_groups_count_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_STRING_ARRAY_GROUPS_COUNT_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.StringArrayIndex"]
  pub const BASE_INFO_PROXY_COMMON_LIST_STRING_ARRAY_INDEX_OFFSET: usize = 161;
  #[doc = "source-name: InfoProxyCommonList.StringArrayIndex"]
  pub unsafe fn base_info_proxy_common_list_string_array_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_STRING_ARRAY_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.UIModule"]
  pub const BASE_INFO_PROXY_COMMON_LIST_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: InfoProxyCommonList.UIModule"]
  pub unsafe fn base_info_proxy_common_list_ui_module_ptr(&self) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.UnkString"]
  pub const BASE_INFO_PROXY_COMMON_LIST_UNK_STRING_OFFSET: usize = 56;
  #[doc = "source-name: InfoProxyCommonList.UnkString"]
  pub unsafe fn base_info_proxy_common_list_unk_string_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_UNK_STRING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFriendList {
  #[doc = "source-name: InfoProxyCommonList.VirtualTable"]
  pub const BASE_INFO_PROXY_COMMON_LIST_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyCommonList.VirtualTable"]
  pub unsafe fn base_info_proxy_common_list_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_common_list_members::InfoProxyCommonListVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_COMMON_LIST_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
