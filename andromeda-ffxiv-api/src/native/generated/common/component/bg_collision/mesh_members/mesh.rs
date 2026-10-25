// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct Primitive {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Primitive {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PrimitiveBytes {
  pub __storage: [u8; 12]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PrimitiveBytes {
  pub const SOURCE_EXTENT: usize = 12;
  pub const SOURCE_STRIDE: usize = 12;
  pub fn from_slice(bytes: &[u8]) -> Option<Self> {
    let source = bytes.get(..Self::SOURCE_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_EXTENT]
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
  pub fn as_bytes_mut(&mut self) -> &mut [u8] {
    &mut self.__storage
  }
  pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> {
    let start = index.checked_mul(Self::SOURCE_STRIDE)?;
    Self::from_slice(bytes.get(start..)?)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PrimitiveBytes {
  #[doc = "source-name: Material"]
  pub const MATERIAL_OFFSET: usize = 4;
  #[doc = "source-name: Material"]
  pub fn material(&self) -> Option<u64> {
    let bytes = self.__storage.get(Self::MATERIAL_OFFSET..Self::MATERIAL_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Material"]
  pub fn set_material(&mut self, value: u64) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::MATERIAL_OFFSET..Self::MATERIAL_OFFSET + 8) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PrimitiveBytes {
  #[doc = "source-name: V1"]
  pub const V1_OFFSET: usize = 0;
  #[doc = "source-name: V1"]
  pub fn v1(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::V1_OFFSET..Self::V1_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: V1"]
  pub fn set_v1(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::V1_OFFSET..Self::V1_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PrimitiveBytes {
  #[doc = "source-name: V2"]
  pub const V2_OFFSET: usize = 1;
  #[doc = "source-name: V2"]
  pub fn v2(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::V2_OFFSET..Self::V2_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: V2"]
  pub fn set_v2(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::V2_OFFSET..Self::V2_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PrimitiveBytes {
  #[doc = "source-name: V3"]
  pub const V3_OFFSET: usize = 2;
  #[doc = "source-name: V3"]
  pub fn v3(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::V3_OFFSET..Self::V3_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: V3"]
  pub fn set_v3(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::V3_OFFSET..Self::V3_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
