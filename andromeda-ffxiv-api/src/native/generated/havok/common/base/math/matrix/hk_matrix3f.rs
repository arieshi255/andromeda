// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct hkMatrix3f {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix3f {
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
impl hkMatrix3f {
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
impl hkMatrix3f {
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
impl hkMatrix3f {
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
impl hkMatrix3f {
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
impl hkMatrix3f {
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
impl hkMatrix3f {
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
impl hkMatrix3f {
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
impl hkMatrix3f {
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
impl hkMatrix3f {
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
impl hkMatrix3f {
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
impl hkMatrix3f {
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
impl hkMatrix3f {
  #[doc = "source-name: pad"]
  pub const PAD_OFFSET: usize = 12;
  #[doc = "source-name: pad"]
  pub unsafe fn pad(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAD_OFFSET).cast())
  }
  #[doc = "source-name: pad"]
  pub unsafe fn set_pad(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PAD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix3f {
  #[doc = "source-name: pad2"]
  pub const PAD2_OFFSET: usize = 28;
  #[doc = "source-name: pad2"]
  pub unsafe fn pad2(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAD2_OFFSET).cast())
  }
  #[doc = "source-name: pad2"]
  pub unsafe fn set_pad2(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PAD2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkMatrix3f {
  #[doc = "source-name: pad3"]
  pub const PAD3_OFFSET: usize = 44;
  #[doc = "source-name: pad3"]
  pub unsafe fn pad3(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAD3_OFFSET).cast())
  }
  #[doc = "source-name: pad3"]
  pub unsafe fn set_pad3(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PAD3_OFFSET).cast(), value);
  }
}
