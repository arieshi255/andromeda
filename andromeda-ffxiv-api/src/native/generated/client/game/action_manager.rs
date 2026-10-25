// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ActionManager {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: AnimationLock"]
  pub animation_lock: f32,
  #[doc = "source-name: CompanionActionCooldown"]
  pub companion_action_cooldown: f32,
  #[doc = "source-name: BuddyActionCooldown"]
  pub buddy_action_cooldown: f32,
  #[doc = "source-name: PetActionCooldown"]
  pub pet_action_cooldown: f32,
  #[doc = "source-name: NumPetActionsOnCooldown"]
  pub num_pet_actions_on_cooldown: u8,
  pub __pad_1: [u8; 11],
  #[doc = "source-name: CastSpellId"]
  pub cast_spell_id: u32,
  #[doc = "source-name: CastActionType"]
  pub cast_action_type: crate::native::client::game::ActionType,
  #[doc = "source-name: CastActionId"]
  pub cast_action_id: u32,
  #[doc = "source-name: CastTimeElapsed"]
  pub cast_time_elapsed: f32,
  #[doc = "source-name: CastTimeTotal"]
  pub cast_time_total: f32,
  #[doc = "source-name: CastTargetId"]
  pub cast_target_id: crate::native::client::game::object::GameObjectId,
  #[doc = "source-name: CastTargetPosition"]
  pub cast_target_position: crate::native::interop::framework::Vector3,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: CastRotation"]
  pub cast_rotation: f32,
  pub __pad_3: [u8; 12],
  #[doc = "source-name: Combo"]
  pub combo: crate::native::client::game::ComboDetail,
  #[doc = "source-name: ActionQueued"]
  pub action_queued: u8,
  pub __pad_4: [u8; 3],
  #[doc = "source-name: QueuedActionType"]
  pub queued_action_type: crate::native::client::game::ActionType,
  #[doc = "source-name: QueuedActionId"]
  pub queued_action_id: u32,
  pub __pad_5: [u8; 4],
  #[doc = "source-name: QueuedTargetId"]
  pub queued_target_id: crate::native::client::game::object::GameObjectId,
  #[doc = "source-name: QueuedExtraParam"]
  pub queued_extra_param: u32,
  #[doc = "source-name: QueueType"]
  pub queue_type: crate::native::client::game::action_manager_members::UseActionMode,
  #[doc = "source-name: QueuedComboRouteId"]
  pub queued_combo_route_id: u32,
  pub __pad_6: [u8; 4],
  #[doc = "source-name: AreaTargetingActionId"]
  pub area_targeting_action_id: u32,
  #[doc = "source-name: AreaTargetingActionType"]
  pub area_targeting_action_type: crate::native::client::game::ActionType,
  #[doc = "source-name: AreaTargetingSpellId"]
  pub area_targeting_spell_id: u32,
  pub __pad_7: [u8; 4],
  #[doc = "source-name: AreaTargetingExecuteAtObject"]
  pub area_targeting_execute_at_object: crate::native::client::game::object::GameObjectId,
  pub __pad_8: [u8; 8],
  #[doc = "source-name: AreaTargetingVfx1"]
  pub area_targeting_vfx1: *mut crate::native::client::graphics::vfx::VfxData,
  #[doc = "source-name: AreaTargetingVfx2"]
  pub area_targeting_vfx2: *mut crate::native::client::graphics::vfx::VfxData,
  #[doc = "source-name: AreaTargetingExecuteAtCursor"]
  pub area_targeting_execute_at_cursor: u8,
  pub __pad_9: [u8; 47],
  #[doc = "source-name: BallistaActive"]
  pub ballista_active: u8,
  #[doc = "source-name: BallistaRowId"]
  pub ballista_row_id: u8,
  pub __pad_10: [u8; 14],
  #[doc = "source-name: BallistaOrigin"]
  pub ballista_origin: crate::native::interop::framework::Vector3,
  pub __pad_11: [u8; 4],
  #[doc = "source-name: BallistaRefAngle"]
  pub ballista_ref_angle: f32,
  #[doc = "source-name: BallistaRadius"]
  pub ballista_radius: f32,
  #[doc = "source-name: BallistaEntityId"]
  pub ballista_entity_id: u32,
  pub __pad_12: [u8; 4],
  #[doc = "source-name: LastUsedActionSequence"]
  pub last_used_action_sequence: u16,
  #[doc = "source-name: LastHandledActionSequence"]
  pub last_handled_action_sequence: u16,
  #[doc = "source-name: _blueMageActions"]
  pub _blue_mage_actions: [u32; 24],
  #[doc = "source-name: _beastmasterPets"]
  pub _beastmaster_pets: [u8; 3],
  pub __pad_13: [u8; 1],
  #[doc = "source-name: _cooldowns"]
  pub _cooldowns: [crate::native::client::game::RecastDetail; 80],
  #[doc = "source-name: _procTimers"]
  pub _proc_timers: [f32; 5],
  pub __pad_14: [u8; 16],
  #[doc = "source-name: DistanceToTargetHitbox"]
  pub distance_to_target_hitbox: f32,
  pub __tail: [u8; 16]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ActionType(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: Action"]
  pub const ACTION: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: BgcArmyAction"]
  pub const BGC_ARMY_ACTION: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: BuddyAction"]
  pub const BUDDY_ACTION: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: ChocoboRaceAbility"]
  pub const CHOCOBO_RACE_ABILITY: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: ChocoboRaceItem"]
  pub const CHOCOBO_RACE_ITEM: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: Companion"]
  pub const COMPANION: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: CraftAction"]
  pub const CRAFT_ACTION: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: EventAction"]
  pub const EVENT_ACTION: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: EventItem"]
  pub const EVENT_ITEM: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: FieldMarker"]
  pub const FIELD_MARKER: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: GeneralAction"]
  pub const GENERAL_ACTION: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: Item"]
  pub const ITEM: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: MainCommand"]
  pub const MAIN_COMMAND: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: Mount"]
  pub const MOUNT: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: Ornament"]
  pub const ORNAMENT: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: PetAction"]
  pub const PET_ACTION: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: PvPAction"]
  pub const PV_P_ACTION: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: Unk10"]
  pub const UNK10: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: Unk12"]
  pub const UNK12: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  #[doc = "source-name: Unk18"]
  pub const UNK18: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionType {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ComboDetail {
  #[doc = "source-name: Timer"]
  pub timer: f32,
  #[doc = "source-name: Action"]
  pub action: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CooldownDisplayType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CooldownDisplayType {
  #[doc = "source-name: GcdMultiCharge"]
  pub const GCD_MULTI_CHARGE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CooldownDisplayType {
  #[doc = "source-name: GcdSingleCharge"]
  pub const GCD_SINGLE_CHARGE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CooldownDisplayType {
  #[doc = "source-name: NonGcd"]
  pub const NON_GCD: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CooldownDisplayType {
  #[doc = "source-name: SpecialCharge"]
  pub const SPECIAL_CHARGE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CooldownDisplayType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct HotbarCooldownInfo {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarCooldownInfo {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HotbarCooldownInfoBytes {
  pub __storage: [u8; 26]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarCooldownInfoBytes {
  pub const SOURCE_EXTENT: usize = 26;
  pub const SOURCE_STRIDE: usize = 26;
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
impl HotbarCooldownInfoBytes {
  #[doc = "source-name: AdditionalElapsedTime"]
  pub const ADDITIONAL_ELAPSED_TIME_OFFSET: usize = 8;
  #[doc = "source-name: AdditionalElapsedTime"]
  pub fn additional_elapsed_time(&self) -> Option<f32> {
    let bytes = self
      .__storage
      .get(Self::ADDITIONAL_ELAPSED_TIME_OFFSET..Self::ADDITIONAL_ELAPSED_TIME_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: AdditionalElapsedTime"]
  pub fn set_additional_elapsed_time(&mut self, value: f32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ADDITIONAL_ELAPSED_TIME_OFFSET..Self::ADDITIONAL_ELAPSED_TIME_OFFSET + 4)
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
impl HotbarCooldownInfoBytes {
  #[doc = "source-name: AdditionalTotalTime"]
  pub const ADDITIONAL_TOTAL_TIME_OFFSET: usize = 12;
  #[doc = "source-name: AdditionalTotalTime"]
  pub fn additional_total_time(&self) -> Option<f32> {
    let bytes = self
      .__storage
      .get(Self::ADDITIONAL_TOTAL_TIME_OFFSET..Self::ADDITIONAL_TOTAL_TIME_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: AdditionalTotalTime"]
  pub fn set_additional_total_time(&mut self, value: f32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ADDITIONAL_TOTAL_TIME_OFFSET..Self::ADDITIONAL_TOTAL_TIME_OFFSET + 4)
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
impl HotbarCooldownInfoBytes {
  #[doc = "source-name: CooldownActive"]
  pub const COOLDOWN_ACTIVE_OFFSET: usize = 24;
  #[doc = "source-name: CooldownActive"]
  pub fn cooldown_active(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::COOLDOWN_ACTIVE_OFFSET..Self::COOLDOWN_ACTIVE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CooldownActive"]
  pub fn set_cooldown_active(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::COOLDOWN_ACTIVE_OFFSET..Self::COOLDOWN_ACTIVE_OFFSET + 1)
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
impl HotbarCooldownInfoBytes {
  #[doc = "source-name: CurrentMaxCharges"]
  pub const CURRENT_MAX_CHARGES_OFFSET: usize = 20;
  #[doc = "source-name: CurrentMaxCharges"]
  pub fn current_max_charges(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::CURRENT_MAX_CHARGES_OFFSET..Self::CURRENT_MAX_CHARGES_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CurrentMaxCharges"]
  pub fn set_current_max_charges(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CURRENT_MAX_CHARGES_OFFSET..Self::CURRENT_MAX_CHARGES_OFFSET + 4)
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
impl HotbarCooldownInfoBytes {
  #[doc = "source-name: DisplayType"]
  pub const DISPLAY_TYPE_OFFSET: usize = 16;
  #[doc = "source-name: DisplayType"]
  pub fn display_type(&self) -> Option<crate::native::client::game::CooldownDisplayType> {
    let bytes = self
      .__storage
      .get(Self::DISPLAY_TYPE_OFFSET..Self::DISPLAY_TYPE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: DisplayType"]
  pub fn set_display_type(&mut self, value: crate::native::client::game::CooldownDisplayType) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::DISPLAY_TYPE_OFFSET..Self::DISPLAY_TYPE_OFFSET + 4)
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
impl HotbarCooldownInfoBytes {
  #[doc = "source-name: IsGcd"]
  pub const IS_GCD_OFFSET: usize = 25;
  #[doc = "source-name: IsGcd"]
  pub fn is_gcd(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::IS_GCD_OFFSET..Self::IS_GCD_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: IsGcd"]
  pub fn set_is_gcd(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::IS_GCD_OFFSET..Self::IS_GCD_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarCooldownInfoBytes {
  #[doc = "source-name: PrimaryElapsedTime"]
  pub const PRIMARY_ELAPSED_TIME_OFFSET: usize = 0;
  #[doc = "source-name: PrimaryElapsedTime"]
  pub fn primary_elapsed_time(&self) -> Option<f32> {
    let bytes = self
      .__storage
      .get(Self::PRIMARY_ELAPSED_TIME_OFFSET..Self::PRIMARY_ELAPSED_TIME_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: PrimaryElapsedTime"]
  pub fn set_primary_elapsed_time(&mut self, value: f32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PRIMARY_ELAPSED_TIME_OFFSET..Self::PRIMARY_ELAPSED_TIME_OFFSET + 4)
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
impl HotbarCooldownInfoBytes {
  #[doc = "source-name: PrimaryTotalTime"]
  pub const PRIMARY_TOTAL_TIME_OFFSET: usize = 4;
  #[doc = "source-name: PrimaryTotalTime"]
  pub fn primary_total_time(&self) -> Option<f32> {
    let bytes = self
      .__storage
      .get(Self::PRIMARY_TOTAL_TIME_OFFSET..Self::PRIMARY_TOTAL_TIME_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: PrimaryTotalTime"]
  pub fn set_primary_total_time(&mut self, value: f32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PRIMARY_TOTAL_TIME_OFFSET..Self::PRIMARY_TOTAL_TIME_OFFSET + 4)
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
#[repr(C, align(4))]
pub struct RecastDetail {
  #[doc = "source-name: IsActive"]
  pub is_active: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: ActionId"]
  pub action_id: u32,
  #[doc = "source-name: Elapsed"]
  pub elapsed: f32,
  #[doc = "source-name: Total"]
  pub total: f32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: AssignBlueMageActionToSlot
  /// Generated native callable for AssignBlueMageActionToSlot.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn assign_blue_mage_action_to_slot_a63edad403<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot: i32,
    action_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a63edad40360>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, slot, action_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: AutoFaceTargetPosition
  /// Generated native callable for AutoFaceTargetPosition.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn auto_face_target_position_188bb0d426<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    position: *mut crate::native::interop::framework::Vector3,
    follow_target_id: u64
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_188bb0d4265d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::interop::framework::Vector3,
        u64
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, position, follow_target_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: CanUseActionOnTarget
  /// Generated native callable for CanUseActionOnTarget.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn can_use_action_on_target_f8d74cc5fc<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    action_id: u32,
    target: *mut crate::native::client::game::object::GameObject
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f8d74cc5fc2f>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        u32,
        *mut crate::native::client::game::object::GameObject
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(action_id, target) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: GetActionInRangeOrLoS
  /// Generated native callable for GetActionInRangeOrLoS.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_action_in_range_or_lo_s_35af922e13<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    action_id: u32,
    source_object: *mut crate::native::client::game::object::GameObject,
    target_object: *mut crate::native::client::game::object::GameObject
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_35af922e132c>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        u32,
        *mut crate::native::client::game::object::GameObject,
        *mut crate::native::client::game::object::GameObject
      ) -> u32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(action_id, source_object, target_object) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: GetActionRange
  /// Generated native callable for GetActionRange.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_action_range_c47af653cb<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    action_id: u32
  ) -> Result<f32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c47af653cbea>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u32) -> f32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(action_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: GetActiveBlueMageActionInSlot
  /// Generated native callable for GetActiveBlueMageActionInSlot.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_active_blue_mage_action_in_slot_e42761e8d1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot: i32
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e42761e8d18e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, slot) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: GetAdjustedActionId
  /// Generated native callable for GetAdjustedActionId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_adjusted_action_id_21fb2f3969<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    action_id: u32
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_21fb2f3969fd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, action_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: GetCurrentCharges
  /// Generated native callable for GetCurrentCharges.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_current_charges_a60f1f51f7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    action_id: u32
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a60f1f51f7e2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, action_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: GetExtraParamForSummonAction
  /// Generated native callable for GetExtraParamForSummonAction.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_extra_param_for_summon_action_6f18dc62b6<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    action_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6f18dc62b62a>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(action_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: GetGroundPositionForCursor
  /// Generated native callable for GetGroundPositionForCursor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_ground_position_for_cursor_18a1aebae5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_position: *mut crate::native::interop::framework::Vector3
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_18a1aebae562>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::interop::framework::Vector3
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, out_position) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: GetMaxCharges
  /// Generated native callable for GetMaxCharges.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_max_charges_878755d64d<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    action_id: u32,
    level: u32
  ) -> Result<u16, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_878755d64d41>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u32, u32) -> u16 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(action_id, level) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: GetRecastGroup
  /// Generated native callable for GetRecastGroup.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_recast_group_7102db5aa3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    type_: i32,
    action_id: u32
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7102db5aa317>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, u32) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, type_, action_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: GetRecastGroupDetail
  /// Generated native callable for GetRecastGroupDetail.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_recast_group_detail_21be38c63a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    recast_group: i32
  ) -> Result<*mut crate::native::client::game::RecastDetail, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_21be38c63a60>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32
      ) -> *mut crate::native::client::game::RecastDetail = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, recast_group) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: GetRecastTimeForGroup
  /// Generated native callable for GetRecastTimeForGroup.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_recast_time_for_group_096e20ee48<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    recast_group_id: i32
  ) -> Result<f32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_096e20ee48b8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> f32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, recast_group_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_e7c41fa3bc<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_e7c41fa3bcea>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: OnCastCancelled
  /// Generated native callable for OnCastCancelled.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn on_cast_cancelled_f9ab032d70<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f9ab032d701c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: SetBlueMageActions
  /// Generated native callable for SetBlueMageActions.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_blue_mage_actions_886fbbd075<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    action_array: *mut u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_886fbbd07561>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, action_array) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: SwapBlueMageActionSlots
  /// Generated native callable for SwapBlueMageActionSlots.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn swap_blue_mage_action_slots_224cc8cd94<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot_a: i32,
    slot_b: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_224cc8cd94b4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, slot_a, slot_b) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ActionManager {
  /// source-name: Update
  /// Generated native callable for Update.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_0a56668531<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0a5666853147>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}