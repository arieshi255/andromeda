// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct InventoryItemCurrencyPacket {
  #[doc = "source-name: ContextId"]
  pub context_id: u32,
  #[doc = "source-name: InventoryType"]
  pub inventory_type: u16,
  #[doc = "source-name: Slot"]
  pub slot: u16,
  #[doc = "source-name: Quantity"]
  pub quantity: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: ItemId"]
  pub item_id: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct InventoryItemPacket {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryItemPacket {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InventoryItemPacketBytes {
  pub __storage: [u8; 61]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryItemPacketBytes {
  pub const SOURCE_EXTENT: usize = 61;
  pub const SOURCE_STRIDE: usize = 61;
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
impl InventoryItemPacketBytes {
  #[doc = "source-name: Condition"]
  pub const CONDITION_OFFSET: usize = 34;
  #[doc = "source-name: Condition"]
  pub fn condition(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::CONDITION_OFFSET..Self::CONDITION_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Condition"]
  pub fn set_condition(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CONDITION_OFFSET..Self::CONDITION_OFFSET + 2)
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
impl InventoryItemPacketBytes {
  #[doc = "source-name: ContextId"]
  pub const CONTEXT_ID_OFFSET: usize = 0;
  #[doc = "source-name: ContextId"]
  pub fn context_id(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::CONTEXT_ID_OFFSET..Self::CONTEXT_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ContextId"]
  pub fn set_context_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CONTEXT_ID_OFFSET..Self::CONTEXT_ID_OFFSET + 4)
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
impl InventoryItemPacketBytes {
  #[doc = "source-name: CrafterContentId"]
  pub const CRAFTER_CONTENT_ID_OFFSET: usize = 24;
  #[doc = "source-name: CrafterContentId"]
  pub fn crafter_content_id(&self) -> Option<u64> {
    let bytes = self
      .__storage
      .get(Self::CRAFTER_CONTENT_ID_OFFSET..Self::CRAFTER_CONTENT_ID_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CrafterContentId"]
  pub fn set_crafter_content_id(&mut self, value: u64) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CRAFTER_CONTENT_ID_OFFSET..Self::CRAFTER_CONTENT_ID_OFFSET + 8)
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
impl InventoryItemPacketBytes {
  #[doc = "source-name: GlamourId"]
  pub const GLAMOUR_ID_OFFSET: usize = 40;
  #[doc = "source-name: GlamourId"]
  pub fn glamour_id(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::GLAMOUR_ID_OFFSET..Self::GLAMOUR_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: GlamourId"]
  pub fn set_glamour_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::GLAMOUR_ID_OFFSET..Self::GLAMOUR_ID_OFFSET + 4)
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
impl InventoryItemPacketBytes {
  #[doc = "source-name: InventoryType"]
  pub const INVENTORY_TYPE_OFFSET: usize = 8;
  #[doc = "source-name: InventoryType"]
  pub fn inventory_type(&self) -> Option<u16> {
    let bytes = self
      .__storage
      .get(Self::INVENTORY_TYPE_OFFSET..Self::INVENTORY_TYPE_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: InventoryType"]
  pub fn set_inventory_type(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::INVENTORY_TYPE_OFFSET..Self::INVENTORY_TYPE_OFFSET + 2)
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
impl InventoryItemPacketBytes {
  #[doc = "source-name: ItemFlags"]
  pub const ITEM_FLAGS_OFFSET: usize = 32;
  #[doc = "source-name: ItemFlags"]
  pub fn item_flags(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::ITEM_FLAGS_OFFSET..Self::ITEM_FLAGS_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ItemFlags"]
  pub fn set_item_flags(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ITEM_FLAGS_OFFSET..Self::ITEM_FLAGS_OFFSET + 1)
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
impl InventoryItemPacketBytes {
  #[doc = "source-name: ItemId"]
  pub const ITEM_ID_OFFSET: usize = 16;
  #[doc = "source-name: ItemId"]
  pub fn item_id(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::ITEM_ID_OFFSET..Self::ITEM_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ItemId"]
  pub fn set_item_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::ITEM_ID_OFFSET..Self::ITEM_ID_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryItemPacketBytes {
  #[doc = "source-name: Quantity"]
  pub const QUANTITY_OFFSET: usize = 12;
  #[doc = "source-name: Quantity"]
  pub fn quantity(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::QUANTITY_OFFSET..Self::QUANTITY_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Quantity"]
  pub fn set_quantity(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::QUANTITY_OFFSET..Self::QUANTITY_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryItemPacketBytes {
  #[doc = "source-name: Slot"]
  pub const SLOT_OFFSET: usize = 10;
  #[doc = "source-name: Slot"]
  pub fn slot(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::SLOT_OFFSET..Self::SLOT_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Slot"]
  pub fn set_slot(&mut self, value: u16) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::SLOT_OFFSET..Self::SLOT_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryItemPacketBytes {
  #[doc = "source-name: SpiritbondOrCollectability"]
  pub const SPIRITBOND_OR_COLLECTABILITY_OFFSET: usize = 36;
  #[doc = "source-name: SpiritbondOrCollectability"]
  pub fn spiritbond_or_collectability(&self) -> Option<u16> {
    let bytes = self
      .__storage
      .get(Self::SPIRITBOND_OR_COLLECTABILITY_OFFSET..Self::SPIRITBOND_OR_COLLECTABILITY_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: SpiritbondOrCollectability"]
  pub fn set_spiritbond_or_collectability(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SPIRITBOND_OR_COLLECTABILITY_OFFSET..Self::SPIRITBOND_OR_COLLECTABILITY_OFFSET + 2)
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
impl InventoryItemPacketBytes {
  #[doc = "source-name: _materia"]
  pub const _MATERIA_OFFSET: usize = 44;
  #[doc = "source-name: _materia"]
  pub fn _materia(&self) -> Option<[u16; 5]> {
    let bytes = self.__storage.get(Self::_MATERIA_OFFSET..Self::_MATERIA_OFFSET + 10)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _materia"]
  pub fn set__materia(&mut self, value: [u16; 5]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_MATERIA_OFFSET..Self::_MATERIA_OFFSET + 10)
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
impl InventoryItemPacketBytes {
  #[doc = "source-name: _materiaGrades"]
  pub const _MATERIA_GRADES_OFFSET: usize = 54;
  #[doc = "source-name: _materiaGrades"]
  pub fn _materia_grades(&self) -> Option<[u8; 5]> {
    let bytes = self
      .__storage
      .get(Self::_MATERIA_GRADES_OFFSET..Self::_MATERIA_GRADES_OFFSET + 5)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _materiaGrades"]
  pub fn set__materia_grades(&mut self, value: [u8; 5]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_MATERIA_GRADES_OFFSET..Self::_MATERIA_GRADES_OFFSET + 5)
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
impl InventoryItemPacketBytes {
  #[doc = "source-name: _stains"]
  pub const _STAINS_OFFSET: usize = 59;
  #[doc = "source-name: _stains"]
  pub fn _stains(&self) -> Option<[u8; 2]> {
    let bytes = self.__storage.get(Self::_STAINS_OFFSET..Self::_STAINS_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _stains"]
  pub fn set__stains(&mut self, value: [u8; 2]) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::_STAINS_OFFSET..Self::_STAINS_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct InventoryItemSymbolicPacket {
  #[doc = "source-name: ContextId"]
  pub context_id: u32,
  #[doc = "source-name: InventoryType"]
  pub inventory_type: u16,
  #[doc = "source-name: Slot"]
  pub slot: u16,
  #[doc = "source-name: Quantity"]
  pub quantity: u32,
  #[doc = "source-name: TargetInventoryType"]
  pub target_inventory_type: u16,
  #[doc = "source-name: TargetSlot"]
  pub target_slot: u16
}
