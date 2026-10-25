// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkSimpleTweenHolder {
  pub __storage: [u8; 16392]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTweenHolder {
  #[doc = "source-name: NextId"]
  pub const NEXT_ID_OFFSET: usize = 16384;
  #[doc = "source-name: NextId"]
  pub unsafe fn next_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEXT_ID_OFFSET).cast())
  }
  #[doc = "source-name: NextId"]
  pub unsafe fn set_next_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NEXT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTweenHolder {
  #[doc = "source-name: _list"]
  pub const _LIST_OFFSET: usize = 0;
  #[doc = "source-name: _list"]
  pub unsafe fn _list(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atksimpletween; 2048] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LIST_OFFSET).cast())
  }
  #[doc = "source-name: _list"]
  pub unsafe fn set__list(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atksimpletween; 2048]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_LIST_OFFSET).cast(), value);
  }
}
