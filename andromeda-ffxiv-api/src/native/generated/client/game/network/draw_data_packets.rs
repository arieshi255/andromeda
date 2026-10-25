// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct GearsetDrawDataPacket {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetDrawDataPacket {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GearsetDrawDataPacketBytes {
  pub __storage: [u8; 70]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetDrawDataPacketBytes {
  pub const SOURCE_EXTENT: usize = 70;
  pub const SOURCE_STRIDE: usize = 70;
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
impl GearsetDrawDataPacketBytes {
  #[doc = "source-name: CrestBitField"]
  pub const CREST_BIT_FIELD_OFFSET: usize = 16;
  #[doc = "source-name: CrestBitField"]
  pub fn crest_bit_field(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::CREST_BIT_FIELD_OFFSET..Self::CREST_BIT_FIELD_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CrestBitField"]
  pub fn set_crest_bit_field(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CREST_BIT_FIELD_OFFSET..Self::CREST_BIT_FIELD_OFFSET + 1)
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
impl GearsetDrawDataPacketBytes {
  #[doc = "source-name: JobId"]
  pub const JOB_ID_OFFSET: usize = 17;
  #[doc = "source-name: JobId"]
  pub fn job_id(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::JOB_ID_OFFSET..Self::JOB_ID_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: JobId"]
  pub fn set_job_id(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::JOB_ID_OFFSET..Self::JOB_ID_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetDrawDataPacketBytes {
  #[doc = "source-name: MainhandWeaponData"]
  pub const MAINHAND_WEAPON_DATA_OFFSET: usize = 0;
  #[doc = "source-name: MainhandWeaponData"]
  pub fn mainhand_weapon_data(&self) -> Option<crate::native::client::game::character::WeaponModelId> {
    let bytes = self
      .__storage
      .get(Self::MAINHAND_WEAPON_DATA_OFFSET..Self::MAINHAND_WEAPON_DATA_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: MainhandWeaponData"]
  pub fn set_mainhand_weapon_data(&mut self, value: crate::native::client::game::character::WeaponModelId) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::MAINHAND_WEAPON_DATA_OFFSET..Self::MAINHAND_WEAPON_DATA_OFFSET + 8)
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
impl GearsetDrawDataPacketBytes {
  #[doc = "source-name: OffhandWeaponData"]
  pub const OFFHAND_WEAPON_DATA_OFFSET: usize = 8;
  #[doc = "source-name: OffhandWeaponData"]
  pub fn offhand_weapon_data(&self) -> Option<crate::native::client::game::character::WeaponModelId> {
    let bytes = self
      .__storage
      .get(Self::OFFHAND_WEAPON_DATA_OFFSET..Self::OFFHAND_WEAPON_DATA_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: OffhandWeaponData"]
  pub fn set_offhand_weapon_data(&mut self, value: crate::native::client::game::character::WeaponModelId) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::OFFHAND_WEAPON_DATA_OFFSET..Self::OFFHAND_WEAPON_DATA_OFFSET + 8)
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
impl GearsetDrawDataPacketBytes {
  #[doc = "source-name: Unk12"]
  pub const UNK12_OFFSET: usize = 18;
  #[doc = "source-name: Unk12"]
  pub fn unk12(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::UNK12_OFFSET..Self::UNK12_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk12"]
  pub fn set_unk12(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK12_OFFSET..Self::UNK12_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetDrawDataPacketBytes {
  #[doc = "source-name: Unk13"]
  pub const UNK13_OFFSET: usize = 19;
  #[doc = "source-name: Unk13"]
  pub fn unk13(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::UNK13_OFFSET..Self::UNK13_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk13"]
  pub fn set_unk13(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK13_OFFSET..Self::UNK13_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetDrawDataPacketBytes {
  #[doc = "source-name: _equipmentModelIds"]
  pub const _EQUIPMENT_MODEL_IDS_OFFSET: usize = 20;
  #[doc = "source-name: _equipmentModelIds"]
  pub fn _equipment_model_ids(&self) -> Option<[crate::native::client::game::character::LegacyEquipmentModelId; 10]> {
    let bytes = self
      .__storage
      .get(Self::_EQUIPMENT_MODEL_IDS_OFFSET..Self::_EQUIPMENT_MODEL_IDS_OFFSET + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _equipmentModelIds"]
  pub fn set__equipment_model_ids(
    &mut self,
    value: [crate::native::client::game::character::LegacyEquipmentModelId; 10]
  ) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_EQUIPMENT_MODEL_IDS_OFFSET..Self::_EQUIPMENT_MODEL_IDS_OFFSET + 40)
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
impl GearsetDrawDataPacketBytes {
  #[doc = "source-name: _equipmentSecondaryDyes"]
  pub const _EQUIPMENT_SECONDARY_DYES_OFFSET: usize = 60;
  #[doc = "source-name: _equipmentSecondaryDyes"]
  pub fn _equipment_secondary_dyes(&self) -> Option<[u8; 10]> {
    let bytes = self
      .__storage
      .get(Self::_EQUIPMENT_SECONDARY_DYES_OFFSET..Self::_EQUIPMENT_SECONDARY_DYES_OFFSET + 10)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _equipmentSecondaryDyes"]
  pub fn set__equipment_secondary_dyes(&mut self, value: [u8; 10]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_EQUIPMENT_SECONDARY_DYES_OFFSET..Self::_EQUIPMENT_SECONDARY_DYES_OFFSET + 10)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
