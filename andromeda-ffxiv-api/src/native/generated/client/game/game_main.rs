// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GameMain {
  #[doc = "source-name: _activeFestivals"]
  pub _active_festivals: [crate::native::client::game::game_main_members::Festival; 8],
  pub __pad_0: [u8; 96],
  #[doc = "source-name: _queuedFestivals"]
  pub _queued_festivals: [crate::native::client::game::game_main_members::Festival; 8],
  pub __pad_1: [u8; 448],
  #[doc = "source-name: ZoneSharedGroupManager"]
  pub zone_shared_group_manager: crate::native::client::game::ZoneSharedGroupManager,
  pub __pad_2: [u8; 368],
  #[doc = "source-name: PvPDuelManager"]
  pub pv_p_duel_manager: crate::native::client::game::PvPDuelManager,
  #[doc = "source-name: JobGaugeManager"]
  pub job_gauge_manager: crate::native::client::game::JobGaugeManager,
  pub __pad_3: [u8; 24],
  #[doc = "source-name: ContentsReplayManager"]
  pub contents_replay_manager: crate::native::client::game::ContentsReplayManager,
  pub __pad_4: [u8; 11600],
  #[doc = "source-name: EmoteManager"]
  pub emote_manager: crate::native::client::game::control::EmoteManager,
  pub __pad_5: [u8; 120],
  #[doc = "source-name: CurrentContentFinderConditionRow"]
  pub current_content_finder_condition_row: *mut core::ffi::c_void,
  #[doc = "source-name: TerritoryTransitionDelay"]
  pub territory_transition_delay: f32,
  #[doc = "source-name: TerritoryTransitionState"]
  pub territory_transition_state: u8,
  pub __pad_6: [u8; 1],
  #[doc = "source-name: ConnectedToZone"]
  pub connected_to_zone: u8,
  pub __pad_7: [u8; 1],
  #[doc = "source-name: TerritoryLoadState"]
  pub territory_load_state: u32,
  #[doc = "source-name: NextTerritoryTypeId"]
  pub next_territory_type_id: u32,
  #[doc = "source-name: CurrentTerritoryTypeId"]
  pub current_territory_type_id: u32,
  #[doc = "source-name: CurrentTerritoryIntendedUseId"]
  pub current_territory_intended_use_id: crate::native::client::enums::TerritoryIntendedUse,
  pub __pad_8: [u8; 3],
  #[doc = "source-name: CurrentTerritoryFilterKey"]
  pub current_territory_filter_key: u32,
  #[doc = "source-name: CurrentContentFinderConditionId"]
  pub current_content_finder_condition_id: u16,
  pub __pad_9: [u8; 2],
  #[doc = "source-name: TransitionTerritoryTypeId"]
  pub transition_territory_type_id: u32,
  #[doc = "source-name: TransitionTerritoryFilterKey"]
  pub transition_territory_filter_key: u32,
  #[doc = "source-name: CurrentMapId"]
  pub current_map_id: u32,
  pub __pad_10: [u8; 12],
  #[doc = "source-name: MilisecondCounter"]
  pub milisecond_counter: f32,
  #[doc = "source-name: RuntimeSeconds"]
  pub runtime_seconds: u32,
  #[doc = "source-name: RuntimeSecondsChanged"]
  pub runtime_seconds_changed: u8,
  pub __pad_11: [u8; 3],
  #[doc = "source-name: Runtime"]
  pub runtime: f32,
  #[doc = "source-name: CurrentTerritoryTypeRow"]
  pub current_territory_type_row: isize,
  #[doc = "source-name: CurrentTerritoryIntendedUseRow"]
  pub current_territory_intended_use_row: isize,
  #[doc = "source-name: NextTerritoryTypeRow"]
  pub next_territory_type_row: isize,
  #[doc = "source-name: NextTerritoryIntendedUseRow"]
  pub next_territory_intended_use_row: isize,
  pub __tail: [u8; 16]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::GameMain {
  /// source-name: ExecuteCommand
  /// Generated native callable for ExecuteCommand.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn execute_command_313ffcc981<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    command: i32,
    param1: i32,
    param2: i32,
    param3: i32,
    param4: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_313ffcc981ce>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(i32, i32, i32, i32, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(command, param1, param2, param3, param4) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::GameMain {
  /// source-name: ExecuteLocationCommand
  /// Generated native callable for ExecuteLocationCommand.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn execute_location_command_5f022b5cd1<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    command: i32,
    position: *mut crate::native::interop::framework::Vector3,
    param1: i32,
    param2: i32,
    param3: i32,
    param4: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5f022b5cd117>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        i32,
        *mut crate::native::interop::framework::Vector3,
        i32,
        i32,
        i32,
        i32
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(command, position, param1, param2, param3, param4) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::GameMain {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_3c8ff48a9d<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_3c8ff48a9d28>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::GameMain {
  /// source-name: IsInGPose
  /// Generated native callable for IsInGPose.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_in_g_pose_6780a25d69<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6780a25d6995>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::GameMain {
  /// source-name: IsInIdleCam
  /// Generated native callable for IsInIdleCam.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_in_idle_cam_e62a6e8b09<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e62a6e8b093c>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::GameMain {
  /// source-name: IsInInstanceArea
  /// Generated native callable for IsInInstanceArea.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_in_instance_area_e03dd97d54<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e03dd97d543d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::GameMain {
  /// source-name: IsInPvPArea
  /// Generated native callable for IsInPvPArea.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_in_pv_p_area_7cecc6520a<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7cecc6520a1f>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::GameMain {
  /// source-name: IsInPvPInstance
  /// Generated native callable for IsInPvPInstance.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_in_pv_p_instance_85e22d844c<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_85e22d844c51>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}