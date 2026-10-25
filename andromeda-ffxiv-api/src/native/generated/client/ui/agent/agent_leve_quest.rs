// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentLeveQuest {
  pub __storage: [u8; 208]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLeveQuest {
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
impl AgentLeveQuest {
  #[doc = "source-name: ContextMenuSelectedRewardIndex"]
  pub const CONTEXT_MENU_SELECTED_REWARD_INDEX_OFFSET: usize = 76;
  #[doc = "source-name: ContextMenuSelectedRewardIndex"]
  pub unsafe fn context_menu_selected_reward_index(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTEXT_MENU_SELECTED_REWARD_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContextMenuSelectedRewardIndex"]
  pub unsafe fn set_context_menu_selected_reward_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_MENU_SELECTED_REWARD_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLeveQuest {
  #[doc = "source-name: LeveQuestName"]
  pub const LEVE_QUEST_NAME_OFFSET: usize = 88;
  #[doc = "source-name: LeveQuestName"]
  pub unsafe fn leve_quest_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVE_QUEST_NAME_OFFSET).cast())
  }
  #[doc = "source-name: LeveQuestName"]
  pub unsafe fn set_leve_quest_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LEVE_QUEST_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLeveQuest {
  #[doc = "source-name: LeveRowId"]
  pub const LEVE_ROW_ID_OFFSET: usize = 80;
  #[doc = "source-name: LeveRowId"]
  pub unsafe fn leve_row_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVE_ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: LeveRowId"]
  pub unsafe fn set_leve_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVE_ROW_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLeveQuest {
  #[doc = "source-name: RewardItems"]
  pub const REWARD_ITEMS_OFFSET: usize = 48;
  #[doc = "source-name: RewardItems"]
  pub unsafe fn reward_items(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_questrewarditem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REWARD_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: RewardItems"]
  pub unsafe fn set_reward_items(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_questrewarditem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REWARD_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLeveQuest {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_leve_quest_members::AgentLeveQuestVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_leve_quest_members::AgentLeveQuestVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLeveQuest {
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
impl AgentLeveQuest {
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
impl AgentLeveQuest {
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
impl AgentLeveQuest {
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
impl AgentLeveQuest {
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
#[repr(C, align(4))]
pub struct QuestRewardItem {
  pub __pad_0: [u8; 12],
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Amount"]
  pub amount: i32,
  #[doc = "source-name: Stain0Id"]
  pub stain0_id: u8,
  pub __tail: [u8; 3]
}
