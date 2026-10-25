// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct AtkUnitList {
  pub __storage: [u8; 2064]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitList {
  #[doc = "source-name: Count"]
  pub const COUNT_OFFSET: usize = 2056;
  #[doc = "source-name: Count"]
  pub unsafe fn count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COUNT_OFFSET).cast())
  }
  #[doc = "source-name: Count"]
  pub unsafe fn set_count(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitList {
  #[doc = "source-name: _entries"]
  pub const _ENTRIES_OFFSET: usize = 8;
  #[doc = "source-name: _entries"]
  pub unsafe fn _entries(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkunitbase; 256] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: _entries"]
  pub unsafe fn set__entries(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkunitbase; 256]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ENTRIES_OFFSET).cast(), value);
  }
}
