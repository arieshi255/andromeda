// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMiragePrismPrismItemDetail {
  pub __storage: [u8; 200]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismItemDetail {
  #[doc = "source-name: AgentItemDetailBase"]
  pub const AGENT_ITEM_DETAIL_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AgentItemDetailBase"]
  pub unsafe fn agent_item_detail_base(&self) -> crate::native::client::ui::agent::AgentItemDetailBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_ITEM_DETAIL_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AgentItemDetailBase"]
  pub unsafe fn set_agent_item_detail_base(&mut self, value: crate::native::client::ui::agent::AgentItemDetailBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AGENT_ITEM_DETAIL_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismItemDetail {
  #[doc = "source-name: ItemId"]
  pub const ITEM_ID_OFFSET: usize = 84;
  #[doc = "source-name: ItemId"]
  pub unsafe fn item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: ItemId"]
  pub unsafe fn set_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismItemDetail {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_mirage_prism_prism_item_detail_members::AgentMiragePrismPrismItemDetailVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_mirage_prism_prism_item_detail_members::AgentMiragePrismPrismItemDetailVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismItemDetail {
  #[doc = "source-name: AgentItemDetailBase.AddonId"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentItemDetailBase.AddonId"]
  pub unsafe fn base_agent_item_detail_base_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismItemDetail {
  #[doc = "source-name: AgentItemDetailBase.AgentInterface"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentItemDetailBase.AgentInterface"]
  pub unsafe fn base_agent_item_detail_base_agent_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::agent::AgentInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_AGENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismItemDetail {
  #[doc = "source-name: AgentItemDetailBase.OpenerEventInterface"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentItemDetailBase.OpenerEventInterface"]
  pub unsafe fn base_agent_item_detail_base_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismItemDetail {
  #[doc = "source-name: AgentItemDetailBase.UIModuleInterface"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentItemDetailBase.UIModuleInterface"]
  pub unsafe fn base_agent_item_detail_base_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismItemDetail {
  #[doc = "source-name: AgentItemDetailBase.VirtualTable"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentItemDetailBase.VirtualTable"]
  pub unsafe fn base_agent_item_detail_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_item_detail_base_members::AgentItemDetailBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
