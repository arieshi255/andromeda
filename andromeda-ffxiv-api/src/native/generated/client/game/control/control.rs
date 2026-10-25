// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Control {
  #[doc = "source-name: CameraManager"]
  pub camera_manager: crate::native::client::game::control::CameraManager,
  #[doc = "source-name: TargetSystem"]
  pub target_system: crate::native::client::game::control::TargetSystem,
  pub __pad_0: [u8; 1176],
  #[doc = "source-name: IsWalkingDuringAutorun"]
  pub is_walking_during_autorun: u8,
  pub __pad_1: [u8; 286],
  #[doc = "source-name: IsWalking"]
  pub is_walking: u8,
  pub __pad_2: [u8; 80],
  #[doc = "source-name: SpectatorSystem"]
  pub spectator_system: *mut crate::native::client::game::control::SpectatorSystem,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: LocalPlayerEntityId"]
  pub local_player_entity_id: u32,
  pub __pad_4: [u8; 4],
  #[doc = "source-name: LocalPlayer"]
  pub local_player: *mut crate::native::client::game::character::BattleChara,
  pub __pad_5: [u8; 8],
  #[doc = "source-name: ViewProjectionMatrix"]
  pub view_projection_matrix: crate::native::common::math::Matrix4x4
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::control::Control {
  /// source-name: CreateSpectatorControl
  /// Generated native callable for CreateSpectatorControl.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_spectator_control_cf74d9b555<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cf74d9b555fc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::control::Control {
  /// source-name: FreeSpectatorControl
  /// Generated native callable for FreeSpectatorControl.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn free_spectator_control_14c22c60e2<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_14c22c60e2f1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::control::Control {
  /// source-name: GetLocalPlayer
  /// Generated static data accessor for GetLocalPlayer.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn get_local_player_840d00bde4<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_840d00bde4be>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::control::Control {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_a24b198410<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_a24b1984104c>()?;
    __andromeda_prepared.revalidate(context)
  }
}