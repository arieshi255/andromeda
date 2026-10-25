// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkDialogue {
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDialogue {
  #[doc = "source-name: AtkEventListener"]
  pub const ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn atk_event_listener(&self) -> crate::native::component::gui::AtkEventListener {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn set_atk_event_listener(&mut self, value: crate::native::component::gui::AtkEventListener) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDialogue {
  #[doc = "source-name: AtkStage"]
  pub const ATK_STAGE_OFFSET: usize = 24;
  #[doc = "source-name: AtkStage"]
  pub unsafe fn atk_stage(&self) -> *mut crate::native::component::gui::AtkStage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_STAGE_OFFSET).cast())
  }
  #[doc = "source-name: AtkStage"]
  pub unsafe fn set_atk_stage(&mut self, value: *mut crate::native::component::gui::AtkStage) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATK_STAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDialogue {
  #[doc = "source-name: Unk34"]
  pub const UNK34_OFFSET: usize = 52;
  #[doc = "source-name: Unk34"]
  pub unsafe fn unk34(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK34_OFFSET).cast())
  }
  #[doc = "source-name: Unk34"]
  pub unsafe fn set_unk34(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK34_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDialogue {
  #[doc = "source-name: Unk35"]
  pub const UNK35_OFFSET: usize = 53;
  #[doc = "source-name: Unk35"]
  pub unsafe fn unk35(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK35_OFFSET).cast())
  }
  #[doc = "source-name: Unk35"]
  pub unsafe fn set_unk35(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK35_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDialogue {
  #[doc = "source-name: UnkAtkUnitBase"]
  pub const UNK_ATK_UNIT_BASE_OFFSET: usize = 32;
  #[doc = "source-name: UnkAtkUnitBase"]
  pub unsafe fn unk_atk_unit_base(&self) -> *mut crate::native::component::gui::AtkUnitBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_ATK_UNIT_BASE_OFFSET).cast())
  }
  #[doc = "source-name: UnkAtkUnitBase"]
  pub unsafe fn set_unk_atk_unit_base(&mut self, value: *mut crate::native::component::gui::AtkUnitBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_ATK_UNIT_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDialogue {
  #[doc = "source-name: UnkAtkValue"]
  pub const UNK_ATK_VALUE_OFFSET: usize = 8;
  #[doc = "source-name: UnkAtkValue"]
  pub unsafe fn unk_atk_value(&self) -> crate::native::component::gui::AtkValue {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_ATK_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: UnkAtkValue"]
  pub unsafe fn set_unk_atk_value(&mut self, value: crate::native::component::gui::AtkValue) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_ATK_VALUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDialogue {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_dialogue_members::AtkDialogueVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_dialogue_members::AtkDialogueVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDialogue {
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub const BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub unsafe fn base_atk_event_listener_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_event_listener_members::AtkEventListenerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
