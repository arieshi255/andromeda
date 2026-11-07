// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::ui::misc::AchievementListModule {
  /// Readable binding for `is_watchlist_full_00c6dd596d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_watchlist_full<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_watchlist_full_00c6dd596d::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::AchievementListModule {
  /// Readable binding for `remove_from_watchlist_5bff1ffb94`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_from_watchlist<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::remove_from_watchlist_5bff1ffb94::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::AchievementListModule {
  /// Readable binding for `update_watchlist_count_c24f07cb1e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_watchlist_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_watchlist_count_c24f07cb1e::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::AcquaintanceModule {
  /// Readable binding for `clear_tell_history_a8c399e765`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear_tell_history<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::clear_tell_history_a8c399e765::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::AcquaintanceModule {
  /// Readable binding for `get_tell_history_e340f4e8e2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_tell_history<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<
    *mut crate::native::client::ui::misc::acquaintance_module_members::Acquaintance,
    crate::native::support::CallError
  > {
    unsafe { Self::get_tell_history_e340f4e8e2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::AddonConfig {
  /// Readable binding for `apply_hud_layout_71c8959d89`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn apply_hud_layout<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::apply_hud_layout_71c8959d89::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::AddonConfig {
  /// Readable binding for `change_hud_layout_7dbb39db3e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn change_hud_layout<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::change_hud_layout_7dbb39db3e::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::misc::AddonConfig {
  /// Readable binding for `contains_data_set_95de1a8a6e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn contains_data_set<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::contains_data_set_95de1a8a6e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::AddonConfig {
  /// Readable binding for `get_or_create_data_set_298ff2a1f7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_or_create_data_set<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<*mut crate::native::client::ui::misc::AddonConfigDataSet, crate::native::support::CallError>
  {
    unsafe { Self::get_or_create_data_set_298ff2a1f7::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::AddonConfig {
  /// Readable binding for `switch_to_data_set_4184966538`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn switch_to_data_set<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::switch_to_data_set_4184966538::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::AddonConfig {
  /// Readable binding for `switch_to_default_set_e2ce65b716`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn switch_to_default_set<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::switch_to_default_set_e2ce65b716::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::AozNoteModule {
  /// Readable binding for `has_active_set_custom_name_38adbe46bf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_active_set_custom_name<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_active_set_custom_name_38adbe46bf::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::AozNoteModule {
  /// Readable binding for `load_active_set_hot_bars_03a17525a6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_active_set_hot_bars<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::load_active_set_hot_bars_03a17525a6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::AozNoteModule {
  /// Readable binding for `save_active_set_hot_bars_8f06d8cf9a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn save_active_set_hot_bars<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::save_active_set_hot_bars_8f06d8cf9a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `banner_data__apply_banner_module_entry_2125677035`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn banner_data_apply_banner_module_entry<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::ui::BannerData,
    arg1: *mut crate::native::client::ui::misc::BannerModuleEntry
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::banner_data__apply_banner_module_entry_2125677035::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `banner_gear_data__apply_class_job_id_and_gear_visibility_from_gearset_d6c6771194`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn banner_gear_data_apply_class_job_id_and_gear_visibility_from_gearset<
    P: crate::native::support::NativeProvider
  >(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::BannerGearData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe {
      Self::banner_gear_data__apply_class_job_id_and_gear_visibility_from_gearset_d6c6771194::<P>(
        receiver, context, arg0
      )
    }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `banner_gear_data__apply_gear_from_gearset_8aff3fb0aa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn banner_gear_data_apply_gear_from_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::BannerGearData
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::banner_gear_data__apply_gear_from_gearset_8aff3fb0aa::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `banner_gear_data__update_gearset_checksum_fcad223da6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn banner_gear_data_update_gearset_checksum<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::BannerGearData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::banner_gear_data__update_gearset_checksum_fcad223da6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `banner_module_entry__apply_banner_data_f747f0e99e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn banner_module_entry_apply_banner_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::BannerModuleEntry,
    arg1: *mut crate::native::client::game::ui::BannerData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::banner_module_entry__apply_banner_data_f747f0e99e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `banner_module_entry__apply_chara_card_data_7c7ae9e26a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn banner_module_entry_apply_chara_card_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::BannerModuleEntry,
    arg1: *mut crate::native::client::game::ui::CharaCardData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::banner_module_entry__apply_chara_card_data_7c7ae9e26a::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `banner_module_entry__apply_default_banner_preset_da64df9458`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn banner_module_entry_apply_default_banner_preset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::BannerModuleEntry,
    arg1: *mut crate::native::client::ui::misc::DefaultBannerPreset
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::banner_module_entry__apply_default_banner_preset_da64df9458::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `banner_module_entry__apply_race_gender_height_tribe_85ddf49f39`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn banner_module_entry_apply_race_gender_height_tribe<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::BannerModuleEntry,
    arg1: *mut crate::native::client::game::character::Character
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::banner_module_entry__apply_race_gender_height_tribe_85ddf49f39::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `banner_module_entry__is_character_data_outdated_0f79162792`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn banner_module_entry_is_character_data_outdated<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::BannerModuleEntry,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::banner_module_entry__is_character_data_outdated_0f79162792::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `banner_module_entry__is_current_chara_card_banner_outdated_e82661c731`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn banner_module_entry_is_current_chara_card_banner_outdated<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::BannerModuleEntry,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe {
      Self::banner_module_entry__is_current_chara_card_banner_outdated_e82661c731::<P>(receiver, context, arg0, arg1)
    }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `chara_card_data__apply_chara_view_character_data_5e7ead2097`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn chara_card_data_apply_chara_view_character_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::ui::CharaCardData,
    arg1: *mut crate::native::client::ui::misc::CharaViewCharacterData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::chara_card_data__apply_chara_view_character_data_5e7ead2097::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `chara_card_data__apply_chara_view_character_data_and_banner_module_entry_33dbf20642`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn chara_card_data_apply_chara_view_character_data_and_banner_module_entry<
    P: crate::native::support::NativeProvider
  >(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::ui::CharaCardData,
    arg1: *mut crate::native::client::ui::misc::CharaViewCharacterData,
    arg2: *mut crate::native::client::ui::misc::BannerModuleEntry
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe {
      Self::chara_card_data__apply_chara_view_character_data_and_banner_module_entry_33dbf20642::<P>(
        receiver, context, arg0, arg1, arg2
      )
    }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `chara_view_character_data__apply_chara_card_data_506aa5a0a7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn chara_view_character_data_apply_chara_card_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::CharaViewCharacterData,
    arg1: *mut crate::native::client::game::ui::CharaCardData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::chara_view_character_data__apply_chara_card_data_506aa5a0a7::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `exported_portrait_data__apply_banner_module_entry_a96b17e7dd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn exported_portrait_data_apply_banner_module_entry<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::ExportedPortraitData,
    arg1: *mut crate::native::client::ui::misc::BannerModuleEntry
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::exported_portrait_data__apply_banner_module_entry_a96b17e7dd::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `has_chara_card_created_a175801c94`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_chara_card_created<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_chara_card_created_a175801c94::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `has_current_banner_data_cdb03fbe3f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_current_banner_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_current_banner_data_cdb03fbe3f::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `has_current_chara_card_ed70a233e0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_current_chara_card<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_current_chara_card_ed70a233e0::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `request_current_banner_data_f77fb3525c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_current_banner_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_current_banner_data_f77fb3525c::<P>(receiver, context) }
  }
}
