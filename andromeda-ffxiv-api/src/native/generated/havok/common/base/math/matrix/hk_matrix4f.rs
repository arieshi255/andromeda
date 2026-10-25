// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct hkMatrix4f {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix4f {
  #[doc = "source-name: Column0"]
  pub const COLUMN0_OFFSET: usize = 0;
  #[doc = "source-name: Column0"]
  pub unsafe fn column0(&self) -> crate::native::havok::common::base::math::vector::hkVector4f {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLUMN0_OFFSET).cast())
  }
  #[doc = "source-name: Column0"]
  pub unsafe fn set_column0(&mut self, value: crate::native::havok::common::base::math::vector::hkVector4f) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLUMN0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix4f {
  #[doc = "source-name: Column1"]
  pub const COLUMN1_OFFSET: usize = 16;
  #[doc = "source-name: Column1"]
  pub unsafe fn column1(&self) -> crate::native::havok::common::base::math::vector::hkVector4f {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLUMN1_OFFSET).cast())
  }
  #[doc = "source-name: Column1"]
  pub unsafe fn set_column1(&mut self, value: crate::native::havok::common::base::math::vector::hkVector4f) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLUMN1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix4f {
  #[doc = "source-name: Column2"]
  pub const COLUMN2_OFFSET: usize = 32;
  #[doc = "source-name: Column2"]
  pub unsafe fn column2(&self) -> crate::native::havok::common::base::math::vector::hkVector4f {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLUMN2_OFFSET).cast())
  }
  #[doc = "source-name: Column2"]
  pub unsafe fn set_column2(&mut self, value: crate::native::havok::common::base::math::vector::hkVector4f) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLUMN2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix4f {
  #[doc = "source-name: Column3"]
  pub const COLUMN3_OFFSET: usize = 48;
  #[doc = "source-name: Column3"]
  pub unsafe fn column3(&self) -> crate::native::havok::common::base::math::vector::hkVector4f {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLUMN3_OFFSET).cast())
  }
  #[doc = "source-name: Column3"]
  pub unsafe fn set_column3(&mut self, value: crate::native::havok::common::base::math::vector::hkVector4f) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLUMN3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix4f {
  #[doc = "source-name: M00"]
  pub const M00_OFFSET: usize = 0;
  #[doc = "source-name: M00"]
  pub unsafe fn m00(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M00_OFFSET).cast())
  }
  #[doc = "source-name: M00"]
  pub unsafe fn set_m00(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M00_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix4f {
  #[doc = "source-name: M01"]
  pub const M01_OFFSET: usize = 16;
  #[doc = "source-name: M01"]
  pub unsafe fn m01(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M01_OFFSET).cast())
  }
  #[doc = "source-name: M01"]
  pub unsafe fn set_m01(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M01_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix4f {
  #[doc = "source-name: M02"]
  pub const M02_OFFSET: usize = 32;
  #[doc = "source-name: M02"]
  pub unsafe fn m02(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M02_OFFSET).cast())
  }
  #[doc = "source-name: M02"]
  pub unsafe fn set_m02(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M02_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix4f {
  #[doc = "source-name: M03"]
  pub const M03_OFFSET: usize = 48;
  #[doc = "source-name: M03"]
  pub unsafe fn m03(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M03_OFFSET).cast())
  }
  #[doc = "source-name: M03"]
  pub unsafe fn set_m03(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M03_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix4f {
  #[doc = "source-name: M10"]
  pub const M10_OFFSET: usize = 4;
  #[doc = "source-name: M10"]
  pub unsafe fn m10(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M10_OFFSET).cast())
  }
  #[doc = "source-name: M10"]
  pub unsafe fn set_m10(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M10_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix4f {
  #[doc = "source-name: M11"]
  pub const M11_OFFSET: usize = 20;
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
impl hkMatrix4f {
  #[doc = "source-name: M12"]
  pub const M12_OFFSET: usize = 36;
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
impl hkMatrix4f {
  #[doc = "source-name: M13"]
  pub const M13_OFFSET: usize = 52;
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
impl hkMatrix4f {
  #[doc = "source-name: M20"]
  pub const M20_OFFSET: usize = 8;
  #[doc = "source-name: M20"]
  pub unsafe fn m20(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M20_OFFSET).cast())
  }
  #[doc = "source-name: M20"]
  pub unsafe fn set_m20(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M20_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix4f {
  #[doc = "source-name: M21"]
  pub const M21_OFFSET: usize = 24;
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
impl hkMatrix4f {
  #[doc = "source-name: M22"]
  pub const M22_OFFSET: usize = 40;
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
impl hkMatrix4f {
  #[doc = "source-name: M23"]
  pub const M23_OFFSET: usize = 56;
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
impl hkMatrix4f {
  #[doc = "source-name: M30"]
  pub const M30_OFFSET: usize = 12;
  #[doc = "source-name: M30"]
  pub unsafe fn m30(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M30_OFFSET).cast())
  }
  #[doc = "source-name: M30"]
  pub unsafe fn set_m30(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M30_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix4f {
  #[doc = "source-name: M31"]
  pub const M31_OFFSET: usize = 28;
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
impl hkMatrix4f {
  #[doc = "source-name: M32"]
  pub const M32_OFFSET: usize = 44;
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
impl hkMatrix4f {
  #[doc = "source-name: M33"]
  pub const M33_OFFSET: usize = 60;
  #[doc = "source-name: M33"]
  pub unsafe fn m33(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::M33_OFFSET).cast())
  }
  #[doc = "source-name: M33"]
  pub unsafe fn set_m33(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::M33_OFFSET).cast(), value);
  }
}
