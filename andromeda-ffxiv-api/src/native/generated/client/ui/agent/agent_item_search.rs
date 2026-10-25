// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentItemSearch {
  pub __storage: [u8; 14472]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: AgentInterface"]
  pub const AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn agent_interface(&self) -> crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn set_agent_interface(&mut self, value: crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ChangeEventInterface"]
  pub const CHANGE_EVENT_INTERFACE_OFFSET: usize = 40;
  #[doc = "source-name: ChangeEventInterface"]
  pub unsafe fn change_event_interface(
    &self
  ) -> crate::native::common::configuration::config_base_members::ChangeEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHANGE_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ChangeEventInterface"]
  pub unsafe fn set_change_event_interface(
    &mut self,
    value: crate::native::common::configuration::config_base_members::ChangeEventInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHANGE_EVENT_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ContextItemIndex"]
  pub const CONTEXT_ITEM_INDEX_OFFSET: usize = 6616;
  #[doc = "source-name: ContextItemIndex"]
  pub unsafe fn context_item_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ContextItemIndex"]
  pub unsafe fn set_context_item_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: InfoProxyItemSearch"]
  pub const INFO_PROXY_ITEM_SEARCH_OFFSET: usize = 144;
  #[doc = "source-name: InfoProxyItemSearch"]
  pub unsafe fn info_proxy_item_search(&self) -> *mut crate::native::client::ui::info::InfoProxyItemSearch {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_PROXY_ITEM_SEARCH_OFFSET).cast())
  }
  #[doc = "source-name: InfoProxyItemSearch"]
  pub unsafe fn set_info_proxy_item_search(
    &mut self,
    value: *mut crate::native::client::ui::info::InfoProxyItemSearch
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_ITEM_SEARCH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: IsItemPushPending"]
  pub const IS_ITEM_PUSH_PENDING_OFFSET: usize = 14461;
  #[doc = "source-name: IsItemPushPending"]
  pub unsafe fn is_item_push_pending(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_ITEM_PUSH_PENDING_OFFSET).cast())
  }
  #[doc = "source-name: IsItemPushPending"]
  pub unsafe fn set_is_item_push_pending(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_ITEM_PUSH_PENDING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: IsPartialSearching"]
  pub const IS_PARTIAL_SEARCHING_OFFSET: usize = 14460;
  #[doc = "source-name: IsPartialSearching"]
  pub unsafe fn is_partial_searching(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_PARTIAL_SEARCHING_OFFSET).cast())
  }
  #[doc = "source-name: IsPartialSearching"]
  pub unsafe fn set_is_partial_searching(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_PARTIAL_SEARCHING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ItemBuffer"]
  pub const ITEM_BUFFER_OFFSET: usize = 14440;
  #[doc = "source-name: ItemBuffer"]
  pub unsafe fn item_buffer(&self) -> *mut u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_BUFFER_OFFSET).cast())
  }
  #[doc = "source-name: ItemBuffer"]
  pub unsafe fn set_item_buffer(&mut self, value: *mut u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_BUFFER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ItemCount"]
  pub const ITEM_COUNT_OFFSET: usize = 14448;
  #[doc = "source-name: ItemCount"]
  pub unsafe fn item_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ItemCount"]
  pub unsafe fn set_item_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ListingCurrentPage"]
  pub const LISTING_CURRENT_PAGE_OFFSET: usize = 12584;
  #[doc = "source-name: ListingCurrentPage"]
  pub unsafe fn listing_current_page(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LISTING_CURRENT_PAGE_OFFSET).cast())
  }
  #[doc = "source-name: ListingCurrentPage"]
  pub unsafe fn set_listing_current_page(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LISTING_CURRENT_PAGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ListingPageCount"]
  pub const LISTING_PAGE_COUNT_OFFSET: usize = 12585;
  #[doc = "source-name: ListingPageCount"]
  pub unsafe fn listing_page_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LISTING_PAGE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ListingPageCount"]
  pub unsafe fn set_listing_page_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LISTING_PAGE_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ListingPageItemCount"]
  pub const LISTING_PAGE_ITEM_COUNT_OFFSET: usize = 3408;
  #[doc = "source-name: ListingPageItemCount"]
  pub unsafe fn listing_page_item_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LISTING_PAGE_ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ListingPageItemCount"]
  pub unsafe fn set_listing_page_item_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LISTING_PAGE_ITEM_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ListingPageLoaded"]
  pub const LISTING_PAGE_LOADED_OFFSET: usize = 2601;
  #[doc = "source-name: ListingPageLoaded"]
  pub unsafe fn listing_page_loaded(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LISTING_PAGE_LOADED_OFFSET).cast())
  }
  #[doc = "source-name: ListingPageLoaded"]
  pub unsafe fn set_listing_page_loaded(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LISTING_PAGE_LOADED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ResultHoveredItem"]
  pub const RESULT_HOVERED_ITEM_OFFSET: usize = 13216;
  #[doc = "source-name: ResultHoveredItem"]
  pub unsafe fn result_hovered_item(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESULT_HOVERED_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: ResultHoveredItem"]
  pub unsafe fn set_result_hovered_item(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESULT_HOVERED_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ResultItemId"]
  pub const RESULT_ITEM_ID_OFFSET: usize = 13196;
  #[doc = "source-name: ResultItemId"]
  pub unsafe fn result_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESULT_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: ResultItemId"]
  pub unsafe fn set_result_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESULT_ITEM_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ResultSelectedIndex"]
  pub const RESULT_SELECTED_INDEX_OFFSET: usize = 13204;
  #[doc = "source-name: ResultSelectedIndex"]
  pub unsafe fn result_selected_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESULT_SELECTED_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ResultSelectedIndex"]
  pub unsafe fn set_result_selected_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESULT_SELECTED_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: StringData"]
  pub const STRING_DATA_OFFSET: usize = 152;
  #[doc = "source-name: StringData"]
  pub unsafe fn string_data(&self) -> *mut crate::native::client::ui::agent::agent_item_search_members::StringHolder {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STRING_DATA_OFFSET).cast())
  }
  #[doc = "source-name: StringData"]
  pub unsafe fn set_string_data(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_item_search_members::StringHolder
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STRING_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_item_search_members::AgentItemSearchVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_item_search_members::AgentItemSearchVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: _listingPageItemIds"]
  pub const _LISTING_PAGE_ITEM_IDS_OFFSET: usize = 3004;
  #[doc = "source-name: _listingPageItemIds"]
  pub unsafe fn _listing_page_item_ids(&self) -> [u32; 100] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LISTING_PAGE_ITEM_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _listingPageItemIds"]
  pub unsafe fn set__listing_page_item_ids(&mut self, value: [u32; 100]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_LISTING_PAGE_ITEM_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: _listingPageItems"]
  pub const _LISTING_PAGE_ITEMS_OFFSET: usize = 3416;
  #[doc = "source-name: _listingPageItems"]
  pub unsafe fn _listing_page_items(
    &self
  ) -> [crate::native::client::ui::agent::agent_item_search_members::ListingItem; 100] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LISTING_PAGE_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _listingPageItems"]
  pub unsafe fn set__listing_page_items(
    &mut self,
    value: [crate::native::client::ui::agent::agent_item_search_members::ListingItem; 100]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_LISTING_PAGE_ITEMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: AgentInterface.AddonId"]
  pub const BASE_AGENT_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentInterface.AddonId"]
  pub unsafe fn base_agent_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub const BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub unsafe fn base_agent_interface_atk_event_interface_ptr(
    &self
  ) -> *const crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub const BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub const BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub unsafe fn base_agent_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub const BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub unsafe fn base_agent_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_interface_members::AgentInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ChangeEventInterface.NextInterface"]
  pub const BASE_CHANGE_EVENT_INTERFACE_NEXT_INTERFACE_OFFSET: usize = 48;
  #[doc = "source-name: ChangeEventInterface.NextInterface"]
  pub unsafe fn base_change_event_interface_next_interface_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::config_base_members::ChangeEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_NEXT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ChangeEventInterface.Owner"]
  pub const BASE_CHANGE_EVENT_INTERFACE_OWNER_OFFSET: usize = 56;
  #[doc = "source-name: ChangeEventInterface.Owner"]
  pub unsafe fn base_change_event_interface_owner_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::ConfigBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_OWNER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemSearch {
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]
  pub const BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 40;
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]  pub unsafe fn base_change_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::common::configuration::config_base_members::change_event_interface_members::ChangeEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
