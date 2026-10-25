// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Matrix4x4 {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix4x4 {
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
impl Matrix4x4 {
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
impl Matrix4x4 {
  #[doc = "source-name: M13"]
  pub const M13_OFFSET: usize = 8;
  #[doc = "source-name: M13"]
  pub unsafe fn m13(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M13_OFFSET).cast())
  }
  #[doc = "source-name: M13"]
  pub unsafe fn set_m13(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M13_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix4x4 {
  #[doc = "source-name: M14"]
  pub const M14_OFFSET: usize = 12;
  #[doc = "source-name: M14"]
  pub unsafe fn m14(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M14_OFFSET).cast())
  }
  #[doc = "source-name: M14"]
  pub unsafe fn set_m14(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M14_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix4x4 {
  #[doc = "source-name: M21"]
  pub const M21_OFFSET: usize = 16;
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
impl Matrix4x4 {
  #[doc = "source-name: M22"]
  pub const M22_OFFSET: usize = 20;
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
impl Matrix4x4 {
  #[doc = "source-name: M23"]
  pub const M23_OFFSET: usize = 24;
  #[doc = "source-name: M23"]
  pub unsafe fn m23(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M23_OFFSET).cast())
  }
  #[doc = "source-name: M23"]
  pub unsafe fn set_m23(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M23_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix4x4 {
  #[doc = "source-name: M24"]
  pub const M24_OFFSET: usize = 28;
  #[doc = "source-name: M24"]
  pub unsafe fn m24(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M24_OFFSET).cast())
  }
  #[doc = "source-name: M24"]
  pub unsafe fn set_m24(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M24_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix4x4 {
  #[doc = "source-name: M31"]
  pub const M31_OFFSET: usize = 32;
  #[doc = "source-name: M31"]
  pub unsafe fn m31(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M31_OFFSET).cast())
  }
  #[doc = "source-name: M31"]
  pub unsafe fn set_m31(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M31_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix4x4 {
  #[doc = "source-name: M32"]
  pub const M32_OFFSET: usize = 36;
  #[doc = "source-name: M32"]
  pub unsafe fn m32(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M32_OFFSET).cast())
  }
  #[doc = "source-name: M32"]
  pub unsafe fn set_m32(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M32_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix4x4 {
  #[doc = "source-name: M33"]
  pub const M33_OFFSET: usize = 40;
  #[doc = "source-name: M33"]
  pub unsafe fn m33(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M33_OFFSET).cast())
  }
  #[doc = "source-name: M33"]
  pub unsafe fn set_m33(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M33_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix4x4 {
  #[doc = "source-name: M34"]
  pub const M34_OFFSET: usize = 44;
  #[doc = "source-name: M34"]
  pub unsafe fn m34(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M34_OFFSET).cast())
  }
  #[doc = "source-name: M34"]
  pub unsafe fn set_m34(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M34_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix4x4 {
  #[doc = "source-name: M41"]
  pub const M41_OFFSET: usize = 48;
  #[doc = "source-name: M41"]
  pub unsafe fn m41(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M41_OFFSET).cast())
  }
  #[doc = "source-name: M41"]
  pub unsafe fn set_m41(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M41_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix4x4 {
  #[doc = "source-name: M42"]
  pub const M42_OFFSET: usize = 52;
  #[doc = "source-name: M42"]
  pub unsafe fn m42(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M42_OFFSET).cast())
  }
  #[doc = "source-name: M42"]
  pub unsafe fn set_m42(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M42_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix4x4 {
  #[doc = "source-name: M43"]
  pub const M43_OFFSET: usize = 56;
  #[doc = "source-name: M43"]
  pub unsafe fn m43(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M43_OFFSET).cast())
  }
  #[doc = "source-name: M43"]
  pub unsafe fn set_m43(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M43_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix4x4 {
  #[doc = "source-name: M44"]
  pub const M44_OFFSET: usize = 60;
  #[doc = "source-name: M44"]
  pub unsafe fn m44(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M44_OFFSET).cast())
  }
  #[doc = "source-name: M44"]
  pub unsafe fn set_m44(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M44_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Matrix4x4 {
  #[doc = "source-name: _matrix"]
  pub const _MATRIX_OFFSET: usize = 0;
  #[doc = "source-name: _matrix"]
  pub unsafe fn _matrix(&self) -> [f32; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MATRIX_OFFSET).cast())
  }
  #[doc = "source-name: _matrix"]
  pub unsafe fn set__matrix(&mut self, value: [f32; 16]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MATRIX_OFFSET).cast(), value);
  }
}
