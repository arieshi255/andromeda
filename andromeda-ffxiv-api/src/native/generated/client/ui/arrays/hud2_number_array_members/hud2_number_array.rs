// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct Hud2ColorNumberArray {
  pub __storage: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2ColorNumberArray {
  #[doc = "source-name: A"]
  pub const A_OFFSET: usize = 0;
  #[doc = "source-name: A"]
  pub unsafe fn a(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::A_OFFSET).cast())
  }
  #[doc = "source-name: A"]
  pub unsafe fn set_a(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::A_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2ColorNumberArray {
  #[doc = "source-name: B"]
  pub const B_OFFSET: usize = 1;
  #[doc = "source-name: B"]
  pub unsafe fn b(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::B_OFFSET).cast())
  }
  #[doc = "source-name: B"]
  pub unsafe fn set_b(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::B_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2ColorNumberArray {
  #[doc = "source-name: G"]
  pub const G_OFFSET: usize = 2;
  #[doc = "source-name: G"]
  pub unsafe fn g(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::G_OFFSET).cast())
  }
  #[doc = "source-name: G"]
  pub unsafe fn set_g(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::G_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2ColorNumberArray {
  #[doc = "source-name: R"]
  pub const R_OFFSET: usize = 3;
  #[doc = "source-name: R"]
  pub unsafe fn r(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::R_OFFSET).cast())
  }
  #[doc = "source-name: R"]
  pub unsafe fn set_r(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::R_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2ColorNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 1] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 1]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
