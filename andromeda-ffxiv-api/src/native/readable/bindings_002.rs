// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::character::Character {
  /// Readable binding for `is_jumping_8de216b1d1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_jumping<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_jumping_8de216b1d1::<P>(receiver, context) }
  }
}
impl crate::native::client::game::character::Character {
  /// Readable binding for `is_traveler_42a4d1887f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_traveler<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_traveler_42a4d1887f::<P>(receiver, context) }
  }
}
impl crate::native::client::game::character::Character {
  /// Readable binding for `is_voyager_be2c063603`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_voyager<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_voyager_be2c063603::<P>(receiver, context) }
  }
}
impl crate::native::client::game::character::Character {
  /// Readable binding for `is_wanderer_09dd38439c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_wanderer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_wanderer_09dd38439c::<P>(receiver, context) }
  }
}
impl crate::native::client::game::character::Character {
  /// Readable binding for `resolve_targeted_emote_id_714c8c412e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn resolve_targeted_emote_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: *mut crate::native::client::game::control::emote_controller_members::PlayEmoteOption
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::resolve_targeted_emote_id_714c8c412e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::character::CharacterData {
  /// Readable binding for `class_job_changed_b9588de298`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn class_job_changed<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::class_job_changed_b9588de298::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::character::CharacterData {
  /// Readable binding for `dtor_89679095c3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::game::character::CharacterData, crate::native::support::CallError>
  {
    unsafe { Self::dtor_89679095c3::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::character::CharacterManager {
  /// Readable binding for `instance_7bdf0d7097`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_7bdf0d7097::<P>(context) }
  }
}
impl crate::native::client::game::character::CharacterManager {
  /// Readable binding for `lookup_battle_chara_by_entity_id_f2b0d31805`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn lookup_battle_chara_by_entity_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::client::game::character::BattleChara, crate::native::support::CallError>
  {
    unsafe { Self::lookup_battle_chara_by_entity_id_f2b0d31805::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::character::CharacterManager {
  /// Readable binding for `lookup_buddy_by_owner_object_190f6f0bad`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn lookup_buddy_by_owner_object<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::BattleChara
  ) -> core::result::Result<*mut crate::native::client::game::character::BattleChara, crate::native::support::CallError>
  {
    unsafe { Self::lookup_buddy_by_owner_object_190f6f0bad::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::character::CharacterManager {
  /// Readable binding for `lookup_pet_by_owner_object_6148e900c9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn lookup_pet_by_owner_object<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::BattleChara
  ) -> core::result::Result<*mut crate::native::client::game::character::BattleChara, crate::native::support::CallError>
  {
    unsafe { Self::lookup_pet_by_owner_object_6148e900c9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::character::CharacterManagerInterface {
  /// Readable binding for `dtor_4564ecd13d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::game::character::CharacterManagerInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_4564ecd13d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::character::CharacterSetupContainer {
  /// Readable binding for `setup_b_npc_eefd38d6cb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_b_npc<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_b_npc_eefd38d6cb::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::character::Companion {
  /// Readable binding for `place_companion_902c052d6a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn place_companion<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::place_companion_902c052d6a::<P>(receiver, context) }
  }
}
impl crate::native::client::game::character::Companion {
  /// Readable binding for `update_follow_aeaa7b1a14`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_follow<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_follow_aeaa7b1a14::<P>(receiver, context) }
  }
}
impl crate::native::client::game::character::CompanionContainer {
  /// Readable binding for `setup_companion_5479f59557`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_companion<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_companion_5479f59557::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::character::CustomizeData {
  /// Readable binding for `normalize_7aee83840f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn normalize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::CustomizeData
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::normalize_7aee83840f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::character::DrawDataContainer {
  /// Readable binding for `handle_gearset_draw_data_packet_9032f7c7ad`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_gearset_draw_data_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::GearsetDrawDataPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_gearset_draw_data_packet_9032f7c7ad::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::character::DrawDataContainer {
  /// Readable binding for `hide_headgear_215dd51707`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn hide_headgear<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::hide_headgear_215dd51707::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::character::DrawDataContainer {
  /// Readable binding for `hide_legacy_tattoo_b65ed7e679`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn hide_legacy_tattoo<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::hide_legacy_tattoo_b65ed7e679::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::character::DrawDataContainer {
  /// Readable binding for `hide_viera_ears_ded9d01d3b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn hide_viera_ears<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::hide_viera_ears_ded9d01d3b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::character::DrawDataContainer {
  /// Readable binding for `hide_weapons_9e9fa1fc65`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn hide_weapons<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::hide_weapons_9e9fa1fc65::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::character::DrawDataContainer {
  /// Readable binding for `set_glasses_4c8acda788`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_glasses<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_glasses_4c8acda788::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::character::DrawDataContainer {
  /// Readable binding for `set_visor_efb2520532`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_visor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_visor_efb2520532::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::character::EffectContainer {
  /// Readable binding for `load_mount_tilt_data_e28ec0ada5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_mount_tilt_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::load_mount_tilt_data_e28ec0ada5::<P>(receiver, context) }
  }
}
impl crate::native::client::game::character::EffectContainer {
  /// Readable binding for `load_player_tilt_data_b524f8bc39`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_player_tilt_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::load_player_tilt_data_b524f8bc39::<P>(receiver, context) }
  }
}
impl crate::native::client::game::character::ModelContainer {
  /// Readable binding for `calculate_height_29af35d9dc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn calculate_height<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::calculate_height_29af35d9dc::<P>(receiver, context) }
  }
}
impl crate::native::client::game::character::MountContainer {
  /// Readable binding for `create_and_setup_mount_e9b4ab0b96`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_and_setup_mount<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    arg4: u8,
    arg5: u8,
    arg6: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::create_and_setup_mount_e9b4ab0b96::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5, arg6) }
  }
}
impl crate::native::client::game::character::MountContainer {
  /// Readable binding for `setup_mount_a8baefbd86`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_mount<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    arg4: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_mount_a8baefbd86::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::game::character::OrnamentContainer {
  /// Readable binding for `setup_ornament_efc52959e2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_ornament<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_ornament_efc52959e2::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::character::TimelineContainer {
  /// Readable binding for `calculate_and_apply_overall_speed_82b12d6d07`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn calculate_and_apply_overall_speed<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::calculate_and_apply_overall_speed_82b12d6d07::<P>(receiver, context) }
  }
}
impl crate::native::client::game::character::TimelineContainer {
  /// Readable binding for `play_action_timeline_4c9c2dd395`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn play_action_timeline<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u16,
    arg2: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::play_action_timeline_4c9c2dd395::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
