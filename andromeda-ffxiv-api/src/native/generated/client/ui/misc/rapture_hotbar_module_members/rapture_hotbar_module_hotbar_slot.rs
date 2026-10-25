// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DutyActionSlot {
  #[doc = "source-name: HotbarSlot"]
  pub hotbar_slot: crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot,
  #[doc = "source-name: PrimaryCostType"]
  pub primary_cost_type: u8,
  #[doc = "source-name: IsActive"]
  pub is_active: u8,
  pub __tail: [u8; 6]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.ApparentActionId"]
  pub const BASE_HOTBAR_SLOT_APPARENT_ACTION_ID_OFFSET: usize = 192;
  #[doc = "source-name: HotbarSlot.ApparentActionId"]
  pub unsafe fn base_hotbar_slot_apparent_action_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_APPARENT_ACTION_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.ApparentActionMode"]
  pub const BASE_HOTBAR_SLOT_APPARENT_ACTION_MODE_OFFSET: usize = 226;
  #[doc = "source-name: HotbarSlot.ApparentActionMode"]
  pub unsafe fn base_hotbar_slot_apparent_action_mode_ptr(
    &self
  ) -> *const crate::native::client::ui::misc::HotbarSlotApparentActionMode {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_APPARENT_ACTION_MODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.ApparentActionModeParam"]
  pub const BASE_HOTBAR_SLOT_APPARENT_ACTION_MODE_PARAM_OFFSET: usize = 196;
  #[doc = "source-name: HotbarSlot.ApparentActionModeParam"]
  pub unsafe fn base_hotbar_slot_apparent_action_mode_param_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_APPARENT_ACTION_MODE_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.ApparentSlotType"]
  pub const BASE_HOTBAR_SLOT_APPARENT_SLOT_TYPE_OFFSET: usize = 201;
  #[doc = "source-name: HotbarSlot.ApparentSlotType"]
  pub unsafe fn base_hotbar_slot_apparent_slot_type_ptr(
    &self
  ) -> *const crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_APPARENT_SLOT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.CommandId"]
  pub const BASE_HOTBAR_SLOT_COMMAND_ID_OFFSET: usize = 184;
  #[doc = "source-name: HotbarSlot.CommandId"]
  pub unsafe fn base_hotbar_slot_command_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_COMMAND_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.CommandType"]
  pub const BASE_HOTBAR_SLOT_COMMAND_TYPE_OFFSET: usize = 199;
  #[doc = "source-name: HotbarSlot.CommandType"]
  pub unsafe fn base_hotbar_slot_command_type_ptr(
    &self
  ) -> *const crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_COMMAND_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.CostDisplayMode"]
  pub const BASE_HOTBAR_SLOT_COST_DISPLAY_MODE_OFFSET: usize = 204;
  #[doc = "source-name: HotbarSlot.CostDisplayMode"]
  pub unsafe fn base_hotbar_slot_cost_display_mode_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_COST_DISPLAY_MODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.CostType"]
  pub const BASE_HOTBAR_SLOT_COST_TYPE_OFFSET: usize = 203;
  #[doc = "source-name: HotbarSlot.CostType"]
  pub unsafe fn base_hotbar_slot_cost_type_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_COST_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.CostValue"]
  pub const BASE_HOTBAR_SLOT_COST_VALUE_OFFSET: usize = 212;
  #[doc = "source-name: HotbarSlot.CostValue"]
  pub unsafe fn base_hotbar_slot_cost_value_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_COST_VALUE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.IconId"]
  pub const BASE_HOTBAR_SLOT_ICON_ID_OFFSET: usize = 208;
  #[doc = "source-name: HotbarSlot.IconId"]
  pub unsafe fn base_hotbar_slot_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.IsLoaded"]
  pub const BASE_HOTBAR_SLOT_IS_LOADED_OFFSET: usize = 227;
  #[doc = "source-name: HotbarSlot.IsLoaded"]
  pub unsafe fn base_hotbar_slot_is_loaded_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_IS_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.OriginalApparentActionId"]
  pub const BASE_HOTBAR_SLOT_ORIGINAL_APPARENT_ACTION_ID_OFFSET: usize = 188;
  #[doc = "source-name: HotbarSlot.OriginalApparentActionId"]
  pub unsafe fn base_hotbar_slot_original_apparent_action_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_ORIGINAL_APPARENT_ACTION_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.OriginalApparentSlotType"]
  pub const BASE_HOTBAR_SLOT_ORIGINAL_APPARENT_SLOT_TYPE_OFFSET: usize = 200;
  #[doc = "source-name: HotbarSlot.OriginalApparentSlotType"]
  pub unsafe fn base_hotbar_slot_original_apparent_slot_type_ptr(
    &self
  ) -> *const crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_ORIGINAL_APPARENT_SLOT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.PopUpHelp"]
  pub const BASE_HOTBAR_SLOT_POP_UP_HELP_OFFSET: usize = 0;
  #[doc = "source-name: HotbarSlot.PopUpHelp"]
  pub unsafe fn base_hotbar_slot_pop_up_help_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_POP_UP_HELP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.RecipeCraftType"]
  pub const BASE_HOTBAR_SLOT_RECIPE_CRAFT_TYPE_OFFSET: usize = 220;
  #[doc = "source-name: HotbarSlot.RecipeCraftType"]
  pub unsafe fn base_hotbar_slot_recipe_craft_type_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_RECIPE_CRAFT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.RecipeDataLoaded"]
  pub const BASE_HOTBAR_SLOT_RECIPE_DATA_LOADED_OFFSET: usize = 225;
  #[doc = "source-name: HotbarSlot.RecipeDataLoaded"]
  pub unsafe fn base_hotbar_slot_recipe_data_loaded_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_RECIPE_DATA_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.RecipeItemId"]
  pub const BASE_HOTBAR_SLOT_RECIPE_ITEM_ID_OFFSET: usize = 216;
  #[doc = "source-name: HotbarSlot.RecipeItemId"]
  pub unsafe fn base_hotbar_slot_recipe_item_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_RECIPE_ITEM_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.RecipeValid"]
  pub const BASE_HOTBAR_SLOT_RECIPE_VALID_OFFSET: usize = 224;
  #[doc = "source-name: HotbarSlot.RecipeValid"]
  pub unsafe fn base_hotbar_slot_recipe_valid_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_RECIPE_VALID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot.UsesGeneralDragDropType"]
  pub const BASE_HOTBAR_SLOT_USES_GENERAL_DRAG_DROP_TYPE_OFFSET: usize = 202;
  #[doc = "source-name: HotbarSlot.UsesGeneralDragDropType"]
  pub unsafe fn base_hotbar_slot_uses_general_drag_drop_type_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT_USES_GENERAL_DRAG_DROP_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot._costText"]
  pub const BASE_HOTBAR_SLOT__COST_TEXT_OFFSET: usize = 104;
  #[doc = "source-name: HotbarSlot._costText"]
  pub unsafe fn base_hotbar_slot__cost_text_ptr(&self) -> *const [u8; 32] {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT__COST_TEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot._keybindHint"]
  pub const BASE_HOTBAR_SLOT__KEYBIND_HINT_OFFSET: usize = 168;
  #[doc = "source-name: HotbarSlot._keybindHint"]
  pub unsafe fn base_hotbar_slot__keybind_hint_ptr(&self) -> *const [u8; 16] {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT__KEYBIND_HINT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyActionSlot {
  #[doc = "source-name: HotbarSlot._popUpKeybindHint"]
  pub const BASE_HOTBAR_SLOT__POP_UP_KEYBIND_HINT_OFFSET: usize = 136;
  #[doc = "source-name: HotbarSlot._popUpKeybindHint"]
  pub unsafe fn base_hotbar_slot__pop_up_keybind_hint_ptr(&self) -> *const [u8; 32] {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOTBAR_SLOT__POP_UP_KEYBIND_HINT_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HotbarSlot {
  #[doc = "source-name: PopUpHelp"]
  pub pop_up_help: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: _costText"]
  pub _cost_text: [u8; 32],
  #[doc = "source-name: _popUpKeybindHint"]
  pub _pop_up_keybind_hint: [u8; 32],
  #[doc = "source-name: _keybindHint"]
  pub _keybind_hint: [u8; 16],
  #[doc = "source-name: CommandId"]
  pub command_id: u32,
  #[doc = "source-name: OriginalApparentActionId"]
  pub original_apparent_action_id: u32,
  #[doc = "source-name: ApparentActionId"]
  pub apparent_action_id: u32,
  #[doc = "source-name: ApparentActionModeParam"]
  pub apparent_action_mode_param: u16,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: CommandType"]
  pub command_type: crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType,
  #[doc = "source-name: OriginalApparentSlotType"]
  pub original_apparent_slot_type: crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType,
  #[doc = "source-name: ApparentSlotType"]
  pub apparent_slot_type: crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlotType,
  #[doc = "source-name: UsesGeneralDragDropType"]
  pub uses_general_drag_drop_type: u8,
  #[doc = "source-name: CostType"]
  pub cost_type: u8,
  #[doc = "source-name: CostDisplayMode"]
  pub cost_display_mode: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: CostValue"]
  pub cost_value: u32,
  #[doc = "source-name: RecipeItemId"]
  pub recipe_item_id: u32,
  #[doc = "source-name: RecipeCraftType"]
  pub recipe_craft_type: u32,
  #[doc = "source-name: RecipeValid"]
  pub recipe_valid: u8,
  #[doc = "source-name: RecipeDataLoaded"]
  pub recipe_data_loaded: u8,
  #[doc = "source-name: ApparentActionMode"]
  pub apparent_action_mode: crate::native::client::ui::misc::HotbarSlotApparentActionMode,
  #[doc = "source-name: IsLoaded"]
  pub is_loaded: u8,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot {
  /// source-name: Clear
  /// Generated native callable for Clear.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_193c14a441<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_193c14a44162>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot {
  /// source-name: GetApparentIconRecastCharges
  /// Generated native callable for GetApparentIconRecastCharges.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_apparent_icon_recast_charges_64f4490954<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_64f4490954db>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot {
  /// source-name: GetSlotActionCooldownPercentage
  /// Generated native callable for GetSlotActionCooldownPercentage.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_slot_action_cooldown_percentage_5d9de4f963<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_cooldown_seconds_left: *mut i32,
    a3: i32
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5d9de4f96311>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut i32, i32) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, out_cooldown_seconds_left, a3) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot {
  /// source-name: Initialize
  /// Generated native callable for Initialize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn initialize_5a0ac9f0f7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<
    *mut crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5a0ac9f0f7ea>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot {
  /// source-name: IsSlotActionTargetInRange
  /// Generated native callable for IsSlotActionTargetInRange.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_slot_action_target_in_range_9328766bfc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9328766bfc64>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot {
  /// source-name: LoadCostDataForSlot
  /// Generated native callable for LoadCostDataForSlot.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_cost_data_for_slot_fc08a86745<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    is_loaded: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fc08a86745e7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, is_loaded) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot {
  /// source-name: LoadIconId
  /// Generated native callable for LoadIconId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_icon_id_ddd334532a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ddd334532afe>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}