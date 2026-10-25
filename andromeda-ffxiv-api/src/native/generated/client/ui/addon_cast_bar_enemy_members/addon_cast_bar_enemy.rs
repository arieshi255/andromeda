// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CastBarInfoStruct {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarInfoStruct {
  #[doc = "source-name: CastName"]
  pub const CAST_NAME_OFFSET: usize = 8;
  #[doc = "source-name: CastName"]
  pub unsafe fn cast_name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_NAME_OFFSET).cast())
  }
  #[doc = "source-name: CastName"]
  pub unsafe fn set_cast_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAST_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarInfoStruct {
  #[doc = "source-name: EntityId"]
  pub const ENTITY_ID_OFFSET: usize = 0;
  #[doc = "source-name: EntityId"]
  pub unsafe fn entity_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: EntityId"]
  pub unsafe fn set_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENTITY_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarInfoStruct {
  #[doc = "source-name: Interrupted"]
  pub const INTERRUPTED_OFFSET: usize = 17;
  #[doc = "source-name: Interrupted"]
  pub unsafe fn interrupted(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INTERRUPTED_OFFSET).cast())
  }
  #[doc = "source-name: Interrupted"]
  pub unsafe fn set_interrupted(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INTERRUPTED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarInfoStruct {
  #[doc = "source-name: Interruptible"]
  pub const INTERRUPTIBLE_OFFSET: usize = 16;
  #[doc = "source-name: Interruptible"]
  pub unsafe fn interruptible(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INTERRUPTIBLE_OFFSET).cast())
  }
  #[doc = "source-name: Interruptible"]
  pub unsafe fn set_interruptible(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INTERRUPTIBLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarInfoStruct {
  #[doc = "source-name: ObjectId"]
  pub const OBJECT_ID_OFFSET: usize = 0;
  #[doc = "source-name: ObjectId"]
  pub unsafe fn object_id(&self) -> crate::native::client::game::object::GameObjectId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ObjectId"]
  pub unsafe fn set_object_id(&mut self, value: crate::native::client::game::object::GameObjectId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarInfoStruct {
  #[doc = "source-name: Progress"]
  pub const PROGRESS_OFFSET: usize = 4;
  #[doc = "source-name: Progress"]
  pub unsafe fn progress(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_OFFSET).cast())
  }
  #[doc = "source-name: Progress"]
  pub unsafe fn set_progress(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PROGRESS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CastBarNodeStruct {
  #[doc = "source-name: CastBarNode"]
  pub cast_bar_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: CastNameTextNode"]
  pub cast_name_text_node: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: ProgressBarNode"]
  pub progress_bar_node: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: ObjectId"]
  pub object_id: crate::native::client::game::object::GameObjectId
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct CastBarPositionStruct {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarPositionStruct {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CastBarPositionStructBytes {
  pub __storage: [u8; 20]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarPositionStructBytes {
  pub const SOURCE_EXTENT: usize = 20;
  pub const SOURCE_STRIDE: usize = 20;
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
impl CastBarPositionStructBytes {
  #[doc = "source-name: EntityId"]
  pub const ENTITY_ID_OFFSET: usize = 0;
  #[doc = "source-name: EntityId"]
  pub fn entity_id(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::ENTITY_ID_OFFSET..Self::ENTITY_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: EntityId"]
  pub fn set_entity_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ENTITY_ID_OFFSET..Self::ENTITY_ID_OFFSET + 4)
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
impl CastBarPositionStructBytes {
  #[doc = "source-name: NamePlateObjectKind"]
  pub const NAME_PLATE_OBJECT_KIND_OFFSET: usize = 4;
  #[doc = "source-name: NamePlateObjectKind"]
  pub fn name_plate_object_kind(&self) -> Option<crate::native::client::ui::UIObjectKind> {
    let bytes = self
      .__storage
      .get(Self::NAME_PLATE_OBJECT_KIND_OFFSET..Self::NAME_PLATE_OBJECT_KIND_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: NamePlateObjectKind"]
  pub fn set_name_plate_object_kind(&mut self, value: crate::native::client::ui::UIObjectKind) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::NAME_PLATE_OBJECT_KIND_OFFSET..Self::NAME_PLATE_OBJECT_KIND_OFFSET + 1)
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
impl CastBarPositionStructBytes {
  #[doc = "source-name: ObjectId"]
  pub const OBJECT_ID_OFFSET: usize = 0;
  #[doc = "source-name: ObjectId"]
  pub fn object_id(&self) -> Option<crate::native::client::game::object::GameObjectId> {
    let bytes = self.__storage.get(Self::OBJECT_ID_OFFSET..Self::OBJECT_ID_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ObjectId"]
  pub fn set_object_id(&mut self, value: crate::native::client::game::object::GameObjectId) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::OBJECT_ID_OFFSET..Self::OBJECT_ID_OFFSET + 8)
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
impl CastBarPositionStructBytes {
  #[doc = "source-name: ScreenPosX"]
  pub const SCREEN_POS_X_OFFSET: usize = 12;
  #[doc = "source-name: ScreenPosX"]
  pub fn screen_pos_x(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::SCREEN_POS_X_OFFSET..Self::SCREEN_POS_X_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ScreenPosX"]
  pub fn set_screen_pos_x(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SCREEN_POS_X_OFFSET..Self::SCREEN_POS_X_OFFSET + 4)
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
impl CastBarPositionStructBytes {
  #[doc = "source-name: ScreenPosY"]
  pub const SCREEN_POS_Y_OFFSET: usize = 16;
  #[doc = "source-name: ScreenPosY"]
  pub fn screen_pos_y(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::SCREEN_POS_Y_OFFSET..Self::SCREEN_POS_Y_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ScreenPosY"]
  pub fn set_screen_pos_y(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SCREEN_POS_Y_OFFSET..Self::SCREEN_POS_Y_OFFSET + 4)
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
impl CastBarPositionStructBytes {
  #[doc = "source-name: Size"]
  pub const SIZE_OFFSET: usize = 8;
  #[doc = "source-name: Size"]
  pub fn size(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::SIZE_OFFSET..Self::SIZE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Size"]
  pub fn set_size(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::SIZE_OFFSET..Self::SIZE_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
