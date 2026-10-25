// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentEmjVoiceCharacter {
  pub __storage: [u8; 144]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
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
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: AttireAddon"]
  pub const ATTIRE_ADDON_OFFSET: usize = 44;
  #[doc = "source-name: AttireAddon"]
  pub unsafe fn attire_addon(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTIRE_ADDON_OFFSET).cast())
  }
  #[doc = "source-name: AttireAddon"]
  pub unsafe fn set_attire_addon(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATTIRE_ADDON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: CharacterPages"]
  pub const CHARACTER_PAGES_OFFSET: usize = 68;
  #[doc = "source-name: CharacterPages"]
  pub unsafe fn character_pages(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_PAGES_OFFSET).cast())
  }
  #[doc = "source-name: CharacterPages"]
  pub unsafe fn set_character_pages(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHARACTER_PAGES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: CurrentCharacterPage"]
  pub const CURRENT_CHARACTER_PAGE_OFFSET: usize = 64;
  #[doc = "source-name: CurrentCharacterPage"]
  pub unsafe fn current_character_page(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_CHARACTER_PAGE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentCharacterPage"]
  pub unsafe fn set_current_character_page(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_CHARACTER_PAGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: HighlightedEmjVoiceNpc"]
  pub const HIGHLIGHTED_EMJ_VOICE_NPC_OFFSET: usize = 72;
  #[doc = "source-name: HighlightedEmjVoiceNpc"]
  pub unsafe fn highlighted_emj_voice_npc(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HIGHLIGHTED_EMJ_VOICE_NPC_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HighlightedEmjVoiceNpc"]
  pub unsafe fn set_highlighted_emj_voice_npc(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HIGHLIGHTED_EMJ_VOICE_NPC_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: SelectedAttire"]
  pub const SELECTED_ATTIRE_OFFSET: usize = 80;
  #[doc = "source-name: SelectedAttire"]
  pub unsafe fn selected_attire(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ATTIRE_OFFSET).cast())
  }
  #[doc = "source-name: SelectedAttire"]
  pub unsafe fn set_selected_attire(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ATTIRE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: SelectedAttires"]
  pub const SELECTED_ATTIRES_OFFSET: usize = 88;
  #[doc = "source-name: SelectedAttires"]
  pub unsafe fn selected_attires(&self) -> crate::native::std::StdVector__uint {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ATTIRES_OFFSET).cast())
  }
  #[doc = "source-name: SelectedAttires"]
  pub unsafe fn set_selected_attires(&mut self, value: crate::native::std::StdVector__uint) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ATTIRES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: SelectedCostumeRows"]
  pub const SELECTED_COSTUME_ROWS_OFFSET: usize = 112;
  #[doc = "source-name: SelectedCostumeRows"]
  pub unsafe fn selected_costume_rows(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentemjvoicecharacter_emjcostume {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_COSTUME_ROWS_OFFSET).cast())
  }
  #[doc = "source-name: SelectedCostumeRows"]
  pub unsafe fn set_selected_costume_rows(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentemjvoicecharacter_emjcostume
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_COSTUME_ROWS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: SelectedEmjVoiceNpc"]
  pub const SELECTED_EMJ_VOICE_NPC_OFFSET: usize = 76;
  #[doc = "source-name: SelectedEmjVoiceNpc"]
  pub unsafe fn selected_emj_voice_npc(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_EMJ_VOICE_NPC_OFFSET).cast())
  }
  #[doc = "source-name: SelectedEmjVoiceNpc"]
  pub unsafe fn set_selected_emj_voice_npc(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_EMJ_VOICE_NPC_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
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
impl AgentEmjVoiceCharacter {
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
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: Unk2A"]
  pub const UNK2A_OFFSET: usize = 42;
  #[doc = "source-name: Unk2A"]
  pub unsafe fn unk2a(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2A_OFFSET).cast())
  }
  #[doc = "source-name: Unk2A"]
  pub unsafe fn set_unk2a(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2A_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: Unk2B"]
  pub const UNK2B_OFFSET: usize = 43;
  #[doc = "source-name: Unk2B"]
  pub unsafe fn unk2b(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2B_OFFSET).cast())
  }
  #[doc = "source-name: Unk2B"]
  pub unsafe fn set_unk2b(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2B_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: Unk30"]
  pub const UNK30_OFFSET: usize = 48;
  #[doc = "source-name: Unk30"]
  pub unsafe fn unk30(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK30_OFFSET).cast())
  }
  #[doc = "source-name: Unk30"]
  pub unsafe fn set_unk30(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK30_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: Unk34"]
  pub const UNK34_OFFSET: usize = 52;
  #[doc = "source-name: Unk34"]
  pub unsafe fn unk34(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK34_OFFSET).cast())
  }
  #[doc = "source-name: Unk34"]
  pub unsafe fn set_unk34(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK34_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: Unk54"]
  pub const UNK54_OFFSET: usize = 84;
  #[doc = "source-name: Unk54"]
  pub unsafe fn unk54(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK54_OFFSET).cast())
  }
  #[doc = "source-name: Unk54"]
  pub unsafe fn set_unk54(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK54_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
  #[doc = "source-name: VoLine"]
  pub const VO_LINE_OFFSET: usize = 56;
  #[doc = "source-name: VoLine"]
  pub unsafe fn vo_line(&self) -> *mut crate::native::client::sound::SoundData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VO_LINE_OFFSET).cast())
  }
  #[doc = "source-name: VoLine"]
  pub unsafe fn set_vo_line(&mut self, value: *mut crate::native::client::sound::SoundData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VO_LINE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentEmjVoiceCharacter {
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
impl AgentEmjVoiceCharacter {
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
impl AgentEmjVoiceCharacter {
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
impl AgentEmjVoiceCharacter {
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
impl AgentEmjVoiceCharacter {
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
