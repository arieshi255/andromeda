// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharacterData {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::client::game::character::character_data_members::CharacterDataVirtualTable,
  #[doc = "source-name: ModelScale"]
  pub model_scale: f32,
  #[doc = "source-name: Health"]
  pub health: u32,
  #[doc = "source-name: MaxHealth"]
  pub max_health: u32,
  #[doc = "source-name: Mana"]
  pub mana: u32,
  #[doc = "source-name: MaxMana"]
  pub max_mana: u32,
  #[doc = "source-name: GatheringPoints"]
  pub gathering_points: u16,
  #[doc = "source-name: MaxGatheringPoints"]
  pub max_gathering_points: u16,
  #[doc = "source-name: CraftingPoints"]
  pub crafting_points: u16,
  #[doc = "source-name: MaxCraftingPoints"]
  pub max_crafting_points: u16,
  #[doc = "source-name: TransformationId"]
  pub transformation_id: i16,
  #[doc = "source-name: TitleId"]
  pub title_id: u16,
  #[doc = "source-name: StatusLoopVfxId"]
  pub status_loop_vfx_id: u16,
  #[doc = "source-name: ClassJob"]
  pub class_job: u8,
  #[doc = "source-name: Level"]
  pub level: u8,
  #[doc = "source-name: Icon"]
  pub icon: u8,
  #[doc = "source-name: SEPack"]
  pub se_pack: u8,
  #[doc = "source-name: ShieldValue"]
  pub shield_value: u8,
  #[doc = "source-name: Map"]
  pub map: u8,
  #[doc = "source-name: OnlineStatus"]
  pub online_status: u8,
  #[doc = "source-name: Battalion"]
  pub battalion: u8,
  #[doc = "source-name: Unk32"]
  pub unk32: u8,
  #[doc = "source-name: Unk33"]
  pub unk33: u8,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  #[doc = "source-name: CombatTagType"]
  pub combat_tag_type: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: CombatTaggerId"]
  pub combat_tagger_id: crate::native::client::game::object::GameObjectId,
  pub __tail: [u8; 16]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::CharacterData {
  /// source-name: ClassJobChanged
  /// Generated native callable for ClassJobChanged.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn class_job_changed_b9588de298<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    from: u8,
    to: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b9588de298c2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, from, to) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::CharacterData {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_89679095c3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::client::game::character::CharacterData, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_89679095c3bf>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8
      )
        -> *mut crate::native::client::game::character::CharacterData =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}