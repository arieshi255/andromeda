// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BGMSystem {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: NumScenes"]
  pub num_scenes: u32,
  pub __pad_1: [u8; 180],
  #[doc = "source-name: Scenes"]
  pub scenes: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_bgmsystem_scene,
  #[doc = "source-name: CurrentSituationKind"]
  pub current_situation_kind: crate::native::client::game::bgm_system_members::SituationKind,
  #[doc = "source-name: PlayBattleBGM"]
  pub play_battle_bgm: u8,
  pub __pad_2: [u8; 3],
  #[doc = "source-name: UnkBattleBGMDuration0"]
  pub unk_battle_bgm_duration0: f32,
  #[doc = "source-name: UnkBattleBGMDuration1"]
  pub unk_battle_bgm_duration1: f32,
  pub __pad_3: [u8; 10],
  #[doc = "source-name: BGMPlayZoneInOnly"]
  pub bgm_play_zone_in_only: u8,
  pub __pad_4: [u8; 5],
  #[doc = "source-name: LastingBGM"]
  pub lasting_bgm: u8,
  #[doc = "source-name: ContinueBGMUntilWarp"]
  pub continue_bgm_until_warp: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::BGMSystem {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_904ac17538<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_904ac1753839>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::BGMSystem {
  /// source-name: ResetBGM
  /// Generated native callable for ResetBGM.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reset_bgm_d10e471dee<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    scene_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d10e471dee15>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, scene_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::BGMSystem {
  /// source-name: SetBGM
  /// Generated native callable for SetBGM.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_bgm_0c0ebad8b7<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    bgm_id: u16,
    scene_id: u32,
    a3: u8,
    enable_custom_fade: u8,
    fade_out_ms: u32,
    fade_in_ms: u32,
    fade_in_start_ms: u32,
    a8: u8,
    a9: u8,
    initial_volume: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0c0ebad8b7c6>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u16, u32, u8, u8, u32, u32, u32, u8, u8, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          bgm_id,
          scene_id,
          a3,
          enable_custom_fade,
          fade_out_ms,
          fade_in_ms,
          fade_in_start_ms,
          a8,
          a9,
          initial_volume
        )
      });
    }
  }
}