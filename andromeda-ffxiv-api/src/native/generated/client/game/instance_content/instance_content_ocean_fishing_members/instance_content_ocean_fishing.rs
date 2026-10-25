// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct AllResultStruct {
  #[doc = "source-name: WorldId"]
  pub world_id: u16,
  #[doc = "source-name: CaughtFish"]
  pub caught_fish: u16,
  #[doc = "source-name: TotalPoints"]
  pub total_points: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: _playerName"]
  pub _player_name: [u8; 32]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FishDataStruct {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: FishParamId"]
  pub fish_param_id: u16,
  #[doc = "source-name: NqAmount"]
  pub nq_amount: u16,
  #[doc = "source-name: HqAmount"]
  pub hq_amount: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: TotalPoints"]
  pub total_points: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct IndividualResultStruct {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IndividualResultStruct {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IndividualResultStructBytes {
  pub __storage: [u8; 34]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IndividualResultStructBytes {
  pub const SOURCE_EXTENT: usize = 34;
  pub const SOURCE_STRIDE: usize = 34;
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
impl IndividualResultStructBytes {
  #[doc = "source-name: ExperiencePoints"]
  pub const EXPERIENCE_POINTS_OFFSET: usize = 10;
  #[doc = "source-name: ExperiencePoints"]
  pub fn experience_points(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::EXPERIENCE_POINTS_OFFSET..Self::EXPERIENCE_POINTS_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ExperiencePoints"]
  pub fn set_experience_points(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::EXPERIENCE_POINTS_OFFSET..Self::EXPERIENCE_POINTS_OFFSET + 4)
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
impl IndividualResultStructBytes {
  #[doc = "source-name: Scrip1Amount"]
  pub const SCRIP1_AMOUNT_OFFSET: usize = 14;
  #[doc = "source-name: Scrip1Amount"]
  pub fn scrip1_amount(&self) -> Option<u16> {
    let bytes = self
      .__storage
      .get(Self::SCRIP1_AMOUNT_OFFSET..Self::SCRIP1_AMOUNT_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Scrip1Amount"]
  pub fn set_scrip1_amount(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SCRIP1_AMOUNT_OFFSET..Self::SCRIP1_AMOUNT_OFFSET + 2)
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
impl IndividualResultStructBytes {
  #[doc = "source-name: Scrip2Amount"]
  pub const SCRIP2_AMOUNT_OFFSET: usize = 16;
  #[doc = "source-name: Scrip2Amount"]
  pub fn scrip2_amount(&self) -> Option<u16> {
    let bytes = self
      .__storage
      .get(Self::SCRIP2_AMOUNT_OFFSET..Self::SCRIP2_AMOUNT_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Scrip2Amount"]
  pub fn set_scrip2_amount(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SCRIP2_AMOUNT_OFFSET..Self::SCRIP2_AMOUNT_OFFSET + 2)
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
impl IndividualResultStructBytes {
  #[doc = "source-name: TotalPoints"]
  pub const TOTAL_POINTS_OFFSET: usize = 2;
  #[doc = "source-name: TotalPoints"]
  pub fn total_points(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::TOTAL_POINTS_OFFSET..Self::TOTAL_POINTS_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: TotalPoints"]
  pub fn set_total_points(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::TOTAL_POINTS_OFFSET..Self::TOTAL_POINTS_OFFSET + 4)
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
impl IndividualResultStructBytes {
  #[doc = "source-name: _bonuses"]
  pub const _BONUSES_OFFSET: usize = 18;
  #[doc = "source-name: _bonuses"]
  pub fn _bonuses(&self) -> Option<[u8; 16]> {
    let bytes = self.__storage.get(Self::_BONUSES_OFFSET..Self::_BONUSES_OFFSET + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _bonuses"]
  pub fn set__bonuses(&mut self, value: [u8; 16]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_BONUSES_OFFSET..Self::_BONUSES_OFFSET + 16)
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
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct OceanFishingStatus(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OceanFishingStatus {
  #[doc = "source-name: Finished"]
  pub const FINISHED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OceanFishingStatus {
  #[doc = "source-name: Fishing"]
  pub const FISHING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OceanFishingStatus {
  #[doc = "source-name: NewZone"]
  pub const NEW_ZONE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OceanFishingStatus {
  #[doc = "source-name: SwitchingZone"]
  pub const SWITCHING_ZONE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OceanFishingStatus {
  #[doc = "source-name: WaitingForPlayers"]
  pub const WAITING_FOR_PLAYERS: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OceanFishingStatus {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
