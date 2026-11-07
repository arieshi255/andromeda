// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::ui::agent::AgentDawnStory {
  /// Readable binding for `update_addon_99e379aac3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_addon<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_addon_99e379aac3::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentDetail {
  /// Readable binding for `open_for_character_data_47981e1703`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_for_character_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData,
    arg1: *mut crate::native::client::ui::info::info_proxy_detail_members::DetailUpdateData,
    arg2: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_for_character_data_47981e1703::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface {
  /// Readable binding for `dtor_715128be59`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_715128be59::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface {
  /// Readable binding for `free_915a3327cc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn free<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::free_915a3327cc::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface {
  /// Readable binding for `malloc_ebb9e0129c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn malloc<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: usize
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::malloc_ebb9e0129c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentEmote {
  /// Readable binding for `can_use_emote_29dc3995e0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn can_use_emote<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::can_use_emote_29dc3995e0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentEmote {
  /// Readable binding for `execute_emote_ac2393e0fc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn execute_emote<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: *mut crate::native::client::game::control::emote_controller_members::PlayEmoteOption,
    arg2: u8,
    arg3: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::execute_emote_ac2393e0fc::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::ui::agent::AgentEmote {
  /// Readable binding for `search_for_emote_e498174ae7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn search_for_emote<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::search_for_emote_e498174ae7::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentFateReward {
  /// Readable binding for `enqueue_reward_d3fdea16eb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn enqueue_reward<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::agent::agent_fate_reward_members::Reward
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::enqueue_reward_d3fdea16eb::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentFishGuide {
  /// Readable binding for `open_for_item_id_f21f4d514f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_for_item_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_for_item_id_f21f4d514f::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentFishGuide {
  /// Readable binding for `update_fish_list_262b61f716`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_fish_list<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_fish_list_262b61f716::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentFreeCompany {
  /// Readable binding for `open_context_menu_for_member_802c00837e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_context_menu_for_member<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_context_menu_for_member_802c00837e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentFreeShop {
  /// Readable binding for `refresh_addon_9eeb387fea`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn refresh_addon<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::refresh_addon_9eeb387fea::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentFriendlist {
  /// Readable binding for `open_friend_estate_teleportation_a31317cd34`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_friend_estate_teleportation<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_friend_estate_teleportation_a31317cd34::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentFriendlist {
  /// Readable binding for `request_friend_info_fc5bae4e88`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_friend_info<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_friend_info_fc5bae4e88::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentGatheringNote {
  /// Readable binding for `open_gatherable_by_item_id_955157ec41`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_gatherable_by_item_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_gatherable_by_item_id_955157ec41::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentGearSet {
  /// Readable binding for `create_gearset_0f5f12b980`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::create_gearset_0f5f12b980::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentGearSet {
  /// Readable binding for `create_gearset_internal_065c86ea75`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_gearset_internal<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::create_gearset_internal_065c86ea75::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentGearSet {
  /// Readable binding for `delete_gearset_eefbc65c8f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn delete_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::delete_gearset_eefbc65c8f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentGearSet {
  /// Readable binding for `move_gearset_up_or_down_0452c420a5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn move_gearset_up_or_down<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::move_gearset_up_or_down_0452c420a5::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentGearSet {
  /// Readable binding for `open_banner_editor_for_gearset_023969d3d6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_banner_editor_for_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_banner_editor_for_gearset_023969d3d6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentGearSet {
  /// Readable binding for `open_delete_dialog_4696f328ed`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_delete_dialog<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_delete_dialog_4696f328ed::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentGearSet {
  /// Readable binding for `open_gearset_viewer_843742d54b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_gearset_viewer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_gearset_viewer_843742d54b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentGearSet {
  /// Readable binding for `reassign_gear_6683f6f05d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reassign_gear<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reassign_gear_6683f6f05d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentGearSet {
  /// Readable binding for `reassign_gearset_id_39c460e103`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reassign_gearset_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::reassign_gearset_id_39c460e103::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentGearSet {
  /// Readable binding for `reassign_set_number_581df9e54e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reassign_set_number<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::reassign_set_number_581df9e54e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentGearSet {
  /// Readable binding for `update_gearset_431fcf6b8b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::update_gearset_431fcf6b8b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentGearSet {
  /// Readable binding for `update_gearset_if_exists_or_create_new_c0a7951827`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_gearset_if_exists_or_create_new<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_gearset_if_exists_or_create_new_c0a7951827::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentGoldSaucer {
  /// Readable binding for `refresh_deck_edit_1c1d0be053`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn refresh_deck_edit<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::refresh_deck_edit_1c1d0be053::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentHUD {
  /// Readable binding for `is_main_command_enabled_718da1d2bb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_main_command_enabled<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_main_command_enabled_718da1d2bb::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentHUD {
  /// Readable binding for `open_context_menu_from_party_addon_a48b37b06f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_context_menu_from_party_addon<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_context_menu_from_party_addon_a48b37b06f::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentHUD {
  /// Readable binding for `open_context_menu_from_target_aacb4601ad`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_context_menu_from_target<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_context_menu_from_target_aacb4601ad::<P>(receiver, context, arg0) }
  }
}
