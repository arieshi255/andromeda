// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct HousingPortalPacket {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingPortalPacket {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HousingPortalPacketBytes {
  pub __storage: [u8; 2412]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingPortalPacketBytes {
  pub const SOURCE_EXTENT: usize = 2412;
  pub const SOURCE_STRIDE: usize = 2412;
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
impl HousingPortalPacketBytes {
  #[doc = "source-name: HouseId"]
  pub const HOUSE_ID_OFFSET: usize = 0;
  #[doc = "source-name: HouseId"]
  pub fn house_id(&self) -> Option<crate::native::client::game::HouseId> {
    let bytes = self.__storage.get(Self::HOUSE_ID_OFFSET..Self::HOUSE_ID_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: HouseId"]
  pub fn set_house_id(&mut self, value: crate::native::client::game::HouseId) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::HOUSE_ID_OFFSET..Self::HOUSE_ID_OFFSET + 8) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingPortalPacketBytes {
  #[doc = "source-name: _houseInfoEntries"]
  pub const _HOUSE_INFO_ENTRIES_OFFSET: usize = 8;
  #[doc = "source-name: _houseInfoEntries"]
  pub fn _house_info_entries(
    &self
  ) -> Option<[crate::native::client::game::network::housing_portal_packet_members::HouseInfoEntry; 60]> {
    let bytes = self
      .__storage
      .get(Self::_HOUSE_INFO_ENTRIES_OFFSET..Self::_HOUSE_INFO_ENTRIES_OFFSET + 2400)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _houseInfoEntries"]
  pub fn set__house_info_entries(
    &mut self,
    value: [crate::native::client::game::network::housing_portal_packet_members::HouseInfoEntry; 60]
  ) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_HOUSE_INFO_ENTRIES_OFFSET..Self::_HOUSE_INFO_ENTRIES_OFFSET + 2400)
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
#[repr(C, align(8))]
pub struct HousingSignboardPacket {
  #[doc = "source-name: HouseId"]
  pub house_id: crate::native::client::game::HouseId,
  pub __pad_0: [u8; 12],
  #[doc = "source-name: IsOpen"]
  pub is_open: u8,
  #[doc = "source-name: Size"]
  pub size: u8,
  #[doc = "source-name: EstateType"]
  pub estate_type: u8,
  #[doc = "source-name: _name"]
  pub _name: [u8; 21],
  pub __pad_1: [u8; 2],
  #[doc = "source-name: _greeting"]
  pub _greeting: [u8; 193],
  #[doc = "source-name: _ownerName"]
  pub _owner_name: [u8; 31],
  #[doc = "source-name: _FCTag"]
  pub _fc_tag: [u8; 4],
  pub __pad_2: [u8; 3],
  #[doc = "source-name: _houseAppeals"]
  pub _house_appeals: [u8; 3]
}
