// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct EmoteDetails {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteDetails {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EmoteDetailsBytes {
  pub __storage: [u8; 33]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteDetailsBytes {
  pub const SOURCE_EXTENT: usize = 33;
  pub const SOURCE_STRIDE: usize = 33;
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
impl EmoteDetailsBytes {
  #[doc = "source-name: Diving"]
  pub const DIVING_OFFSET: usize = 29;
  #[doc = "source-name: Diving"]
  pub fn diving(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::DIVING_OFFSET..Self::DIVING_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Diving"]
  pub fn set_diving(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::DIVING_OFFSET..Self::DIVING_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteDetailsBytes {
  #[doc = "source-name: EmoteCategory"]
  pub const EMOTE_CATEGORY_OFFSET: usize = 22;
  #[doc = "source-name: EmoteCategory"]
  pub fn emote_category(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::EMOTE_CATEGORY_OFFSET..Self::EMOTE_CATEGORY_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: EmoteCategory"]
  pub fn set_emote_category(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::EMOTE_CATEGORY_OFFSET..Self::EMOTE_CATEGORY_OFFSET + 1)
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
impl EmoteDetailsBytes {
  #[doc = "source-name: Fishing"]
  pub const FISHING_OFFSET: usize = 26;
  #[doc = "source-name: Fishing"]
  pub fn fishing(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::FISHING_OFFSET..Self::FISHING_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Fishing"]
  pub fn set_fishing(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::FISHING_OFFSET..Self::FISHING_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteDetailsBytes {
  #[doc = "source-name: HoldingTorch"]
  pub const HOLDING_TORCH_OFFSET: usize = 30;
  #[doc = "source-name: HoldingTorch"]
  pub fn holding_torch(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::HOLDING_TORCH_OFFSET..Self::HOLDING_TORCH_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: HoldingTorch"]
  pub fn set_holding_torch(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::HOLDING_TORCH_OFFSET..Self::HOLDING_TORCH_OFFSET + 1)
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
impl EmoteDetailsBytes {
  #[doc = "source-name: HoldingUmbrella"]
  pub const HOLDING_UMBRELLA_OFFSET: usize = 32;
  #[doc = "source-name: HoldingUmbrella"]
  pub fn holding_umbrella(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::HOLDING_UMBRELLA_OFFSET..Self::HOLDING_UMBRELLA_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: HoldingUmbrella"]
  pub fn set_holding_umbrella(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::HOLDING_UMBRELLA_OFFSET..Self::HOLDING_UMBRELLA_OFFSET + 1)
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
impl EmoteDetailsBytes {
  #[doc = "source-name: Icon"]
  pub const ICON_OFFSET: usize = 16;
  #[doc = "source-name: Icon"]
  pub fn icon(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::ICON_OFFSET..Self::ICON_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Icon"]
  pub fn set_icon(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::ICON_OFFSET..Self::ICON_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteDetailsBytes {
  #[doc = "source-name: Mounted"]
  pub const MOUNTED_OFFSET: usize = 25;
  #[doc = "source-name: Mounted"]
  pub fn mounted(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::MOUNTED_OFFSET..Self::MOUNTED_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Mounted"]
  pub fn set_mounted(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::MOUNTED_OFFSET..Self::MOUNTED_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteDetailsBytes {
  #[doc = "source-name: Name"]
  pub const NAME_OFFSET: usize = 0;
  #[doc = "source-name: Name"]
  pub fn name(&self) -> Option<*const core::ffi::c_char> {
    let bytes = self.__storage.get(Self::NAME_OFFSET..Self::NAME_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Name"]
  pub fn set_name(&mut self, value: *const core::ffi::c_char) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::NAME_OFFSET..Self::NAME_OFFSET + 8) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteDetailsBytes {
  #[doc = "source-name: Order"]
  pub const ORDER_OFFSET: usize = 20;
  #[doc = "source-name: Order"]
  pub fn order(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::ORDER_OFFSET..Self::ORDER_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Order"]
  pub fn set_order(&mut self, value: u16) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::ORDER_OFFSET..Self::ORDER_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteDetailsBytes {
  #[doc = "source-name: SittingInChair"]
  pub const SITTING_IN_CHAIR_OFFSET: usize = 24;
  #[doc = "source-name: SittingInChair"]
  pub fn sitting_in_chair(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::SITTING_IN_CHAIR_OFFSET..Self::SITTING_IN_CHAIR_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: SittingInChair"]
  pub fn set_sitting_in_chair(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SITTING_IN_CHAIR_OFFSET..Self::SITTING_IN_CHAIR_OFFSET + 1)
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
impl EmoteDetailsBytes {
  #[doc = "source-name: SittingOnGround"]
  pub const SITTING_ON_GROUND_OFFSET: usize = 23;
  #[doc = "source-name: SittingOnGround"]
  pub fn sitting_on_ground(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::SITTING_ON_GROUND_OFFSET..Self::SITTING_ON_GROUND_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: SittingOnGround"]
  pub fn set_sitting_on_ground(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SITTING_ON_GROUND_OFFSET..Self::SITTING_ON_GROUND_OFFSET + 1)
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
impl EmoteDetailsBytes {
  #[doc = "source-name: Standing"]
  pub const STANDING_OFFSET: usize = 27;
  #[doc = "source-name: Standing"]
  pub fn standing(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::STANDING_OFFSET..Self::STANDING_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Standing"]
  pub fn set_standing(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::STANDING_OFFSET..Self::STANDING_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteDetailsBytes {
  #[doc = "source-name: Swimming"]
  pub const SWIMMING_OFFSET: usize = 28;
  #[doc = "source-name: Swimming"]
  pub fn swimming(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::SWIMMING_OFFSET..Self::SWIMMING_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Swimming"]
  pub fn set_swimming(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::SWIMMING_OFFSET..Self::SWIMMING_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteDetailsBytes {
  #[doc = "source-name: TextCommand"]
  pub const TEXT_COMMAND_OFFSET: usize = 12;
  #[doc = "source-name: TextCommand"]
  pub fn text_command(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::TEXT_COMMAND_OFFSET..Self::TEXT_COMMAND_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: TextCommand"]
  pub fn set_text_command(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::TEXT_COMMAND_OFFSET..Self::TEXT_COMMAND_OFFSET + 4)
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
impl EmoteDetailsBytes {
  #[doc = "source-name: UnlockLink"]
  pub const UNLOCK_LINK_OFFSET: usize = 8;
  #[doc = "source-name: UnlockLink"]
  pub fn unlock_link(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::UNLOCK_LINK_OFFSET..Self::UNLOCK_LINK_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: UnlockLink"]
  pub fn set_unlock_link(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::UNLOCK_LINK_OFFSET..Self::UNLOCK_LINK_OFFSET + 4)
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
impl EmoteDetailsBytes {
  #[doc = "source-name: WearingFashionAccessory"]
  pub const WEARING_FASHION_ACCESSORY_OFFSET: usize = 31;
  #[doc = "source-name: WearingFashionAccessory"]
  pub fn wearing_fashion_accessory(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::WEARING_FASHION_ACCESSORY_OFFSET..Self::WEARING_FASHION_ACCESSORY_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: WearingFashionAccessory"]
  pub fn set_wearing_fashion_accessory(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::WEARING_FASHION_ACCESSORY_OFFSET..Self::WEARING_FASHION_ACCESSORY_OFFSET + 1)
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
pub struct PlayEmoteOption {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::client::game::control::emote_controller_members::play_emote_option_members::PlayEmoteOptionVirtualTable,
    #[doc = "source-name: TargetId"]
    pub target_id: crate::native::client::game::object::GameObjectId,
    #[doc = "source-name: Flags"]
    pub flags: u8,
    #[doc = "source-name: DisableSitDownAnimation"]
    pub disable_sit_down_animation: u8,
    pub __pad_0: [u8; 6],
    #[doc = "source-name: Layout"]
    pub layout: *mut crate::native::client::layout_engine::ILayoutInstance,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PoseType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PoseType {
  #[doc = "source-name: Accessory"]
  pub const ACCESSORY: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PoseType {
  #[doc = "source-name: Doze"]
  pub const DOZE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PoseType {
  #[doc = "source-name: GroundSit"]
  pub const GROUND_SIT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PoseType {
  #[doc = "source-name: Idle"]
  pub const IDLE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PoseType {
  #[doc = "source-name: Sit"]
  pub const SIT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PoseType {
  #[doc = "source-name: Umbrella"]
  pub const UMBRELLA: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PoseType {
  #[doc = "source-name: WeaponDrawn"]
  pub const WEAPON_DRAWN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PoseType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Posture(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Posture {
  #[doc = "source-name: Diving"]
  pub const DIVING: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Posture {
  #[doc = "source-name: Dozing"]
  pub const DOZING: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Posture {
  #[doc = "source-name: Mounted"]
  pub const MOUNTED: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Posture {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Posture {
  #[doc = "source-name: SittingInChair"]
  pub const SITTING_IN_CHAIR: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Posture {
  #[doc = "source-name: SittingOnGround"]
  pub const SITTING_ON_GROUND: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Posture {
  #[doc = "source-name: Swimming"]
  pub const SWIMMING: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Posture {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
