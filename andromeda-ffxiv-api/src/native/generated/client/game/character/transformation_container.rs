// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TransformationContainer {
  #[doc = "source-name: ContainerInterface"]
  pub container_interface: crate::native::client::game::character::ContainerInterface,
  #[doc = "source-name: VfxDataListenner"]
  pub vfx_data_listenner: crate::native::client::graphics::vfx::VfxDataListenner,
  #[doc = "source-name: StanceChangeId"]
  pub stance_change_id: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: StanceChangeState"]
  pub stance_change_state: u32,
  #[doc = "source-name: Timer"]
  pub timer: f32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: CopyObject"]
  pub copy_object: *mut crate::native::client::game::character::Character,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::game::character::transformation_container_members::TransformationFlags,
  pub __pad_2: [u8; 3],
  #[doc = "source-name: EffectIndex"]
  pub effect_index: i32,
  #[doc = "source-name: Flags2"]
  pub flags2: u8,
  pub __pad_3: [u8; 7],
  #[doc = "source-name: Vfx"]
  pub vfx: *mut crate::native::client::graphics::vfx::VfxData,
  #[doc = "source-name: IsEffectPending"]
  pub is_effect_pending: u8,
  #[doc = "source-name: IsCharacterNotReady"]
  pub is_character_not_ready: u8,
  pub __pad_4: [u8; 2],
  #[doc = "source-name: NpcEquipId"]
  pub npc_equip_id: u16,
  pub __pad_5: [u8; 2],
  #[doc = "source-name: AreWeaponLoaded"]
  pub are_weapon_loaded: u8,
  pub __pad_6: [u8; 1],
  #[doc = "source-name: UnkActionTimelineId"]
  pub unk_action_timeline_id: u16,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TransformationContainer {
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub const BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET: usize = 8;
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub unsafe fn base_container_interface_owner_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::character::Character {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::TransformationContainer {
  /// source-name: SetTransformation
  /// Generated native callable for SetTransformation.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_transformation_dc9cf56856<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    transformation_id: u32,
    a3: u8,
    play_start_vfx: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dc9cf568561c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, transformation_id, a3, play_start_vfx) });
    }
  }
}