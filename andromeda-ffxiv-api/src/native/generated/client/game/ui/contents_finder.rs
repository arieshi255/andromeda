// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ContentsFinder {
  pub __pad_0: [u8; 24],
  #[doc = "source-name: LootRules"]
  pub loot_rules: crate::native::client::game::ui::contents_finder_members::LootRule,
  #[doc = "source-name: IsUnrestrictedParty"]
  pub is_unrestricted_party: u8,
  #[doc = "source-name: IsMinimalIL"]
  pub is_minimal_il: u8,
  #[doc = "source-name: IsSilenceEcho"]
  pub is_silence_echo: u8,
  #[doc = "source-name: IsExplorerMode"]
  pub is_explorer_mode: u8,
  #[doc = "source-name: IsLevelSync"]
  pub is_level_sync: u8,
  #[doc = "source-name: IsLimitedLevelingRoulette"]
  pub is_limited_leveling_roulette: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: QueueInfo"]
  pub queue_info: crate::native::client::game::ui::ContentsFinderQueueInfo
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ContentsFinderQueueInfo {
  #[doc = "source-name: _queuedEntries"]
  pub _queued_entries: [crate::native::client::ui::agent::ContentsId; 5],
  #[doc = "source-name: QueuedClassJobId"]
  pub queued_class_job_id: u32,
  pub __pad_0: [u8; 12],
  #[doc = "source-name: PoppedContentInProgressStartTimestamp"]
  pub popped_content_in_progress_start_timestamp: u64,
  #[doc = "source-name: EnteredQueueTimestamp"]
  pub entered_queue_timestamp: i32,
  #[doc = "source-name: QueueReadyTimestamp"]
  pub queue_ready_timestamp: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: NextQueueUpdateTimestamp"]
  pub next_queue_update_timestamp: i32,
  pub __pad_2: [u8; 5],
  #[doc = "source-name: QueueState"]
  pub queue_state: crate::native::client::enums::ContentsFinderQueueState,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: QueuedContentRouletteId"]
  pub queued_content_roulette_id: u8,
  #[doc = "source-name: ClampedPositionInQueue"]
  pub clamped_position_in_queue: i8,
  #[doc = "source-name: PositionInQueue"]
  pub position_in_queue: i8,
  #[doc = "source-name: PoppedContentLootRule"]
  pub popped_content_loot_rule: crate::native::client::game::ui::contents_finder_members::LootRule,
  pub __pad_4: [u8; 2],
  #[doc = "source-name: PoppedContentIsInProgress"]
  pub popped_content_is_in_progress: u8,
  pub __pad_5: [u8; 1],
  #[doc = "source-name: InfoState"]
  pub info_state: crate::native::client::game::ui::QueueInfoState,
  pub __pad_6: [u8; 10],
  #[doc = "source-name: PoppedQueueEntry"]
  pub popped_queue_entry: crate::native::client::ui::agent::ContentsId,
  pub __pad_7: [u8; 4],
  #[doc = "source-name: PoppedContentIsUnrestrictedParty"]
  pub popped_content_is_unrestricted_party: u8,
  #[doc = "source-name: PoppedContentIsMinimalIL"]
  pub popped_content_is_minimal_il: u8,
  #[doc = "source-name: PoppedContentIsLevelSync"]
  pub popped_content_is_level_sync: u8,
  #[doc = "source-name: PoppedContentIsSilenceEcho"]
  pub popped_content_is_silence_echo: u8,
  #[doc = "source-name: PoppedContentIsExplorerMode"]
  pub popped_content_is_explorer_mode: u8,
  #[doc = "source-name: PoppedContentIsLimitedLeveling"]
  pub popped_content_is_limited_leveling: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct QueueInfoState {
  pub __pad_0: [u8; 2],
  #[doc = "source-name: ContentType"]
  pub content_type: crate::native::client::game::ui::queue_info_state_members::QueueContentType,
  #[doc = "source-name: IsReservingServer"]
  pub is_reserving_server: u8,
  #[doc = "source-name: PositionInQueue"]
  pub position_in_queue: u8,
  #[doc = "source-name: AverageWaitTime"]
  pub average_wait_time: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: TanksFound"]
  pub tanks_found: u8,
  #[doc = "source-name: TanksNeeded"]
  pub tanks_needed: u8,
  #[doc = "source-name: HealersFound"]
  pub healers_found: u8,
  #[doc = "source-name: HealersNeeded"]
  pub healers_needed: u8,
  #[doc = "source-name: DPSFound"]
  pub dps_found: u8,
  #[doc = "source-name: DPSNeeded"]
  pub dps_needed: u8,
  #[doc = "source-name: PlayersFound"]
  pub players_found: u8,
  #[doc = "source-name: PlayersNeeded"]
  pub players_needed: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::ContentsFinder {
  /// source-name: GetQueueInfo
  /// Generated native callable for GetQueueInfo.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_queue_info_c87fb6a792<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::ui::ContentsFinderQueueInfo, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c87fb6a79247>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::game::ui::ContentsFinderQueueInfo = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::ContentsFinder {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_e5894238ef<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_e5894238ef1b>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// source-name: CancelQueue
  /// Generated native callable for CancelQueue.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn cancel_queue_853d4e6912<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_853d4e6912c9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// source-name: OnQueueWithdrawn
  /// Generated native callable for OnQueueWithdrawn.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn on_queue_withdrawn_9de534f920<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    log_message_id: u32,
    content_id: u64
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9de534f9200f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u64) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, log_message_id, content_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// source-name: QueueDuties
  /// Generated native callable for QueueDuties.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn queue_duties_3a25a010cd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    entries: *mut u32,
    entry_count: i32,
    a4: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3a25a010cd34>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut u32, i32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, entries, entry_count, a4) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// source-name: QueueRoulette
  /// Generated native callable for QueueRoulette.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn queue_roulette_d594857e68<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    content_roulette_id: u8,
    a3: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d594857e68fc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, content_roulette_id, a3) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// source-name: SetQueuedContentFinderConditions
  /// Generated native callable for SetQueuedContentFinderConditions.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_queued_content_finder_conditions_2099cef86f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    condition_count: u32,
    condition_ids: *mut i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2099cef86f5f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, *mut i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, condition_count, condition_ids) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// source-name: SetQueuedJobAndRoulette
  /// Generated native callable for SetQueuedJobAndRoulette.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_queued_job_and_roulette_32412eb281<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    class_job_id: u32,
    a3: u8,
    a4: u8,
    content_roulette_id: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_32412eb281ec>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, class_job_id, a3, a4, content_roulette_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// source-name: SetQueuedLanguages
  /// Generated native callable for SetQueuedLanguages.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_queued_languages_ff79f8a4c4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    language_flags: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ff79f8a4c4c1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, language_flags) });
    }
  }
}