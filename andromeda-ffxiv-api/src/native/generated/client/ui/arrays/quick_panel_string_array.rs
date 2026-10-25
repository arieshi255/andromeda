// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct QuickPanelStringArray {
  pub __storage: [u8; 600]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 75] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 75]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelStringArray {
  #[doc = "source-name: _slots"]
  pub const _SLOTS_OFFSET: usize = 0;
  #[doc = "source-name: _slots"]
  pub unsafe fn _slots(&self) -> [crate::native::client::ui::arrays::common::ActionBarSlotStringArray; 25] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: _slots"]
  pub unsafe fn set__slots(
    &mut self,
    value: [crate::native::client::ui::arrays::common::ActionBarSlotStringArray; 25]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SLOTS_OFFSET).cast(), value);
  }
}
