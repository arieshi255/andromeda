// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShroudStackSimple {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShroudStackSimple {
  #[doc = "source-name: Container"]
  pub const CONTAINER_OFFSET: usize = 4;
  #[doc = "source-name: Container"]
  pub unsafe fn container(&self) -> *mut crate::native::component::gui::AtkComponentBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: Container"]
  pub unsafe fn set_container(&mut self, value: *mut crate::native::component::gui::AtkComponentBase) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTAINER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShroudStackSimple {
  #[doc = "source-name: Glow"]
  pub const GLOW_OFFSET: usize = 20;
  #[doc = "source-name: Glow"]
  pub unsafe fn glow(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GLOW_OFFSET).cast())
  }
  #[doc = "source-name: Glow"]
  pub unsafe fn set_glow(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GLOW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShroudStackSimple {
  #[doc = "source-name: GlowContainer"]
  pub const GLOW_CONTAINER_OFFSET: usize = 12;
  #[doc = "source-name: GlowContainer"]
  pub unsafe fn glow_container(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GLOW_CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: GlowContainer"]
  pub unsafe fn set_glow_container(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GLOW_CONTAINER_OFFSET).cast(),
      value
    );
  }
}
