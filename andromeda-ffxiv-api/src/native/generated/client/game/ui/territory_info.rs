// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct TerritoryInfo {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: FlyingHeightMaxErrTimer"]
  pub flying_height_max_err_timer: f32,
  #[doc = "source-name: DismountTimer"]
  pub dismount_timer: f32,
  #[doc = "source-name: LalafellOnlyAreaTeleportTimer"]
  pub lalafell_only_area_teleport_timer: f32,
  #[doc = "source-name: MapIdOverride"]
  pub map_id_override: u32,
  #[doc = "source-name: ChatLinkMapIdOverride"]
  pub chat_link_map_id_override: u32,
  #[doc = "source-name: InSanctuary"]
  pub in_sanctuary: u8,
  #[doc = "source-name: LiftEnabled"]
  pub lift_enabled: u8,
  #[doc = "source-name: FlyingDisabled"]
  pub flying_disabled: u8,
  #[doc = "source-name: MountsAndOrnamentsDisabled"]
  pub mounts_and_ornaments_disabled: u8,
  #[doc = "source-name: LalafellOnly"]
  pub lalafell_only: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: AreaPlaceNameId"]
  pub area_place_name_id: u32,
  #[doc = "source-name: SubAreaPlaceNameId"]
  pub sub_area_place_name_id: u32,
  pub __tail: [u8; 52]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::TerritoryInfo {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_fae1954e2c<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_fae1954e2cda>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::TerritoryInfo {
  /// source-name: LoadAreaVFXToLocalPlayer
  /// Generated native callable for LoadAreaVFXToLocalPlayer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_area_vfx_to_local_player_924a135055<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    area_vfx: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_924a135055d5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, area_vfx) });
    }
  }
}