// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct DisplayStatus {
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: RemainingTime"]
  pub remaining_time: i32,
  #[doc = "source-name: UnkStatusFlag"]
  pub unk_status_flag: u8,
  #[doc = "source-name: IsUpdated"]
  pub is_updated: u8,
  #[doc = "source-name: IsProcessedOnce"]
  pub is_processed_once: u8,
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Status {
  #[doc = "source-name: StatusId"]
  pub status_id: u32,
  #[doc = "source-name: RemainingTime"]
  pub remaining_time: i32,
  #[doc = "source-name: Param"]
  pub param: u16,
  #[doc = "source-name: PartyListPriority"]
  pub party_list_priority: u8,
  #[doc = "source-name: CanIncreaseRewards"]
  pub can_increase_rewards: u8,
  #[doc = "source-name: IsOwnStatus"]
  pub is_own_status: u8,
  #[doc = "source-name: StatusIndex"]
  pub status_index: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::hud_status_members::Status {
  /// source-name: ProcessStatuses
  /// Generated native callable for ProcessStatuses.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn process_statuses_558dfd4d24<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    max_index: i32,
    entity_id1: i32,
    entity_id2: i32,
    status_manager: *mut crate::native::client::game::StatusManager,
    player_state: *mut crate::native::client::game::ui::PlayerState,
    unk1: u16,
    unk2: u16,
    unk3: u16,
    unk4: isize,
    unk5: i32
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_558dfd4d240a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        i32,
        i32,
        *mut crate::native::client::game::StatusManager,
        *mut crate::native::client::game::ui::PlayerState,
        u16,
        u16,
        u16,
        isize,
        i32
      ) -> u32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          max_index,
          entity_id1,
          entity_id2,
          status_manager,
          player_state,
          unk1,
          unk2,
          unk3,
          unk4,
          unk5
        )
      });
    }
  }
}