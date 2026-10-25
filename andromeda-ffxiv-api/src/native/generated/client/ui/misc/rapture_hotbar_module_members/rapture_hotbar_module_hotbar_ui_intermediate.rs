// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct HotbarUIIntermediate {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarUIIntermediate {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HotbarUIIntermediateBytes {
  pub __storage: [u8; 67]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarUIIntermediateBytes {
  pub const SOURCE_EXTENT: usize = 67;
  pub const SOURCE_STRIDE: usize = 67;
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: ActionAvailable1"]
  pub const ACTION_AVAILABLE1_OFFSET: usize = 62;
  #[doc = "source-name: ActionAvailable1"]
  pub fn action_available1(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::ACTION_AVAILABLE1_OFFSET..Self::ACTION_AVAILABLE1_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ActionAvailable1"]
  pub fn set_action_available1(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ACTION_AVAILABLE1_OFFSET..Self::ACTION_AVAILABLE1_OFFSET + 1)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: ActionAvailable2"]
  pub const ACTION_AVAILABLE2_OFFSET: usize = 63;
  #[doc = "source-name: ActionAvailable2"]
  pub fn action_available2(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::ACTION_AVAILABLE2_OFFSET..Self::ACTION_AVAILABLE2_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ActionAvailable2"]
  pub fn set_action_available2(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ACTION_AVAILABLE2_OFFSET..Self::ACTION_AVAILABLE2_OFFSET + 1)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: ActionId"]
  pub const ACTION_ID_OFFSET: usize = 20;
  #[doc = "source-name: ActionId"]
  pub fn action_id(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::ACTION_ID_OFFSET..Self::ACTION_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ActionId"]
  pub fn set_action_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ACTION_ID_OFFSET..Self::ACTION_ID_OFFSET + 4)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: ActionTargetSatisfied"]
  pub const ACTION_TARGET_SATISFIED_OFFSET: usize = 64;
  #[doc = "source-name: ActionTargetSatisfied"]
  pub fn action_target_satisfied(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::ACTION_TARGET_SATISFIED_OFFSET..Self::ACTION_TARGET_SATISFIED_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ActionTargetSatisfied"]
  pub fn set_action_target_satisfied(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ACTION_TARGET_SATISFIED_OFFSET..Self::ACTION_TARGET_SATISFIED_OFFSET + 1)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: ChargePercent"]
  pub const CHARGE_PERCENT_OFFSET: usize = 44;
  #[doc = "source-name: ChargePercent"]
  pub fn charge_percent(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::CHARGE_PERCENT_OFFSET..Self::CHARGE_PERCENT_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ChargePercent"]
  pub fn set_charge_percent(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CHARGE_PERCENT_OFFSET..Self::CHARGE_PERCENT_OFFSET + 4)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: CooldownMode"]
  pub const COOLDOWN_MODE_OFFSET: usize = 28;
  #[doc = "source-name: CooldownMode"]
  pub fn cooldown_mode(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::COOLDOWN_MODE_OFFSET..Self::COOLDOWN_MODE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CooldownMode"]
  pub fn set_cooldown_mode(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::COOLDOWN_MODE_OFFSET..Self::COOLDOWN_MODE_OFFSET + 4)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: CooldownPercent"]
  pub const COOLDOWN_PERCENT_OFFSET: usize = 36;
  #[doc = "source-name: CooldownPercent"]
  pub fn cooldown_percent(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::COOLDOWN_PERCENT_OFFSET..Self::COOLDOWN_PERCENT_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CooldownPercent"]
  pub fn set_cooldown_percent(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::COOLDOWN_PERCENT_OFFSET..Self::COOLDOWN_PERCENT_OFFSET + 4)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: CooldownSeconds"]
  pub const COOLDOWN_SECONDS_OFFSET: usize = 32;
  #[doc = "source-name: CooldownSeconds"]
  pub fn cooldown_seconds(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::COOLDOWN_SECONDS_OFFSET..Self::COOLDOWN_SECONDS_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CooldownSeconds"]
  pub fn set_cooldown_seconds(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::COOLDOWN_SECONDS_OFFSET..Self::COOLDOWN_SECONDS_OFFSET + 4)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: CostDisplayMode"]
  pub const COST_DISPLAY_MODE_OFFSET: usize = 61;
  #[doc = "source-name: CostDisplayMode"]
  pub fn cost_display_mode(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::COST_DISPLAY_MODE_OFFSET..Self::COST_DISPLAY_MODE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CostDisplayMode"]
  pub fn set_cost_display_mode(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::COST_DISPLAY_MODE_OFFSET..Self::COST_DISPLAY_MODE_OFFSET + 1)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: CostText"]
  pub const COST_TEXT_OFFSET: usize = 8;
  #[doc = "source-name: CostText"]
  pub fn cost_text(&self) -> Option<*const core::ffi::c_char> {
    let bytes = self.__storage.get(Self::COST_TEXT_OFFSET..Self::COST_TEXT_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CostText"]
  pub fn set_cost_text(&mut self, value: *const core::ffi::c_char) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::COST_TEXT_OFFSET..Self::COST_TEXT_OFFSET + 8)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: CostType"]
  pub const COST_TYPE_OFFSET: usize = 60;
  #[doc = "source-name: CostType"]
  pub fn cost_type(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::COST_TYPE_OFFSET..Self::COST_TYPE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CostType"]
  pub fn set_cost_type(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::COST_TYPE_OFFSET..Self::COST_TYPE_OFFSET + 1)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: CostValue"]
  pub const COST_VALUE_OFFSET: usize = 56;
  #[doc = "source-name: CostValue"]
  pub fn cost_value(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::COST_VALUE_OFFSET..Self::COST_VALUE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CostValue"]
  pub fn set_cost_value(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::COST_VALUE_OFFSET..Self::COST_VALUE_OFFSET + 4)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: CurrentChargeCount"]
  pub const CURRENT_CHARGE_COUNT_OFFSET: usize = 52;
  #[doc = "source-name: CurrentChargeCount"]
  pub fn current_charge_count(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::CURRENT_CHARGE_COUNT_OFFSET..Self::CURRENT_CHARGE_COUNT_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CurrentChargeCount"]
  pub fn set_current_charge_count(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CURRENT_CHARGE_COUNT_OFFSET..Self::CURRENT_CHARGE_COUNT_OFFSET + 4)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: CurrentCharges"]
  pub const CURRENT_CHARGES_OFFSET: usize = 52;
  #[doc = "source-name: CurrentCharges"]
  pub fn current_charges(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::CURRENT_CHARGES_OFFSET..Self::CURRENT_CHARGES_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CurrentCharges"]
  pub fn set_current_charges(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CURRENT_CHARGES_OFFSET..Self::CURRENT_CHARGES_OFFSET + 4)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: DrawAnts"]
  pub const DRAW_ANTS_OFFSET: usize = 65;
  #[doc = "source-name: DrawAnts"]
  pub fn draw_ants(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::DRAW_ANTS_OFFSET..Self::DRAW_ANTS_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: DrawAnts"]
  pub fn set_draw_ants(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::DRAW_ANTS_OFFSET..Self::DRAW_ANTS_OFFSET + 1)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: IconId"]
  pub const ICON_ID_OFFSET: usize = 24;
  #[doc = "source-name: IconId"]
  pub fn icon_id(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::ICON_ID_OFFSET..Self::ICON_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: IconId"]
  pub fn set_icon_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::ICON_ID_OFFSET..Self::ICON_ID_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: IntermediateActionType"]
  pub const INTERMEDIATE_ACTION_TYPE_OFFSET: usize = 16;
  #[doc = "source-name: IntermediateActionType"]
  pub fn intermediate_action_type(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::INTERMEDIATE_ACTION_TYPE_OFFSET..Self::INTERMEDIATE_ACTION_TYPE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: IntermediateActionType"]
  pub fn set_intermediate_action_type(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::INTERMEDIATE_ACTION_TYPE_OFFSET..Self::INTERMEDIATE_ACTION_TYPE_OFFSET + 4)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: IsTransformationActionUsable"]
  pub const IS_TRANSFORMATION_ACTION_USABLE_OFFSET: usize = 66;
  #[doc = "source-name: IsTransformationActionUsable"]
  pub fn is_transformation_action_usable(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::IS_TRANSFORMATION_ACTION_USABLE_OFFSET..Self::IS_TRANSFORMATION_ACTION_USABLE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: IsTransformationActionUsable"]
  pub fn set_is_transformation_action_usable(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::IS_TRANSFORMATION_ACTION_USABLE_OFFSET..Self::IS_TRANSFORMATION_ACTION_USABLE_OFFSET + 1)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: LastChargePercent"]
  pub const LAST_CHARGE_PERCENT_OFFSET: usize = 48;
  #[doc = "source-name: LastChargePercent"]
  pub fn last_charge_percent(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::LAST_CHARGE_PERCENT_OFFSET..Self::LAST_CHARGE_PERCENT_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: LastChargePercent"]
  pub fn set_last_charge_percent(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::LAST_CHARGE_PERCENT_OFFSET..Self::LAST_CHARGE_PERCENT_OFFSET + 4)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: LastCooldownPercent"]
  pub const LAST_COOLDOWN_PERCENT_OFFSET: usize = 40;
  #[doc = "source-name: LastCooldownPercent"]
  pub fn last_cooldown_percent(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::LAST_COOLDOWN_PERCENT_OFFSET..Self::LAST_COOLDOWN_PERCENT_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: LastCooldownPercent"]
  pub fn set_last_cooldown_percent(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::LAST_COOLDOWN_PERCENT_OFFSET..Self::LAST_COOLDOWN_PERCENT_OFFSET + 4)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: PopUpHelpText"]
  pub const POP_UP_HELP_TEXT_OFFSET: usize = 0;
  #[doc = "source-name: PopUpHelpText"]
  pub fn pop_up_help_text(&self) -> Option<*const core::ffi::c_char> {
    let bytes = self
      .__storage
      .get(Self::POP_UP_HELP_TEXT_OFFSET..Self::POP_UP_HELP_TEXT_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: PopUpHelpText"]
  pub fn set_pop_up_help_text(&mut self, value: *const core::ffi::c_char) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::POP_UP_HELP_TEXT_OFFSET..Self::POP_UP_HELP_TEXT_OFFSET + 8)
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
impl HotbarUIIntermediateBytes {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 16;
  #[doc = "source-name: Type"]
  pub fn type_(
    &self
  ) -> Option<crate::native::client::ui::misc::rapture_hotbar_module_members::hotbar_ui_intermediate_members::SlotType>
  {
    let bytes = self.__storage.get(Self::TYPE__OFFSET..Self::TYPE__OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Type"]
  pub fn set_type_(
    &mut self,
    value: crate::native::client::ui::misc::rapture_hotbar_module_members::hotbar_ui_intermediate_members::SlotType
  ) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::TYPE__OFFSET..Self::TYPE__OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarUIIntermediate {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_a89feaa47f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<
    *mut crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarUIIntermediate,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a89feaa47fbd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarUIIntermediate = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}