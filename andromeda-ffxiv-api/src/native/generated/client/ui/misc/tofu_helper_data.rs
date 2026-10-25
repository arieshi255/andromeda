// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SendState(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SendState {
  #[doc = "source-name: Intermediate"]
  pub const INTERMEDIATE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SendState {
  #[doc = "source-name: Last"]
  pub const LAST: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SendState {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SendState {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SharingType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharingType {
  #[doc = "source-name: Folder"]
  pub const FOLDER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharingType {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharingType {
  #[doc = "source-name: RealTime"]
  pub const REAL_TIME: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SharingType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct TofuPackedBoard {
  #[doc = "source-name: UnpackedSize"]
  pub unpacked_size: u16,
  #[doc = "source-name: SharingType"]
  pub sharing_type: crate::native::client::ui::misc::SharingType,
  #[doc = "source-name: _data"]
  pub _data: [u8; 1037]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct TofuUnpackedBoard {
  #[doc = "source-name: Background"]
  pub background: u8,
  #[doc = "source-name: NumberOfObjects"]
  pub number_of_objects: u8,
  #[doc = "source-name: NumberOfTextObjects"]
  pub number_of_text_objects: u8,
  pub __tail: [u8; 2077]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct TofuUnpackedObject {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuUnpackedObject {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TofuUnpackedObjectBytes {
  pub __storage: [u8; 17]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuUnpackedObjectBytes {
  pub const SOURCE_EXTENT: usize = 17;
  pub const SOURCE_STRIDE: usize = 17;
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
impl TofuUnpackedObjectBytes {
  #[doc = "source-name: AngleRaw"]
  pub const ANGLE_RAW_OFFSET: usize = 15;
  #[doc = "source-name: AngleRaw"]
  pub fn angle_raw(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::ANGLE_RAW_OFFSET..Self::ANGLE_RAW_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: AngleRaw"]
  pub fn set_angle_raw(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ANGLE_RAW_OFFSET..Self::ANGLE_RAW_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuUnpackedObjectBytes {
  #[doc = "source-name: ArgExtra1"]
  pub const ARG_EXTRA1_OFFSET: usize = 6;
  #[doc = "source-name: ArgExtra1"]
  pub fn arg_extra1(&self) -> Option<u16> {
    let bytes = self
      .__storage
      .get(Self::ARG_EXTRA1_OFFSET..Self::ARG_EXTRA1_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ArgExtra1"]
  pub fn set_arg_extra1(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ARG_EXTRA1_OFFSET..Self::ARG_EXTRA1_OFFSET + 2)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuUnpackedObjectBytes {
  #[doc = "source-name: ArgExtra2"]
  pub const ARG_EXTRA2_OFFSET: usize = 8;
  #[doc = "source-name: ArgExtra2"]
  pub fn arg_extra2(&self) -> Option<u16> {
    let bytes = self
      .__storage
      .get(Self::ARG_EXTRA2_OFFSET..Self::ARG_EXTRA2_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ArgExtra2"]
  pub fn set_arg_extra2(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ARG_EXTRA2_OFFSET..Self::ARG_EXTRA2_OFFSET + 2)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuUnpackedObjectBytes {
  #[doc = "source-name: ArgExtra3"]
  pub const ARG_EXTRA3_OFFSET: usize = 10;
  #[doc = "source-name: ArgExtra3"]
  pub fn arg_extra3(&self) -> Option<u16> {
    let bytes = self
      .__storage
      .get(Self::ARG_EXTRA3_OFFSET..Self::ARG_EXTRA3_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ArgExtra3"]
  pub fn set_arg_extra3(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ARG_EXTRA3_OFFSET..Self::ARG_EXTRA3_OFFSET + 2)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuUnpackedObjectBytes {
  #[doc = "source-name: BitField0"]
  pub const BIT_FIELD0_OFFSET: usize = 0;
  #[doc = "source-name: BitField0"]
  pub fn bit_field0(&self) -> Option<u16> {
    let bytes = self
      .__storage
      .get(Self::BIT_FIELD0_OFFSET..Self::BIT_FIELD0_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: BitField0"]
  pub fn set_bit_field0(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::BIT_FIELD0_OFFSET..Self::BIT_FIELD0_OFFSET + 2)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuUnpackedObjectBytes {
  #[doc = "source-name: ColorPaletteIndex"]
  pub const COLOR_PALETTE_INDEX_OFFSET: usize = 12;
  #[doc = "source-name: ColorPaletteIndex"]
  pub fn color_palette_index(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::COLOR_PALETTE_INDEX_OFFSET..Self::COLOR_PALETTE_INDEX_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ColorPaletteIndex"]
  pub fn set_color_palette_index(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::COLOR_PALETTE_INDEX_OFFSET..Self::COLOR_PALETTE_INDEX_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuUnpackedObjectBytes {
  #[doc = "source-name: IsVisible"]
  pub const IS_VISIBLE_OFFSET: usize = 16;
  #[doc = "source-name: IsVisible"]
  pub fn is_visible(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::IS_VISIBLE_OFFSET..Self::IS_VISIBLE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: IsVisible"]
  pub fn set_is_visible(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::IS_VISIBLE_OFFSET..Self::IS_VISIBLE_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuUnpackedObjectBytes {
  #[doc = "source-name: ObjectType"]
  pub const OBJECT_TYPE_OFFSET: usize = 4;
  #[doc = "source-name: ObjectType"]
  pub fn object_type(&self) -> Option<crate::native::client::ui::misc::TofuObjectType> {
    let bytes = self
      .__storage
      .get(Self::OBJECT_TYPE_OFFSET..Self::OBJECT_TYPE_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ObjectType"]
  pub fn set_object_type(&mut self, value: crate::native::client::ui::misc::TofuObjectType) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::OBJECT_TYPE_OFFSET..Self::OBJECT_TYPE_OFFSET + 2)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuUnpackedObjectBytes {
  #[doc = "source-name: PosY"]
  pub const POS_Y_OFFSET: usize = 2;
  #[doc = "source-name: PosY"]
  pub fn pos_y(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::POS_Y_OFFSET..Self::POS_Y_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: PosY"]
  pub fn set_pos_y(&mut self, value: u16) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::POS_Y_OFFSET..Self::POS_Y_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuUnpackedObjectBytes {
  #[doc = "source-name: Scale"]
  pub const SCALE_OFFSET: usize = 14;
  #[doc = "source-name: Scale"]
  pub fn scale(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::SCALE_OFFSET..Self::SCALE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Scale"]
  pub fn set_scale(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::SCALE_OFFSET..Self::SCALE_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuUnpackedObjectBytes {
  #[doc = "source-name: Transparency"]
  pub const TRANSPARENCY_OFFSET: usize = 13;
  #[doc = "source-name: Transparency"]
  pub fn transparency(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::TRANSPARENCY_OFFSET..Self::TRANSPARENCY_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Transparency"]
  pub fn set_transparency(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::TRANSPARENCY_OFFSET..Self::TRANSPARENCY_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::TofuUnpackedBoard {
  /// source-name: ReadPackedBoard
  /// Generated native callable for ReadPackedBoard.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn read_packed_board_83e4ca342b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_packet_size: *mut i32,
    packed_data: *mut u8,
    packed_data_length: i32
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_83e4ca342be7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut i32, *mut u8, i32) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_receiver, out_packet_size, packed_data, packed_data_length)
      });
    }
  }
}