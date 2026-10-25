// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.SavedHotbar: by-value-dependency:by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.SavedHotbarSlot
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct SavedHotbar;
pub struct SavedHotbarView<'a> {
  bytes: &'a [u8]
}
impl<'a> SavedHotbarView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _slots at source offset 0; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.SavedHotbar.cs
impl<'a> SavedHotbarView<'a> {
  pub fn _slots(
    &self
  ) -> Option<[crate::native::client::ui::misc::rapture_hotbar_module_members::SavedHotbarSlotBytes; 16]> {
    let bytes = self.bytes.get(0..0 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.SavedHotbarGroup: by-value-dependency:by-value-dependency:by-value-dependency:by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.SavedHotbarSlot
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct SavedHotbarGroup;
pub struct SavedHotbarGroupView<'a> {
  bytes: &'a [u8]
}
impl<'a> SavedHotbarGroupView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _hotbars at source offset 0; provenance: FFXIVClientStructs/FFXIV/Client/UI/Misc/RaptureHotbarModule.SavedHotbar.cs
impl<'a> SavedHotbarGroupView<'a> {
  pub fn _hotbars(&self) -> Option<[crate::native::client::ui::misc::rapture_hotbar_module_members::SavedHotbar; 18]> {
    let bytes = self.bytes.get(0..0 + 1440)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct SavedHotbarSlot {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SavedHotbarSlot {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SavedHotbarSlotBytes {
  pub __storage: [u8; 5]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SavedHotbarSlotBytes {
  pub const SOURCE_EXTENT: usize = 5;
  pub const SOURCE_STRIDE: usize = 5;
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
impl SavedHotbarSlotBytes {
  #[doc = "source-name: CommandId"]
  pub const COMMAND_ID_OFFSET: usize = 1;
  #[doc = "source-name: CommandId"]
  pub fn command_id(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::COMMAND_ID_OFFSET..Self::COMMAND_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CommandId"]
  pub fn set_command_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::COMMAND_ID_OFFSET..Self::COMMAND_ID_OFFSET + 4)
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
impl SavedHotbarSlotBytes {
  #[doc = "source-name: CommandType"]
  pub const COMMAND_TYPE_OFFSET: usize = 0;
  #[doc = "source-name: CommandType"]
  pub fn command_type(&self) -> Option<crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType> {
    let bytes = self
      .__storage
      .get(Self::COMMAND_TYPE_OFFSET..Self::COMMAND_TYPE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CommandType"]
  pub fn set_command_type(
    &mut self,
    value: crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType
  ) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::COMMAND_TYPE_OFFSET..Self::COMMAND_TYPE_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
