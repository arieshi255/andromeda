// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct SoundLayoutOptions {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutOptions {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SoundLayoutOptionsBytes {
  pub __storage: [u8; 3]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutOptionsBytes {
  pub const SOURCE_EXTENT: usize = 3;
  pub const SOURCE_STRIDE: usize = 3;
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
impl SoundLayoutOptionsBytes {
  #[doc = "source-name: Size"]
  pub const SIZE_OFFSET: usize = 0;
  #[doc = "source-name: Size"]
  pub fn size(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::SIZE_OFFSET..Self::SIZE_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Size"]
  pub fn set_size(&mut self, value: u16) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::SIZE_OFFSET..Self::SIZE_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundLayoutOptionsBytes {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 2;
  #[doc = "source-name: Type"]
  pub fn type_(&self) -> Option<crate::native::client::sound::SoundObjectType> {
    let bytes = self.__storage.get(Self::TYPE__OFFSET..Self::TYPE__OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Type"]
  pub fn set_type_(&mut self, value: crate::native::client::sound::SoundObjectType) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::TYPE__OFFSET..Self::TYPE__OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SoundObjectType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: AmbientSound"]
  pub const AMBIENT_SOUND: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: BoardObstruction"]
  pub const BOARD_OBSTRUCTION: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: BoxExtController"]
  pub const BOX_EXT_CONTROLLER: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: BoxObstruction"]
  pub const BOX_OBSTRUCTION: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: DirectionSound"]
  pub const DIRECTION_SOUND: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: LineExtController"]
  pub const LINE_EXT_CONTROLLER: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: LineSound"]
  pub const LINE_SOUND: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: Null"]
  pub const NULL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: PointDirSound"]
  pub const POINT_DIR_SOUND: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: PointSound"]
  pub const POINT_SOUND: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: PolyLineObstruction"]
  pub const POLY_LINE_OBSTRUCTION: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: PolyLineSound"]
  pub const POLY_LINE_SOUND: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: PolygonObstruction"]
  pub const POLYGON_OBSTRUCTION: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: PolygonSound"]
  pub const POLYGON_SOUND: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  #[doc = "source-name: SurfaceSound"]
  pub const SURFACE_SOUND: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundObjectType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
