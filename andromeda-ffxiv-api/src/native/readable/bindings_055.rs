// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `request_current_chara_card_440fcc4434`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_current_chara_card<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_current_chara_card_440fcc4434::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::BannerHelper {
  /// Readable binding for `send_banner_data_10df0074cd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn send_banner_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::ui::BannerData
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::send_banner_data_10df0074cd::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::BannerModule {
  /// Readable binding for `create_banner_3b6e3e2c49`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_banner<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::ui::misc::BannerModuleEntry, crate::native::support::CallError>
  {
    unsafe { Self::create_banner_3b6e3e2c49::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::BannerModule {
  /// Readable binding for `delete_banner_1676dc230e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn delete_banner<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::delete_banner_1676dc230e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::BannerModule {
  /// Readable binding for `get_banner_by_id_c051529192`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_banner_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<*mut crate::native::client::ui::misc::BannerModuleEntry, crate::native::support::CallError>
  {
    unsafe { Self::get_banner_by_id_c051529192::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::BannerModule {
  /// Readable binding for `get_banner_id_by_banner_index_9e4f1bb770`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_banner_id_by_banner_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_banner_id_by_banner_index_9e4f1bb770::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::BannerModule {
  /// Readable binding for `get_next_id_7936dc783f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_next_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_next_id_7936dc783f::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::BannerModuleEntry {
  /// Readable binding for `equal_to_9bf6579ba9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn equal_to<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::BannerModuleEntry
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::equal_to_9bf6579ba9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CatalogSearchBookmarkModule {
  /// Readable binding for `add_to_wishlist_ddfec88001`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_to_wishlist<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::add_to_wishlist_ddfec88001::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CatalogSearchBookmarkModule {
  /// Readable binding for `remove_from_wishlist_46fcde669e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_from_wishlist<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::remove_from_wishlist_46fcde669e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `ctor_b533b4384b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::ui::misc::CharaView, crate::native::support::CallError> {
    unsafe { Self::ctor_b533b4384b::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `dtor_42c207e1c9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::ui::misc::CharaView, crate::native::support::CallError> {
    unsafe { Self::dtor_42c207e1c9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `get_character_0ad8902f3f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_character<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::character::Character, crate::native::support::CallError>
  {
    unsafe { Self::get_character_0ad8902f3f::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `initialize_827b74cc7a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::agent::AgentInterface,
    arg1: u32,
    arg2: isize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::initialize_827b74cc7a::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `on_ready_cb0f9767aa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_ready<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_ready_cb0f9767aa::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `release_4188019835`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn release<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::release_4188019835::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `render_29ab7c6170`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn render<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::render_29ab7c6170::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `reset_positions_f7cb867b3a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_positions<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_positions_f7cb867b3a::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `set_camera_distance_9360ba92db`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_camera_distance<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_camera_distance_9360ba92db::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `set_camera_x_and_y_4d486bb302`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_camera_x_and_y<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32,
    arg1: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_camera_x_and_y_4d486bb302::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `set_camera_yaw_and_pitch_53d86cd56c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_camera_yaw_and_pitch<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32,
    arg1: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_camera_yaw_and_pitch_53d86cd56c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `set_item_slot_data_079474628d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_item_slot_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u32,
    arg2: u8,
    arg3: u8,
    arg4: u32,
    arg5: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_item_slot_data_079474628d::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `set_model_data_32034b42d8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_model_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::CharaViewModelData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_model_data_32034b42d8::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `toggle_draw_weapon_182d368312`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn toggle_draw_weapon<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::toggle_draw_weapon_182d368312::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `unequip_gear_d018ed6d52`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unequip_gear<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::unequip_gear_d018ed6d52::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::CharaView {
  /// Readable binding for `update_40242c15c8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::character::Character
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_40242c15c8::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::CharaViewCharacterData {
  /// Readable binding for `ctor_7256fabb81`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::ui::misc::CharaViewCharacterData,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_7256fabb81::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaViewCharacterData {
  /// Readable binding for `import_local_player_equipment_2fd6a31b86`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn import_local_player_equipment<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::import_local_player_equipment_2fd6a31b86::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaViewModelData {
  /// Readable binding for `copy_from_character_301aed00ce`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn copy_from_character<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::Character
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::copy_from_character_301aed00ce::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `apply_camera_positions_681cb2c0dc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn apply_camera_positions<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::apply_camera_positions_681cb2c0dc::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `ctor_2d8f01685b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::ui::misc::CharaViewPortrait, crate::native::support::CallError>
  {
    unsafe { Self::ctor_2d8f01685b::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `export_portrait_data_528411ceb6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn export_portrait_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::ExportedPortraitData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::export_portrait_data_528411ceb6::<P>(receiver, context, arg0) }
  }
}
