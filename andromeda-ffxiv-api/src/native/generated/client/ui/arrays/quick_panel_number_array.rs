// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct QuickPanelNumberArray {
  pub __storage: [u8; 1712]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelNumberArray {
  #[doc = "source-name: ActiveTab"]
  pub const ACTIVE_TAB_OFFSET: usize = 8;
  #[doc = "source-name: ActiveTab"]
  pub unsafe fn active_tab(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_TAB_OFFSET).cast())
  }
  #[doc = "source-name: ActiveTab"]
  pub unsafe fn set_active_tab(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACTIVE_TAB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelNumberArray {
  #[doc = "source-name: CommandPanelTint"]
  pub const COMMAND_PANEL_TINT_OFFSET: usize = 4;
  #[doc = "source-name: CommandPanelTint"]
  pub unsafe fn command_panel_tint(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMMAND_PANEL_TINT_OFFSET).cast())
  }
  #[doc = "source-name: CommandPanelTint"]
  pub unsafe fn set_command_panel_tint(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMMAND_PANEL_TINT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelNumberArray {
  #[doc = "source-name: MouseRestrictions"]
  pub const MOUSE_RESTRICTIONS_OFFSET: usize = 0;
  #[doc = "source-name: MouseRestrictions"]
  pub unsafe fn mouse_restrictions(
    &self
  ) -> crate::native::client::ui::arrays::quick_panel_number_array_members::MouseRestrictionFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUSE_RESTRICTIONS_OFFSET).cast())
  }
  #[doc = "source-name: MouseRestrictions"]
  pub unsafe fn set_mouse_restrictions(
    &mut self,
    value: crate::native::client::ui::arrays::quick_panel_number_array_members::MouseRestrictionFlags
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOUSE_RESTRICTIONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 428] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 428]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelNumberArray {
  #[doc = "source-name: _slots"]
  pub const _SLOTS_OFFSET: usize = 12;
  #[doc = "source-name: _slots"]
  pub unsafe fn _slots(&self) -> [crate::native::client::ui::arrays::common::ActionBarSlotNumberArray; 25] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: _slots"]
  pub unsafe fn set__slots(
    &mut self,
    value: [crate::native::client::ui::arrays::common::ActionBarSlotNumberArray; 25]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SLOTS_OFFSET).cast(), value);
  }
}
