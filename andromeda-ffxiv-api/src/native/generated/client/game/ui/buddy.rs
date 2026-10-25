// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct Buddy {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Buddy {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuddyBytes {
  pub __storage: [u8; 9212]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyBytes {
  pub const SOURCE_EXTENT: usize = 9212;
  pub const SOURCE_STRIDE: usize = 9212;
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
impl BuddyBytes {
  #[doc = "source-name: CompanionInfo"]
  pub const COMPANION_INFO_OFFSET: usize = 9072;
  #[doc = "source-name: CompanionInfo"]
  pub fn companion_info(&self) -> Option<crate::native::client::game::ui::CompanionInfo> {
    let bytes = self
      .__storage
      .get(Self::COMPANION_INFO_OFFSET..Self::COMPANION_INFO_OFFSET + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CompanionInfo"]
  pub fn set_companion_info(&mut self, value: crate::native::client::game::ui::CompanionInfo) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::COMPANION_INFO_OFFSET..Self::COMPANION_INFO_OFFSET + 80)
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
impl BuddyBytes {
  #[doc = "source-name: DutyHelperInfo"]
  pub const DUTY_HELPER_INFO_OFFSET: usize = 9168;
  #[doc = "source-name: DutyHelperInfo"]
  pub fn duty_helper_info(&self) -> Option<crate::native::client::game::ui::DutyHelperInfo> {
    let bytes = self
      .__storage
      .get(Self::DUTY_HELPER_INFO_OFFSET..Self::DUTY_HELPER_INFO_OFFSET + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: DutyHelperInfo"]
  pub fn set_duty_helper_info(&mut self, value: crate::native::client::game::ui::DutyHelperInfo) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::DUTY_HELPER_INFO_OFFSET..Self::DUTY_HELPER_INFO_OFFSET + 40)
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
impl BuddyBytes {
  #[doc = "source-name: PetInfo"]
  pub const PET_INFO_OFFSET: usize = 9152;
  #[doc = "source-name: PetInfo"]
  pub fn pet_info(&self) -> Option<crate::native::client::game::ui::PetInfo> {
    let bytes = self.__storage.get(Self::PET_INFO_OFFSET..Self::PET_INFO_OFFSET + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: PetInfo"]
  pub fn set_pet_info(&mut self, value: crate::native::client::game::ui::PetInfo) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PET_INFO_OFFSET..Self::PET_INFO_OFFSET + 16)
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
impl BuddyBytes {
  #[doc = "source-name: _battleBuddies"]
  pub const _BATTLE_BUDDIES_OFFSET: usize = 0;
  #[doc = "source-name: _battleBuddies"]
  pub fn _battle_buddies(&self) -> Option<[crate::native::client::game::ui::buddy_members::BuddyMember; 9]> {
    let bytes = self
      .__storage
      .get(Self::_BATTLE_BUDDIES_OFFSET..Self::_BATTLE_BUDDIES_OFFSET + 9072)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _battleBuddies"]
  pub fn set__battle_buddies(
    &mut self,
    value: [crate::native::client::game::ui::buddy_members::BuddyMember; 9]
  ) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_BATTLE_BUDDIES_OFFSET..Self::_BATTLE_BUDDIES_OFFSET + 9072)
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
pub struct CompanionInfo {
  #[doc = "source-name: Companion"]
  pub companion: *mut crate::native::client::game::ui::buddy_members::BuddyMember,
  #[doc = "source-name: TimeLeft"]
  pub time_left: f32,
  #[doc = "source-name: _buddyEquipUnlockBitmask"]
  pub _buddy_equip_unlock_bitmask: [u8; 13],
  pub __pad_0: [u8; 1],
  #[doc = "source-name: _buddyEquipRowIds"]
  pub _buddy_equip_row_ids: [u8; 3],
  #[doc = "source-name: _name"]
  pub _name: [u8; 21],
  pub __pad_1: [u8; 2],
  #[doc = "source-name: CurrentXP"]
  pub current_xp: u32,
  #[doc = "source-name: Rank"]
  pub rank: u8,
  #[doc = "source-name: Stars"]
  pub stars: u8,
  #[doc = "source-name: SkillPoints"]
  pub skill_points: u8,
  #[doc = "source-name: _levels"]
  pub _levels: [u8; 3],
  #[doc = "source-name: ActiveCommand"]
  pub active_command: u8,
  #[doc = "source-name: FavoriteFeed"]
  pub favorite_feed: u8,
  #[doc = "source-name: CurrentColorStainId"]
  pub current_color_stain_id: u8,
  #[doc = "source-name: Mounted"]
  pub mounted: u8,
  pub __tail: [u8; 14]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DutyHelperInfo {
  #[doc = "source-name: DutyHelpers"]
  pub duty_helpers: *mut crate::native::client::game::ui::buddy_members::BuddyMember,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: HasHelpers"]
  pub has_helpers: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: _ENpcIds"]
  pub _e_npc_ids: [u32; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PetInfo {
  #[doc = "source-name: Pet"]
  pub pet: *mut crate::native::client::game::ui::buddy_members::BuddyMember,
  #[doc = "source-name: Order"]
  pub order: u8,
  #[doc = "source-name: Stance"]
  pub stance: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::CompanionInfo {
  /// source-name: IsBuddyEquipUnlocked
  /// Generated native callable for IsBuddyEquipUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_buddy_equip_unlocked_c17b6685d6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    buddy_equip_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c17b6685d624>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, buddy_equip_id) });
    }
  }
}