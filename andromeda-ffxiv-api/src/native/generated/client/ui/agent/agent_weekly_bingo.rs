// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentWeeklyBingo {
  pub __storage: [u8; 704]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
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
impl AgentWeeklyBingo {
  #[doc = "source-name: ContextMenuSelectedItemId"]
  pub const CONTEXT_MENU_SELECTED_ITEM_ID_OFFSET: usize = 116;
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
impl AgentWeeklyBingo {
  #[doc = "source-name: IsOrderDataSheetReady"]
  pub const IS_ORDER_DATA_SHEET_READY_OFFSET: usize = 88;
  #[doc = "source-name: IsOrderDataSheetReady"]
  pub unsafe fn is_order_data_sheet_ready(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_ORDER_DATA_SHEET_READY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsOrderDataSheetReady"]
  pub unsafe fn set_is_order_data_sheet_ready(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_ORDER_DATA_SHEET_READY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
  #[doc = "source-name: IsRewardDataSheetReady"]
  pub const IS_REWARD_DATA_SHEET_READY_OFFSET: usize = 89;
  #[doc = "source-name: IsRewardDataSheetReady"]
  pub unsafe fn is_reward_data_sheet_ready(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_REWARD_DATA_SHEET_READY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsRewardDataSheetReady"]
  pub unsafe fn set_is_reward_data_sheet_ready(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_REWARD_DATA_SHEET_READY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
  #[doc = "source-name: IsTextSheetReady"]
  pub const IS_TEXT_SHEET_READY_OFFSET: usize = 90;
  #[doc = "source-name: IsTextSheetReady"]
  pub unsafe fn is_text_sheet_ready(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_TEXT_SHEET_READY_OFFSET).cast())
  }
  #[doc = "source-name: IsTextSheetReady"]
  pub unsafe fn set_is_text_sheet_ready(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_TEXT_SHEET_READY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
  #[doc = "source-name: WeeklyBingoOrderDataSheet"]
  pub const WEEKLY_BINGO_ORDER_DATA_SHEET_OFFSET: usize = 40;
  #[doc = "source-name: WeeklyBingoOrderDataSheet"]
  pub unsafe fn weekly_bingo_order_data_sheet(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WEEKLY_BINGO_ORDER_DATA_SHEET_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WeeklyBingoOrderDataSheet"]
  pub unsafe fn set_weekly_bingo_order_data_sheet(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WEEKLY_BINGO_ORDER_DATA_SHEET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
  #[doc = "source-name: WeeklyBingoOrderDataSheetWaiter"]
  pub const WEEKLY_BINGO_ORDER_DATA_SHEET_WAITER_OFFSET: usize = 48;
  #[doc = "source-name: WeeklyBingoOrderDataSheetWaiter"]
  pub unsafe fn weekly_bingo_order_data_sheet_waiter(
    &self
  ) -> *mut crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WEEKLY_BINGO_ORDER_DATA_SHEET_WAITER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WeeklyBingoOrderDataSheetWaiter"]
  pub unsafe fn set_weekly_bingo_order_data_sheet_waiter(
    &mut self,
    value: *mut crate::native::common::component::excel::ExcelSheetWaiter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WEEKLY_BINGO_ORDER_DATA_SHEET_WAITER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
  #[doc = "source-name: WeeklyBingoRewardDataSheet"]
  pub const WEEKLY_BINGO_REWARD_DATA_SHEET_OFFSET: usize = 56;
  #[doc = "source-name: WeeklyBingoRewardDataSheet"]
  pub unsafe fn weekly_bingo_reward_data_sheet(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WEEKLY_BINGO_REWARD_DATA_SHEET_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WeeklyBingoRewardDataSheet"]
  pub unsafe fn set_weekly_bingo_reward_data_sheet(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WEEKLY_BINGO_REWARD_DATA_SHEET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
  #[doc = "source-name: WeeklyBingoRewardDataSheetWaiter"]
  pub const WEEKLY_BINGO_REWARD_DATA_SHEET_WAITER_OFFSET: usize = 64;
  #[doc = "source-name: WeeklyBingoRewardDataSheetWaiter"]
  pub unsafe fn weekly_bingo_reward_data_sheet_waiter(
    &self
  ) -> *mut crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WEEKLY_BINGO_REWARD_DATA_SHEET_WAITER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WeeklyBingoRewardDataSheetWaiter"]
  pub unsafe fn set_weekly_bingo_reward_data_sheet_waiter(
    &mut self,
    value: *mut crate::native::common::component::excel::ExcelSheetWaiter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WEEKLY_BINGO_REWARD_DATA_SHEET_WAITER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
  #[doc = "source-name: WeeklyBingoTextSheet"]
  pub const WEEKLY_BINGO_TEXT_SHEET_OFFSET: usize = 72;
  #[doc = "source-name: WeeklyBingoTextSheet"]
  pub unsafe fn weekly_bingo_text_sheet(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEEKLY_BINGO_TEXT_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: WeeklyBingoTextSheet"]
  pub unsafe fn set_weekly_bingo_text_sheet(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WEEKLY_BINGO_TEXT_SHEET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
  #[doc = "source-name: WeeklyBingoTextSheetWaiter"]
  pub const WEEKLY_BINGO_TEXT_SHEET_WAITER_OFFSET: usize = 80;
  #[doc = "source-name: WeeklyBingoTextSheetWaiter"]
  pub unsafe fn weekly_bingo_text_sheet_waiter(
    &self
  ) -> *mut crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WEEKLY_BINGO_TEXT_SHEET_WAITER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WeeklyBingoTextSheetWaiter"]
  pub unsafe fn set_weekly_bingo_text_sheet_waiter(
    &mut self,
    value: *mut crate::native::common::component::excel::ExcelSheetWaiter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WEEKLY_BINGO_TEXT_SHEET_WAITER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
  #[doc = "source-name: _addonStrings"]
  pub const _ADDON_STRINGS_OFFSET: usize = 216;
  #[doc = "source-name: _addonStrings"]
  pub unsafe fn _addon_strings(&self) -> [*const core::ffi::c_char; 13] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ADDON_STRINGS_OFFSET).cast())
  }
  #[doc = "source-name: _addonStrings"]
  pub unsafe fn set__addon_strings(&mut self, value: [*const core::ffi::c_char; 13]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_ADDON_STRINGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
  #[doc = "source-name: _orderDataRowIds"]
  pub const _ORDER_DATA_ROW_IDS_OFFSET: usize = 124;
  #[doc = "source-name: _orderDataRowIds"]
  pub unsafe fn _order_data_row_ids(&self) -> [u16; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ORDER_DATA_ROW_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _orderDataRowIds"]
  pub unsafe fn set__order_data_row_ids(&mut self, value: [u16; 16]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_ORDER_DATA_ROW_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
  #[doc = "source-name: _stickerAppliedSlots"]
  pub const _STICKER_APPLIED_SLOTS_OFFSET: usize = 160;
  #[doc = "source-name: _stickerAppliedSlots"]
  pub unsafe fn _sticker_applied_slots(&self) -> [u8; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STICKER_APPLIED_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: _stickerAppliedSlots"]
  pub unsafe fn set__sticker_applied_slots(&mut self, value: [u8; 16]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_STICKER_APPLIED_SLOTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWeeklyBingo {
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
impl AgentWeeklyBingo {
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
impl AgentWeeklyBingo {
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
impl AgentWeeklyBingo {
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
impl AgentWeeklyBingo {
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
