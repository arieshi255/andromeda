// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Matrix2x2 {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix2x2 {
  #[doc = "source-name: M11"]
  pub const M11_OFFSET: usize = 0;
  #[doc = "source-name: M11"]
  pub unsafe fn m11(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M11_OFFSET).cast())
  }
  #[doc = "source-name: M11"]
  pub unsafe fn set_m11(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M11_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix2x2 {
  #[doc = "source-name: M12"]
  pub const M12_OFFSET: usize = 4;
  #[doc = "source-name: M12"]
  pub unsafe fn m12(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M12_OFFSET).cast())
  }
  #[doc = "source-name: M12"]
  pub unsafe fn set_m12(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M12_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix2x2 {
  #[doc = "source-name: M21"]
  pub const M21_OFFSET: usize = 8;
  #[doc = "source-name: M21"]
  pub unsafe fn m21(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M21_OFFSET).cast())
  }
  #[doc = "source-name: M21"]
  pub unsafe fn set_m21(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M21_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix2x2 {
  #[doc = "source-name: M22"]
  pub const M22_OFFSET: usize = 12;
  #[doc = "source-name: M22"]
  pub unsafe fn m22(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M22_OFFSET).cast())
  }
  #[doc = "source-name: M22"]
  pub unsafe fn set_m22(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M22_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix2x2 {
  #[doc = "source-name: _matrix"]
  pub const _MATRIX_OFFSET: usize = 0;
  #[doc = "source-name: _matrix"]
  pub unsafe fn _matrix(&self) -> [f32; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MATRIX_OFFSET).cast())
  }
  #[doc = "source-name: _matrix"]
  pub unsafe fn set__matrix(&mut self, value: [f32; 4]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MATRIX_OFFSET).cast(), value);
  }
}
