// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DailyQuestMap {
  #[doc = "source-name: Entries"]
  pub entries: crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_dailyquestmap_entry
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::DailyQuestMap {
  /// source-name: CalculateAvailableQuests
  /// Generated native callable for CalculateAvailableQuests.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn calculate_available_quests_af647c2bb8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    player: *mut crate::native::client::game::character::Character,
    iterator: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::game_members::event_members::daily_quest_map_members::entry_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::game_members::event_members::daily_quest_map_members::entry__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_event_dailyquestmap_entry__uint__ffxivclientstr_b7d16ede,
    seed: u8,
    rank_in_range: u8,
    rank: u8,
    rank_exact_match: u8,
    out_result: *mut *mut crate::native::client::game::event::QuestEventHandler
  ) -> Result<i64, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_af647c2bb841>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::client::game::character::Character, *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::game_members::event_members::daily_quest_map_members::entry_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::game_members::event_members::daily_quest_map_members::entry__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_event_dailyquestmap_entry__uint__ffxivclientstr_b7d16ede, u8, u8, u8, u8, *mut *mut crate::native::client::game::event::QuestEventHandler) -> i64 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          player,
          iterator,
          seed,
          rank_in_range,
          rank,
          rank_exact_match,
          out_result
        )
      });
    }
  }
}