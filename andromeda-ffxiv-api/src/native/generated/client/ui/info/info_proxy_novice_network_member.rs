// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyNoviceNetworkMember {
  pub __storage: [u8; 224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList"]
  pub const INFO_PROXY_NOVICE_NETWORK_LIST_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyNoviceNetworkList"]
  pub unsafe fn info_proxy_novice_network_list(&self) -> crate::native::client::ui::info::InfoProxyNoviceNetworkList {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INFO_PROXY_NOVICE_NETWORK_LIST_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InfoProxyNoviceNetworkList"]
  pub unsafe fn set_info_proxy_novice_network_list(
    &mut self,
    value: crate::native::client::ui::info::InfoProxyNoviceNetworkList
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_NOVICE_NETWORK_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::info::info_proxy_novice_network_member_members::InfoProxyNoviceNetworkMemberVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_novice_network_member_members::InfoProxyNoviceNetworkMemberVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.CharData"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_CHAR_DATA_OFFSET: usize = 176;
  #[doc = "source-name: InfoProxyNoviceNetworkList.CharData"]
  pub unsafe fn base_info_proxy_novice_network_list_char_data_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_CHAR_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.CurrentRequestId"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_CURRENT_REQUEST_ID_OFFSET: usize = 25;
  #[doc = "source-name: InfoProxyNoviceNetworkList.CurrentRequestId"]
  pub unsafe fn base_info_proxy_novice_network_list_current_request_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_CURRENT_REQUEST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.DataSize"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_DATA_SIZE_OFFSET: usize = 162;
  #[doc = "source-name: InfoProxyNoviceNetworkList.DataSize"]
  pub unsafe fn base_info_proxy_novice_network_list_data_size_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_DATA_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.DictSize"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_DICT_SIZE_OFFSET: usize = 164;
  #[doc = "source-name: InfoProxyNoviceNetworkList.DictSize"]
  pub unsafe fn base_info_proxy_novice_network_list_dict_size_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_DICT_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.EntryCount"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_ENTRY_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: InfoProxyNoviceNetworkList.EntryCount"]
  pub unsafe fn base_info_proxy_novice_network_list_entry_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_ENTRY_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.FilterGroup"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_FILTER_GROUP_OFFSET: usize = 192;
  #[doc = "source-name: InfoProxyNoviceNetworkList.FilterGroup"]
  pub unsafe fn base_info_proxy_novice_network_list_filter_group_ptr(
    &self
  ) -> *const crate::native::client::ui::info::info_proxy_common_list_members::DisplayGroup {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_FILTER_GROUP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.IndexData"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_INDEX_DATA_OFFSET: usize = 184;
  #[doc = "source-name: InfoProxyNoviceNetworkList.IndexData"]
  pub unsafe fn base_info_proxy_novice_network_list_index_data_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterIndex {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_INDEX_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.InfoProxyCommonList"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_INFO_PROXY_COMMON_LIST_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyNoviceNetworkList.InfoProxyCommonList"]
  pub unsafe fn base_info_proxy_novice_network_list_info_proxy_common_list_ptr(
    &self
  ) -> *const crate::native::client::ui::info::InfoProxyCommonList {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_INFO_PROXY_COMMON_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.MoveSelector"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_MOVE_SELECTOR_OFFSET: usize = 196;
  #[doc = "source-name: InfoProxyNoviceNetworkList.MoveSelector"]
  pub unsafe fn base_info_proxy_novice_network_list_move_selector_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_MOVE_SELECTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.NextRequestId"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_NEXT_REQUEST_ID_OFFSET: usize = 24;
  #[doc = "source-name: InfoProxyNoviceNetworkList.NextRequestId"]
  pub unsafe fn base_info_proxy_novice_network_list_next_request_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_NEXT_REQUEST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.NumberArrayEntryCountIndex"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_NUMBER_ARRAY_ENTRY_COUNT_INDEX_OFFSET: usize = 166;
  #[doc = "source-name: InfoProxyNoviceNetworkList.NumberArrayEntryCountIndex"]
  pub unsafe fn base_info_proxy_novice_network_list_number_array_entry_count_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_NUMBER_ARRAY_ENTRY_COUNT_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.NumberArrayIndex"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_NUMBER_ARRAY_INDEX_OFFSET: usize = 160;
  #[doc = "source-name: InfoProxyNoviceNetworkList.NumberArrayIndex"]
  pub unsafe fn base_info_proxy_novice_network_list_number_array_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_NUMBER_ARRAY_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.SortGroup"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_SORT_GROUP_OFFSET: usize = 202;
  #[doc = "source-name: InfoProxyNoviceNetworkList.SortGroup"]
  pub unsafe fn base_info_proxy_novice_network_list_sort_group_ptr(
    &self
  ) -> *const crate::native::client::ui::info::info_proxy_common_list_members::Sorting {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_SORT_GROUP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.StringArrayGroupsCountIndex"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_STRING_ARRAY_GROUPS_COUNT_INDEX_OFFSET: usize = 170;
  #[doc = "source-name: InfoProxyNoviceNetworkList.StringArrayGroupsCountIndex"]
  pub unsafe fn base_info_proxy_novice_network_list_string_array_groups_count_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_STRING_ARRAY_GROUPS_COUNT_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.StringArrayIndex"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_STRING_ARRAY_INDEX_OFFSET: usize = 161;
  #[doc = "source-name: InfoProxyNoviceNetworkList.StringArrayIndex"]
  pub unsafe fn base_info_proxy_novice_network_list_string_array_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_STRING_ARRAY_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.UIModule"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: InfoProxyNoviceNetworkList.UIModule"]
  pub unsafe fn base_info_proxy_novice_network_list_ui_module_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetworkMember {
  #[doc = "source-name: InfoProxyNoviceNetworkList.VirtualTable"]
  pub const BASE_INFO_PROXY_NOVICE_NETWORK_LIST_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyNoviceNetworkList.VirtualTable"]  pub unsafe fn base_info_proxy_novice_network_list_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::info::info_proxy_novice_network_list_members::InfoProxyNoviceNetworkListVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_NOVICE_NETWORK_LIST_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
