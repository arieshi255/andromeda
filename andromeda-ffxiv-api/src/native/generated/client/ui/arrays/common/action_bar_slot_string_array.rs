// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ActionBarSlotStringArray {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotStringArray {
  #[doc = "source-name: ActionKeybind"]
  pub const ACTION_KEYBIND_OFFSET: usize = 16;
  #[doc = "source-name: ActionKeybind"]
  pub unsafe fn action_keybind(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_KEYBIND_OFFSET).cast())
  }
  #[doc = "source-name: ActionKeybind"]
  pub unsafe fn set_action_keybind(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTION_KEYBIND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotStringArray {
  #[doc = "source-name: ActionStacksize"]
  pub const ACTION_STACKSIZE_OFFSET: usize = 8;
  #[doc = "source-name: ActionStacksize"]
  pub unsafe fn action_stacksize(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_STACKSIZE_OFFSET).cast())
  }
  #[doc = "source-name: ActionStacksize"]
  pub unsafe fn set_action_stacksize(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTION_STACKSIZE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotStringArray {
  #[doc = "source-name: ActionTooltip"]
  pub const ACTION_TOOLTIP_OFFSET: usize = 0;
  #[doc = "source-name: ActionTooltip"]
  pub unsafe fn action_tooltip(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_TOOLTIP_OFFSET).cast())
  }
  #[doc = "source-name: ActionTooltip"]
  pub unsafe fn set_action_tooltip(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTION_TOOLTIP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 3]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
