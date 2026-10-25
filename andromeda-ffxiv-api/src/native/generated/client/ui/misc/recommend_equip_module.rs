// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RecommendEquipModule {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: ClassJob"]
  pub const CLASS_JOB_OFFSET: usize = 124;
  #[doc = "source-name: ClassJob"]
  pub unsafe fn class_job(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_OFFSET).cast())
  }
  #[doc = "source-name: ClassJob"]
  pub unsafe fn set_class_job(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLASS_JOB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: CurrentSlotIndex"]
  pub const CURRENT_SLOT_INDEX_OFFSET: usize = 4;
  #[doc = "source-name: CurrentSlotIndex"]
  pub unsafe fn current_slot_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_SLOT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: CurrentSlotIndex"]
  pub unsafe fn set_current_slot_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_SLOT_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedBody"]
  pub const EQUIPPED_BODY_OFFSET: usize = 32;
  #[doc = "source-name: EquippedBody"]
  pub unsafe fn equipped_body(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_BODY_OFFSET).cast())
  }
  #[doc = "source-name: EquippedBody"]
  pub unsafe fn set_equipped_body(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPED_BODY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedEars"]
  pub const EQUIPPED_EARS_OFFSET: usize = 72;
  #[doc = "source-name: EquippedEars"]
  pub unsafe fn equipped_ears(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_EARS_OFFSET).cast())
  }
  #[doc = "source-name: EquippedEars"]
  pub unsafe fn set_equipped_ears(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPED_EARS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedFeet"]
  pub const EQUIPPED_FEET_OFFSET: usize = 64;
  #[doc = "source-name: EquippedFeet"]
  pub unsafe fn equipped_feet(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_FEET_OFFSET).cast())
  }
  #[doc = "source-name: EquippedFeet"]
  pub unsafe fn set_equipped_feet(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPED_FEET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedHands"]
  pub const EQUIPPED_HANDS_OFFSET: usize = 40;
  #[doc = "source-name: EquippedHands"]
  pub unsafe fn equipped_hands(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_HANDS_OFFSET).cast())
  }
  #[doc = "source-name: EquippedHands"]
  pub unsafe fn set_equipped_hands(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPED_HANDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedHead"]
  pub const EQUIPPED_HEAD_OFFSET: usize = 24;
  #[doc = "source-name: EquippedHead"]
  pub unsafe fn equipped_head(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_HEAD_OFFSET).cast())
  }
  #[doc = "source-name: EquippedHead"]
  pub unsafe fn set_equipped_head(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPED_HEAD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedLeftRing"]
  pub const EQUIPPED_LEFT_RING_OFFSET: usize = 96;
  #[doc = "source-name: EquippedLeftRing"]
  pub unsafe fn equipped_left_ring(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_LEFT_RING_OFFSET).cast())
  }
  #[doc = "source-name: EquippedLeftRing"]
  pub unsafe fn set_equipped_left_ring(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPED_LEFT_RING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedLegs"]
  pub const EQUIPPED_LEGS_OFFSET: usize = 56;
  #[doc = "source-name: EquippedLegs"]
  pub unsafe fn equipped_legs(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_LEGS_OFFSET).cast())
  }
  #[doc = "source-name: EquippedLegs"]
  pub unsafe fn set_equipped_legs(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPED_LEGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedMainHand"]
  pub const EQUIPPED_MAIN_HAND_OFFSET: usize = 8;
  #[doc = "source-name: EquippedMainHand"]
  pub unsafe fn equipped_main_hand(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_MAIN_HAND_OFFSET).cast())
  }
  #[doc = "source-name: EquippedMainHand"]
  pub unsafe fn set_equipped_main_hand(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPED_MAIN_HAND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedNeck"]
  pub const EQUIPPED_NECK_OFFSET: usize = 80;
  #[doc = "source-name: EquippedNeck"]
  pub unsafe fn equipped_neck(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_NECK_OFFSET).cast())
  }
  #[doc = "source-name: EquippedNeck"]
  pub unsafe fn set_equipped_neck(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPED_NECK_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedOffHand"]
  pub const EQUIPPED_OFF_HAND_OFFSET: usize = 16;
  #[doc = "source-name: EquippedOffHand"]
  pub unsafe fn equipped_off_hand(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_OFF_HAND_OFFSET).cast())
  }
  #[doc = "source-name: EquippedOffHand"]
  pub unsafe fn set_equipped_off_hand(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPED_OFF_HAND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedRightRing"]
  pub const EQUIPPED_RIGHT_RING_OFFSET: usize = 104;
  #[doc = "source-name: EquippedRightRing"]
  pub unsafe fn equipped_right_ring(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_RIGHT_RING_OFFSET).cast())
  }
  #[doc = "source-name: EquippedRightRing"]
  pub unsafe fn set_equipped_right_ring(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPED_RIGHT_RING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedSoulCrystal"]
  pub const EQUIPPED_SOUL_CRYSTAL_OFFSET: usize = 112;
  #[doc = "source-name: EquippedSoulCrystal"]
  pub unsafe fn equipped_soul_crystal(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_SOUL_CRYSTAL_OFFSET).cast())
  }
  #[doc = "source-name: EquippedSoulCrystal"]
  pub unsafe fn set_equipped_soul_crystal(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EQUIPPED_SOUL_CRYSTAL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedWaist"]
  pub const EQUIPPED_WAIST_OFFSET: usize = 48;
  #[doc = "source-name: EquippedWaist"]
  pub unsafe fn equipped_waist(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_WAIST_OFFSET).cast())
  }
  #[doc = "source-name: EquippedWaist"]
  pub unsafe fn set_equipped_waist(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPED_WAIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: EquippedWrist"]
  pub const EQUIPPED_WRIST_OFFSET: usize = 88;
  #[doc = "source-name: EquippedWrist"]
  pub unsafe fn equipped_wrist(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIPPED_WRIST_OFFSET).cast())
  }
  #[doc = "source-name: EquippedWrist"]
  pub unsafe fn set_equipped_wrist(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EQUIPPED_WRIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: GrandCompany"]
  pub const GRAND_COMPANY_OFFSET: usize = 125;
  #[doc = "source-name: GrandCompany"]
  pub unsafe fn grand_company(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRAND_COMPANY_OFFSET).cast())
  }
  #[doc = "source-name: GrandCompany"]
  pub unsafe fn set_grand_company(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GRAND_COMPANY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: IsSetupForDifferentClassJob"]
  pub const IS_SETUP_FOR_DIFFERENT_CLASS_JOB_OFFSET: usize = 1;
  #[doc = "source-name: IsSetupForDifferentClassJob"]
  pub unsafe fn is_setup_for_different_class_job(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_SETUP_FOR_DIFFERENT_CLASS_JOB_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsSetupForDifferentClassJob"]
  pub unsafe fn set_is_setup_for_different_class_job(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_SETUP_FOR_DIFFERENT_CLASS_JOB_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: IsUpdating"]
  pub const IS_UPDATING_OFFSET: usize = 0;
  #[doc = "source-name: IsUpdating"]
  pub unsafe fn is_updating(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_UPDATING_OFFSET).cast())
  }
  #[doc = "source-name: IsUpdating"]
  pub unsafe fn set_is_updating(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_UPDATING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: Level"]
  pub const LEVEL_OFFSET: usize = 120;
  #[doc = "source-name: Level"]
  pub unsafe fn level(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: Level"]
  pub unsafe fn set_level(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: PvpRank"]
  pub const PVP_RANK_OFFSET: usize = 126;
  #[doc = "source-name: PvpRank"]
  pub unsafe fn pvp_rank(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PVP_RANK_OFFSET).cast())
  }
  #[doc = "source-name: PvpRank"]
  pub unsafe fn set_pvp_rank(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PVP_RANK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: Race"]
  pub const RACE_OFFSET: usize = 122;
  #[doc = "source-name: Race"]
  pub unsafe fn race(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RACE_OFFSET).cast())
  }
  #[doc = "source-name: Race"]
  pub unsafe fn set_race(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RACE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: Sex"]
  pub const SEX_OFFSET: usize = 123;
  #[doc = "source-name: Sex"]
  pub unsafe fn sex(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEX_OFFSET).cast())
  }
  #[doc = "source-name: Sex"]
  pub unsafe fn set_sex(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecommendEquipModule {
  #[doc = "source-name: _recommendedItems"]
  pub const _RECOMMENDED_ITEMS_OFFSET: usize = 8;
  #[doc = "source-name: _recommendedItems"]
  pub unsafe fn _recommended_items(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_inventoryitem; 14] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_RECOMMENDED_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _recommendedItems"]
  pub unsafe fn set__recommended_items(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_inventoryitem; 14]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_RECOMMENDED_ITEMS_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::RecommendEquipModule {
  /// source-name: Clear
  /// Generated native callable for Clear.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_1eb94c2ce6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1eb94c2ce67d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::RecommendEquipModule {
  /// source-name: EquipRecommendedGear
  /// Generated native callable for EquipRecommendedGear.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn equip_recommended_gear_ad06e9ba95<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ad06e9ba9529>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::RecommendEquipModule {
  /// source-name: Setup
  /// Generated native callable for Setup.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_a3e3d999b9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    race: u8,
    sex: u8,
    level: u16,
    class_job: u8,
    grand_company: u8,
    pvp_rank: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a3e3d999b9a9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8, u16, u8, u8, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          race,
          sex,
          level,
          class_job,
          grand_company,
          pvp_rank
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::RecommendEquipModule {
  /// source-name: SetupForClassJob
  /// Generated native callable for SetupForClassJob.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_for_class_job_fed8612ef7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    class_job_id: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fed8612ef798>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, class_job_id) });
    }
  }
}