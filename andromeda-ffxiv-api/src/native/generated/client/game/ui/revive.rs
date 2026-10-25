// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Revive {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Revive {
  #[doc = "source-name: AtkEventInterface"]
  pub const ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn atk_event_interface(
    &self
  ) -> crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn set_atk_event_interface(
    &mut self,
    value: crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Revive {
  #[doc = "source-name: FeastMedalsCurrent"]
  pub const FEAST_MEDALS_CURRENT_OFFSET: usize = 36;
  #[doc = "source-name: FeastMedalsCurrent"]
  pub unsafe fn feast_medals_current(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FEAST_MEDALS_CURRENT_OFFSET).cast())
  }
  #[doc = "source-name: FeastMedalsCurrent"]
  pub unsafe fn set_feast_medals_current(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FEAST_MEDALS_CURRENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Revive {
  #[doc = "source-name: FeastMedalsPrevious"]
  pub const FEAST_MEDALS_PREVIOUS_OFFSET: usize = 32;
  #[doc = "source-name: FeastMedalsPrevious"]
  pub unsafe fn feast_medals_previous(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FEAST_MEDALS_PREVIOUS_OFFSET).cast())
  }
  #[doc = "source-name: FeastMedalsPrevious"]
  pub unsafe fn set_feast_medals_previous(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FEAST_MEDALS_PREVIOUS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Revive {
  #[doc = "source-name: ReviveState"]
  pub const REVIVE_STATE_OFFSET: usize = 36;
  #[doc = "source-name: ReviveState"]
  pub unsafe fn revive_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REVIVE_STATE_OFFSET).cast())
  }
  #[doc = "source-name: ReviveState"]
  pub unsafe fn set_revive_state(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REVIVE_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Revive {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 16;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> crate::native::client::game::ui::ReviveState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: crate::native::client::game::ui::ReviveState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Revive {
  #[doc = "source-name: Timer"]
  pub const TIMER_OFFSET: usize = 20;
  #[doc = "source-name: Timer"]
  pub unsafe fn timer(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIMER_OFFSET).cast())
  }
  #[doc = "source-name: Timer"]
  pub unsafe fn set_timer(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TIMER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Revive {
  #[doc = "source-name: Unk18"]
  pub const UNK18_OFFSET: usize = 24;
  #[doc = "source-name: Unk18"]
  pub unsafe fn unk18(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK18_OFFSET).cast())
  }
  #[doc = "source-name: Unk18"]
  pub unsafe fn set_unk18(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK18_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Revive {
  #[doc = "source-name: Unk1C"]
  pub const UNK1C_OFFSET: usize = 28;
  #[doc = "source-name: Unk1C"]
  pub unsafe fn unk1c(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1C_OFFSET).cast())
  }
  #[doc = "source-name: Unk1C"]
  pub unsafe fn set_unk1c(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Revive {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::ui::revive_members::ReviveVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::ui::revive_members::ReviveVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Revive {
  #[doc = "source-name: AtkEventInterface.VirtualTable"]
  pub const BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface.VirtualTable"]  pub unsafe fn base_atk_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_module_interface_members::atk_event_interface_members::AtkEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ReviveState(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReviveState {
  #[doc = "source-name: Alive"]
  pub const ALIVE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReviveState {
  #[doc = "source-name: Dying"]
  pub const DYING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReviveState {
  #[doc = "source-name: Revivable"]
  pub const REVIVABLE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReviveState {
  #[doc = "source-name: Reviving"]
  pub const REVIVING: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReviveState {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
