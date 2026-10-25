// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RecipeNote {
  #[doc = "source-name: _jobs"]
  pub _jobs: [u32; 8],
  pub __pad_0: [u8; 152],
  #[doc = "source-name: RecipeList"]
  pub recipe_list: *mut crate::native::client::game::ui::recipe_note_members::RecipeData,
  #[doc = "source-name: _activeCraftRequiredIngredients"]
  pub _active_craft_required_ingredients:
    [crate::native::client::game::ui::recipe_note_members::ActiveCraftRequiredIngredient; 6],
  pub __pad_1: [u8; 8],
  #[doc = "source-name: ActiveCraftStatusRequired"]
  pub active_craft_status_required: u32,
  #[doc = "source-name: ActiveCraftItemRequired"]
  pub active_craft_item_required: u32,
  #[doc = "source-name: ActiveCraftRecipeId"]
  pub active_craft_recipe_id: u16,
  #[doc = "source-name: ActiveCraftRequiredCraftsmanship"]
  pub active_craft_required_craftsmanship: u16,
  #[doc = "source-name: ActiveCraftRequiredControl"]
  pub active_craft_required_control: u16,
  #[doc = "source-name: ActiveCraftQuickSynthCraftsmanship"]
  pub active_craft_quick_synth_craftsmanship: u16,
  #[doc = "source-name: ActiveCraftQuickSynthControl"]
  pub active_craft_quick_synth_control: u16,
  #[doc = "source-name: ActiveCraftSecretRecipeBook"]
  pub active_craft_secret_recipe_book: u16,
  #[doc = "source-name: ActiveCraftCrystals0Amount"]
  pub active_craft_crystals0_amount: u8,
  #[doc = "source-name: ActiveCraftCrystals1Amount"]
  pub active_craft_crystals1_amount: u8,
  #[doc = "source-name: ActiveCraftCraftType"]
  pub active_craft_craft_type: u8,
  #[doc = "source-name: Unk127"]
  pub unk127: u8,
  #[doc = "source-name: Unk128"]
  pub unk128: u8,
  pub __pad_2: [u8; 1],
  #[doc = "source-name: ActiveCraftRequiresMeisterSoulCrystal"]
  pub active_craft_requires_meister_soul_crystal: u8,
  pub __pad_3: [u8; 1],
  #[doc = "source-name: CraftingRecipeId"]
  pub crafting_recipe_id: u16,
  #[doc = "source-name: _craftIngredientNQAmounts"]
  pub _craft_ingredient_nq_amounts: [u8; 6],
  #[doc = "source-name: _craftIngredientHQAmounts"]
  pub _craft_ingredient_hq_amounts: [u8; 6],
  pub __pad_4: [u8; 2514],
  #[doc = "source-name: IsRecipeListReady"]
  pub is_recipe_list_ready: u8,
  pub __tail: [u8; 51]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::RecipeNote {
  /// source-name: GetCraftTypeLevel
  /// Generated native callable for GetCraftTypeLevel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_craft_type_level_39ad1b6a3d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    craft_type: u8
  ) -> Result<u16, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_39ad1b6a3d2b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u16 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, craft_type) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::RecipeNote {
  /// source-name: GetNoteBookDivisionIdByRecipe
  /// Generated native callable for GetNoteBookDivisionIdByRecipe.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_note_book_division_id_by_recipe_de02521b57<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    recipe_row: *mut core::ffi::c_void
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_de02521b57e7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, recipe_row) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::RecipeNote {
  /// source-name: InitializeRecipeList
  /// Generated native callable for InitializeRecipeList.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn initialize_recipe_list_74e2f6860f<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_74e2f6860f0c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::RecipeNote {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_5239051b04<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_5239051b04c9>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::RecipeNote {
  /// source-name: IsRecipeUnlocked
  /// Generated native callable for IsRecipeUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_recipe_unlocked_2e5a6bc09e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    recipe_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2e5a6bc09ef9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, recipe_id) });
    }
  }
}