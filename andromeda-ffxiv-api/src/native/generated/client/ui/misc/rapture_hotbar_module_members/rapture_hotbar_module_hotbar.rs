// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct Hotbar {
  pub __storage: [u8; 3712]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hotbar {
  #[doc = "source-name: _slots"]
  pub const _SLOTS_OFFSET: usize = 0;
  #[doc = "source-name: _slots"]
  pub unsafe fn _slots(&self) -> [crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: _slots"]
  pub unsafe fn set__slots(
    &mut self,
    value: [crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot; 16]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SLOTS_OFFSET).cast(), value);
  }
}
