// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct SatisfactionSupplyManager {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SatisfactionSupplyManager {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SatisfactionSupplyManagerBytes {
  pub __storage: [u8; 807]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SatisfactionSupplyManagerBytes {
  pub const SOURCE_EXTENT: usize = 807;
  pub const SOURCE_STRIDE: usize = 807;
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
impl SatisfactionSupplyManagerBytes {
  #[doc = "source-name: BonusGuaranteeRowId"]
  pub const BONUS_GUARANTEE_ROW_ID_OFFSET: usize = 1;
  #[doc = "source-name: BonusGuaranteeRowId"]
  pub fn bonus_guarantee_row_id(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::BONUS_GUARANTEE_ROW_ID_OFFSET..Self::BONUS_GUARANTEE_ROW_ID_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: BonusGuaranteeRowId"]
  pub fn set_bonus_guarantee_row_id(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::BONUS_GUARANTEE_ROW_ID_OFFSET..Self::BONUS_GUARANTEE_ROW_ID_OFFSET + 1)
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
impl SatisfactionSupplyManagerBytes {
  #[doc = "source-name: CurrentNpc"]
  pub const CURRENT_NPC_OFFSET: usize = 50;
  #[doc = "source-name: CurrentNpc"]
  pub fn current_npc(&self) -> Option<i16> {
    let bytes = self
      .__storage
      .get(Self::CURRENT_NPC_OFFSET..Self::CURRENT_NPC_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CurrentNpc"]
  pub fn set_current_npc(&mut self, value: i16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CURRENT_NPC_OFFSET..Self::CURRENT_NPC_OFFSET + 2)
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
impl SatisfactionSupplyManagerBytes {
  #[doc = "source-name: CurrentNpcInitDone"]
  pub const CURRENT_NPC_INIT_DONE_OFFSET: usize = 71;
  #[doc = "source-name: CurrentNpcInitDone"]
  pub fn current_npc_init_done(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::CURRENT_NPC_INIT_DONE_OFFSET..Self::CURRENT_NPC_INIT_DONE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CurrentNpcInitDone"]
  pub fn set_current_npc_init_done(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CURRENT_NPC_INIT_DONE_OFFSET..Self::CURRENT_NPC_INIT_DONE_OFFSET + 1)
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
impl SatisfactionSupplyManagerBytes {
  #[doc = "source-name: CurrentNpcInitInProgress"]
  pub const CURRENT_NPC_INIT_IN_PROGRESS_OFFSET: usize = 70;
  #[doc = "source-name: CurrentNpcInitInProgress"]
  pub fn current_npc_init_in_progress(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::CURRENT_NPC_INIT_IN_PROGRESS_OFFSET..Self::CURRENT_NPC_INIT_IN_PROGRESS_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CurrentNpcInitInProgress"]
  pub fn set_current_npc_init_in_progress(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CURRENT_NPC_INIT_IN_PROGRESS_OFFSET..Self::CURRENT_NPC_INIT_IN_PROGRESS_OFFSET + 1)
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
impl SatisfactionSupplyManagerBytes {
  #[doc = "source-name: CurrentSupplyRowId"]
  pub const CURRENT_SUPPLY_ROW_ID_OFFSET: usize = 52;
  #[doc = "source-name: CurrentSupplyRowId"]
  pub fn current_supply_row_id(&self) -> Option<i16> {
    let bytes = self
      .__storage
      .get(Self::CURRENT_SUPPLY_ROW_ID_OFFSET..Self::CURRENT_SUPPLY_ROW_ID_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CurrentSupplyRowId"]
  pub fn set_current_supply_row_id(&mut self, value: i16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CURRENT_SUPPLY_ROW_ID_OFFSET..Self::CURRENT_SUPPLY_ROW_ID_OFFSET + 2)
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
impl SatisfactionSupplyManagerBytes {
  #[doc = "source-name: FixedRandom"]
  pub const FIXED_RANDOM_OFFSET: usize = 112;
  #[doc = "source-name: FixedRandom"]
  pub fn fixed_random(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::FIXED_RANDOM_OFFSET..Self::FIXED_RANDOM_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: FixedRandom"]
  pub fn set_fixed_random(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::FIXED_RANDOM_OFFSET..Self::FIXED_RANDOM_OFFSET + 4)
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
impl SatisfactionSupplyManagerBytes {
  #[doc = "source-name: SupplySeed"]
  pub const SUPPLY_SEED_OFFSET: usize = 0;
  #[doc = "source-name: SupplySeed"]
  pub fn supply_seed(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::SUPPLY_SEED_OFFSET..Self::SUPPLY_SEED_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: SupplySeed"]
  pub fn set_supply_seed(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SUPPLY_SEED_OFFSET..Self::SUPPLY_SEED_OFFSET + 1)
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
impl SatisfactionSupplyManagerBytes {
  #[doc = "source-name: TimeAdjustmentForBonusGuarantee"]
  pub const TIME_ADJUSTMENT_FOR_BONUS_GUARANTEE_OFFSET: usize = 116;
  #[doc = "source-name: TimeAdjustmentForBonusGuarantee"]
  pub fn time_adjustment_for_bonus_guarantee(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::TIME_ADJUSTMENT_FOR_BONUS_GUARANTEE_OFFSET..Self::TIME_ADJUSTMENT_FOR_BONUS_GUARANTEE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: TimeAdjustmentForBonusGuarantee"]
  pub fn set_time_adjustment_for_bonus_guarantee(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::TIME_ADJUSTMENT_FOR_BONUS_GUARANTEE_OFFSET..Self::TIME_ADJUSTMENT_FOR_BONUS_GUARANTEE_OFFSET + 4)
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
impl SatisfactionSupplyManagerBytes {
  #[doc = "source-name: _currentSupplyRewardRowIds"]
  pub const _CURRENT_SUPPLY_REWARD_ROW_IDS_OFFSET: usize = 62;
  #[doc = "source-name: _currentSupplyRewardRowIds"]
  pub fn _current_supply_reward_row_ids(&self) -> Option<[i16; 4]> {
    let bytes = self
      .__storage
      .get(Self::_CURRENT_SUPPLY_REWARD_ROW_IDS_OFFSET..Self::_CURRENT_SUPPLY_REWARD_ROW_IDS_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _currentSupplyRewardRowIds"]
  pub fn set__current_supply_reward_row_ids(&mut self, value: [i16; 4]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_CURRENT_SUPPLY_REWARD_ROW_IDS_OFFSET..Self::_CURRENT_SUPPLY_REWARD_ROW_IDS_OFFSET + 8)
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
impl SatisfactionSupplyManagerBytes {
  #[doc = "source-name: _currentSupplySubRowIds"]
  pub const _CURRENT_SUPPLY_SUB_ROW_IDS_OFFSET: usize = 54;
  #[doc = "source-name: _currentSupplySubRowIds"]
  pub fn _current_supply_sub_row_ids(&self) -> Option<[i16; 4]> {
    let bytes = self
      .__storage
      .get(Self::_CURRENT_SUPPLY_SUB_ROW_IDS_OFFSET..Self::_CURRENT_SUPPLY_SUB_ROW_IDS_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _currentSupplySubRowIds"]
  pub fn set__current_supply_sub_row_ids(&mut self, value: [i16; 4]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_CURRENT_SUPPLY_SUB_ROW_IDS_OFFSET..Self::_CURRENT_SUPPLY_SUB_ROW_IDS_OFFSET + 8)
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
impl SatisfactionSupplyManagerBytes {
  #[doc = "source-name: _satisfaction"]
  pub const _SATISFACTION_OFFSET: usize = 2;
  #[doc = "source-name: _satisfaction"]
  pub fn _satisfaction(&self) -> Option<[u16; 12]> {
    let bytes = self
      .__storage
      .get(Self::_SATISFACTION_OFFSET..Self::_SATISFACTION_OFFSET + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _satisfaction"]
  pub fn set__satisfaction(&mut self, value: [u16; 12]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_SATISFACTION_OFFSET..Self::_SATISFACTION_OFFSET + 24)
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
impl SatisfactionSupplyManagerBytes {
  #[doc = "source-name: _satisfactionRanks"]
  pub const _SATISFACTION_RANKS_OFFSET: usize = 26;
  #[doc = "source-name: _satisfactionRanks"]
  pub fn _satisfaction_ranks(&self) -> Option<[u8; 12]> {
    let bytes = self
      .__storage
      .get(Self::_SATISFACTION_RANKS_OFFSET..Self::_SATISFACTION_RANKS_OFFSET + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _satisfactionRanks"]
  pub fn set__satisfaction_ranks(&mut self, value: [u8; 12]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_SATISFACTION_RANKS_OFFSET..Self::_SATISFACTION_RANKS_OFFSET + 12)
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
impl SatisfactionSupplyManagerBytes {
  #[doc = "source-name: _usedAllowances"]
  pub const _USED_ALLOWANCES_OFFSET: usize = 38;
  #[doc = "source-name: _usedAllowances"]
  pub fn _used_allowances(&self) -> Option<[u8; 12]> {
    let bytes = self
      .__storage
      .get(Self::_USED_ALLOWANCES_OFFSET..Self::_USED_ALLOWANCES_OFFSET + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _usedAllowances"]
  pub fn set__used_allowances(&mut self, value: [u8; 12]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_USED_ALLOWANCES_OFFSET..Self::_USED_ALLOWANCES_OFFSET + 12)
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
impl crate::native::client::game::SatisfactionSupplyManager {
  /// source-name: GetResetTimestamp
  /// Generated native callable for GetResetTimestamp.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_reset_timestamp_9aa4d4ed02<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9aa4d4ed02b5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::SatisfactionSupplyManager {
  /// source-name: GetUsedAllowances
  /// Generated native callable for GetUsedAllowances.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_used_allowances_753ea74b28<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_753ea74b28e2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::SatisfactionSupplyManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_b4257413e5<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_b4257413e5b5>()?;
    __andromeda_prepared.revalidate(context)
  }
}