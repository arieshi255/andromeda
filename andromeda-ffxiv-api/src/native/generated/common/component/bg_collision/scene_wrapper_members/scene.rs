// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ColliderList {
  pub __storage: [u8; 132]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColliderList {
  #[doc = "source-name: Count"]
  pub const COUNT_OFFSET: usize = 128;
  #[doc = "source-name: Count"]
  pub unsafe fn count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COUNT_OFFSET).cast())
  }
  #[doc = "source-name: Count"]
  pub unsafe fn set_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColliderList {
  #[doc = "source-name: _colliders"]
  pub const _COLLIDERS_OFFSET: usize = 0;
  #[doc = "source-name: _colliders"]
  pub unsafe fn _colliders(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_common_component_bgcollision_collider; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_COLLIDERS_OFFSET).cast())
  }
  #[doc = "source-name: _colliders"]
  pub unsafe fn set__colliders(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_common_component_bgcollision_collider; 16]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_COLLIDERS_OFFSET).cast(), value);
  }
}
