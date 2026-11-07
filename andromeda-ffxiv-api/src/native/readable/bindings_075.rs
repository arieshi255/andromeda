// Generated from accepted wrapper signatures; do not edit.
impl crate::native::component::gui::AtkEventDispatcher {
  /// Readable binding for `remove_event_302ad1ed65`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_event<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkEvent
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::remove_event_302ad1ed65::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkEventListener {
  /// Readable binding for `dtor_5cf5d919a4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::component::gui::AtkEventListener, crate::native::support::CallError> {
    unsafe { Self::dtor_5cf5d919a4::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkEventManager {
  /// Readable binding for `clear_events_f137ede4cc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear_events<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::clear_events_f137ede4cc::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkExternalInterface {
  /// Readable binding for `call_handler_8e19d6f3a7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn call_handler<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkValue,
    arg1: u32,
    arg2: u32,
    arg3: *mut crate::native::component::gui::AtkValue
  ) -> core::result::Result<*mut crate::native::component::gui::AtkValue, crate::native::support::CallError> {
    unsafe { Self::call_handler_8e19d6f3a7::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::gui::AtkExternalInterface {
  /// Readable binding for `play_sound_effect_e9e6e4c105`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn play_sound_effect<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkValue,
    arg1: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::play_sound_effect_e9e6e4c105::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkFontAnalyzerBase {
  /// Readable binding for `lay_out_character_48202c9ae8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn lay_out_character<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut *mut u8,
    arg1: *mut crate::native::component::gui::AtkFontAnalyzerState
  ) -> core::result::Result<*mut u8, crate::native::support::CallError> {
    unsafe { Self::lay_out_character_48202c9ae8::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkFontCodeModule {
  /// Readable binding for `fit_units_e78157cb1d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn fit_units<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8,
    arg1: i32,
    arg2: i32,
    arg3: *mut i32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::fit_units_e78157cb1d::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::gui::AtkFontCodeModule {
  /// Readable binding for `split_word_bb2ffa28bc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn split_word<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32,
    arg2: *mut u8,
    arg3: *mut u8,
    arg4: u8
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::split_word_bb2ffa28bc::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::component::gui::AtkFontManager {
  /// Readable binding for `build_font_71c2f3c9b2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn build_font<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::build_font_71c2f3c9b2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::atk_font_manager_members::FontSet {
  /// Readable binding for `get_glyph_c955a61cfc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_glyph<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::component::gui::atk_font_manager_members::Font
  ) -> core::result::Result<
    *mut crate::native::component::gui::atk_font_manager_members::Glyph,
    crate::native::support::CallError
  > {
    unsafe { Self::get_glyph_c955a61cfc::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::atk_font_manager_members::FontSet {
  /// Readable binding for `pick_font_291eb4d27a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn pick_font<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::component::gui::atk_font_manager_members::Font,
    crate::native::support::CallError
  > {
    unsafe { Self::pick_font_291eb4d27a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkFontManager {
  /// Readable binding for `game_font_table_5cffd538c5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn game_font_table<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::game_font_table_5cffd538c5::<P>(context) }
  }
}
impl crate::native::component::gui::AtkFontManager {
  /// Readable binding for `lobby_font_table_high_resolution_76741cd3c8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn lobby_font_table_high_resolution<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::lobby_font_table_high_resolution_76741cd3c8::<P>(context) }
  }
}
impl crate::native::component::gui::AtkFontManager {
  /// Readable binding for `lobby_font_table_standard_resolution_07ae4059cf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn lobby_font_table_standard_resolution<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::lobby_font_table_standard_resolution_07ae4059cf::<P>(context) }
  }
}
impl crate::native::component::gui::AtkFontManager {
  /// Readable binding for `unload_fonts_fb9b676ba8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unload_fonts<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::unload_fonts_fb9b676ba8::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkImageNode {
  /// Readable binding for `load_icon_texture_c46d4df553`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_icon_texture<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::load_icon_texture_c46d4df553::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkImageNode {
  /// Readable binding for `unload_texture_17a31949fc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unload_texture<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::unload_texture_17a31949fc::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkInputManager {
  /// Readable binding for `handle_focus_a3941c042e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_focus<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::RaptureAtkUnitManager,
    arg1: *mut crate::native::component::gui::atk_input_manager_members::FocusEntry,
    arg2: *mut crate::native::component::gui::atk_event_dispatcher_members::Event
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::handle_focus_a3941c042e::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkInputManager {
  /// Readable binding for `handle_input_78c3f3a5f6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_input<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkUnitManager,
    arg1: *mut crate::native::component::gui::AtkCollisionManager
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_input_78c3f3a5f6::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkInputManager {
  /// Readable binding for `set_focus_d218e08f0b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_focus<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkResNode,
    arg1: *mut crate::native::component::gui::AtkUnitBase,
    arg2: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_focus_d218e08f0b::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkManagedInterface {
  /// Readable binding for `get_managed_unit_base_445cde7d49`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_managed_unit_base<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::component::gui::AtkUnitBase, crate::native::support::CallError> {
    unsafe { Self::get_managed_unit_base_445cde7d49::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkManagedInterface {
  /// Readable binding for `managed_hide_dd02d60008`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn managed_hide<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::managed_hide_dd02d60008::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkManagedInterface {
  /// Readable binding for `managed_invoke_1243c5d1f4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn managed_invoke<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut core::ffi::c_void,
    arg2: *mut crate::native::component::gui::AtkResNode
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::managed_invoke_1243c5d1f4::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkModule {
  /// Readable binding for `handle_addon_agent_callback_74e34cb1cd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_addon_agent_callback<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkValue,
    arg1: *mut crate::native::component::gui::AtkValue,
    arg2: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkValue, crate::native::support::CallError> {
    unsafe { Self::handle_addon_agent_callback_74e34cb1cd::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkModule {
  /// Readable binding for `handle_input_f873051ad8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_input<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::UIInputData,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::handle_input_f873051ad8::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkModule {
  /// Readable binding for `is_addon_focused_01e3b0cfdf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_addon_focused<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_addon_focused_01e3b0cfdf::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkModule {
  /// Readable binding for `is_text_input_active_e688e87390`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_text_input_active<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_text_input_active_e688e87390::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkModule {
  /// Readable binding for `set_addon_depth_layer_6e17ecfe70`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_addon_depth_layer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_addon_depth_layer_6e17ecfe70::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkModule {
  /// Readable binding for `update_0675bd500c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_0675bd500c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkModuleEvent {
  /// Readable binding for `call_handler_b0b2b16ba2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn call_handler<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkValue,
    arg1: u32,
    arg2: *mut crate::native::component::gui::AtkValue,
    arg3: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkValue, crate::native::support::CallError> {
    unsafe { Self::call_handler_b0b2b16ba2::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
  /// Readable binding for `receive_event_ddb6b8b77b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn receive_event<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkValue,
    arg1: *mut crate::native::component::gui::AtkValue,
    arg2: u32,
    arg3: u64
  ) -> core::result::Result<*mut crate::native::component::gui::AtkValue, crate::native::support::CallError> {
    unsafe { Self::receive_event_ddb6b8b77b::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
  /// Readable binding for `receive_event_with_result_f4558cc479`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn receive_event_with_result<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkValue,
    arg1: *mut crate::native::component::gui::AtkValue,
    arg2: u32,
    arg3: u64
  ) -> core::result::Result<*mut crate::native::component::gui::AtkValue, crate::native::support::CallError> {
    unsafe { Self::receive_event_with_result_f4558cc479::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
