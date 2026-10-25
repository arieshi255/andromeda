// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CabinetWithdrawData {
  pub __storage: [u8; 472]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CabinetWithdrawData {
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
impl CabinetWithdrawData {
  #[doc = "source-name: AvailableItems"]
  pub const AVAILABLE_ITEMS_OFFSET: usize = 192;
  #[doc = "source-name: AvailableItems"]
  pub unsafe fn available_items(&self) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentcabinetwithdraw_cabinetwithdrawdata_availableitemdetail{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AVAILABLE_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: AvailableItems"]
  pub unsafe fn set_available_items(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentcabinetwithdraw_cabinetwithdrawdata_availableitemdetail
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AVAILABLE_ITEMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CabinetWithdrawData {
  #[doc = "source-name: CabinetCategories"]
  pub const CABINET_CATEGORIES_OFFSET: usize = 168;
  #[doc = "source-name: CabinetCategories"]
  pub unsafe fn cabinet_categories(&self) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentcabinetwithdraw_cabinetwithdrawdata_cabinetcategorydetail{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CABINET_CATEGORIES_OFFSET).cast())
  }
  #[doc = "source-name: CabinetCategories"]
  pub unsafe fn set_cabinet_categories(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentcabinetwithdraw_cabinetwithdrawdata_cabinetcategorydetail
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CABINET_CATEGORIES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CabinetWithdrawData {
  #[doc = "source-name: ContextMenuSelectedItemCabinetRowId"]
  pub const CONTEXT_MENU_SELECTED_ITEM_CABINET_ROW_ID_OFFSET: usize = 464;
  #[doc = "source-name: ContextMenuSelectedItemCabinetRowId"]
  pub unsafe fn context_menu_selected_item_cabinet_row_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTEXT_MENU_SELECTED_ITEM_CABINET_ROW_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContextMenuSelectedItemCabinetRowId"]
  pub unsafe fn set_context_menu_selected_item_cabinet_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_MENU_SELECTED_ITEM_CABINET_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CabinetWithdrawData {
  #[doc = "source-name: ContextMenuSelectedItemId"]
  pub const CONTEXT_MENU_SELECTED_ITEM_ID_OFFSET: usize = 452;
  #[doc = "source-name: ContextMenuSelectedItemId"]
  pub unsafe fn context_menu_selected_item_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTEXT_MENU_SELECTED_ITEM_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContextMenuSelectedItemId"]
  pub unsafe fn set_context_menu_selected_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_MENU_SELECTED_ITEM_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CabinetWithdrawData {
  #[doc = "source-name: CurrentCategoryItems"]
  pub const CURRENT_CATEGORY_ITEMS_OFFSET: usize = 424;
  #[doc = "source-name: CurrentCategoryItems"]
  pub unsafe fn current_category_items(&self) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentcabinetwithdraw_cabinetwithdrawdata_currentcategoryitemdetail{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_CATEGORY_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: CurrentCategoryItems"]
  pub unsafe fn set_current_category_items(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentcabinetwithdraw_cabinetwithdrawdata_currentcategoryitemdetail
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_CATEGORY_ITEMS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CabinetWithdrawData {
  #[doc = "source-name: CurrentCategorySelectedIndex"]
  pub const CURRENT_CATEGORY_SELECTED_INDEX_OFFSET: usize = 448;
  #[doc = "source-name: CurrentCategorySelectedIndex"]
  pub unsafe fn current_category_selected_index(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_CATEGORY_SELECTED_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentCategorySelectedIndex"]
  pub unsafe fn set_current_category_selected_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_CATEGORY_SELECTED_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CabinetWithdrawData {
  #[doc = "source-name: CurrentTabIndex"]
  pub const CURRENT_TAB_INDEX_OFFSET: usize = 216;
  #[doc = "source-name: CurrentTabIndex"]
  pub unsafe fn current_tab_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_TAB_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: CurrentTabIndex"]
  pub unsafe fn set_current_tab_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_TAB_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CabinetWithdrawData {
  #[doc = "source-name: SearchText"]
  pub const SEARCH_TEXT_OFFSET: usize = 48;
  #[doc = "source-name: SearchText"]
  pub unsafe fn search_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEARCH_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: SearchText"]
  pub unsafe fn set_search_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SEARCH_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CabinetWithdrawData {
  #[doc = "source-name: SheetWaiter"]
  pub const SHEET_WAITER_OFFSET: usize = 232;
  #[doc = "source-name: SheetWaiter"]
  pub unsafe fn sheet_waiter(&self) -> crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_WAITER_OFFSET).cast())
  }
  #[doc = "source-name: SheetWaiter"]
  pub unsafe fn set_sheet_waiter(&mut self, value: crate::native::common::component::excel::ExcelSheetWaiter) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_WAITER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CabinetWithdrawData {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CabinetWithdrawData {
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
impl CabinetWithdrawData {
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
impl CabinetWithdrawData {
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
impl CabinetWithdrawData {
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
impl CabinetWithdrawData {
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
