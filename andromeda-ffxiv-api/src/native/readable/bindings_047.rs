// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::ui::agent::AgentHUD {
  /// Readable binding for `open_system_menu_dc7d6f32d1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_system_menu<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkValue,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_system_menu_dc7d6f32d1::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentHUD {
  /// Readable binding for `set_main_command_enabled_state_273c61f2c7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_main_command_enabled_state<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_main_command_enabled_state_273c61f2c7::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentHUD {
  /// Readable binding for `update_exp_d0184880ff`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_exp<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::NumberArrayData,
    arg1: *mut crate::native::component::gui::StringArrayData,
    arg2: *mut crate::native::component::gui::StringArrayData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_exp_d0184880ff::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::agent::AgentHUD {
  /// Readable binding for `update_status_display_d3576da406`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_status_display<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::agent::hud_status_members::DisplayStatus,
    arg1: *mut crate::native::component::gui::StringArrayData,
    arg2: i32,
    arg3: i32,
    arg4: i32,
    arg5: u8,
    arg6: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_status_display_d3576da406::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5, arg6) }
  }
}
impl crate::native::client::ui::agent::AgentHUD {
  /// Readable binding for `update_target_info_15678b125f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_target_info<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_target_info_15678b125f::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentHousingPlant {
  /// Readable binding for `confirm_seed_and_soil_selection_f6de144210`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn confirm_seed_and_soil_selection<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::confirm_seed_and_soil_selection_f6de144210::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentHousingPortal {
  /// Readable binding for `confirm_teleport_da12b7d457`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn confirm_teleport<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkValue
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::confirm_teleport_da12b7d457::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentHousingPortal {
  /// Readable binding for `open_portal_menu_a9f5512785`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_portal_menu<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_portal_menu_a9f5512785::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::agent::AgentHousingPortal {
  /// Readable binding for `process_action_fd1c016529`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_action<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkValue
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::process_action_fd1c016529::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentHousingPortal {
  /// Readable binding for `process_menu_confirm_afadb0eed8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_menu_confirm<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkValue
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::process_menu_confirm_afadb0eed8::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentHousingPortal {
  /// Readable binding for `process_portal_menu_select_bb510c4099`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_portal_menu_select<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkValue
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::process_portal_menu_select_bb510c4099::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentHousingPortal {
  /// Readable binding for `read_packet_e4113b09c5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn read_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::HousingPortalPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::read_packet_e4113b09c5::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentHousingPortal {
  /// Readable binding for `select_ward_9aff05b656`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn select_ward<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::select_ward_9aff05b656::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentHousingPortal {
  /// Readable binding for `teleport_to_own_estate_ward_1130a52f3f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn teleport_to_own_estate_ward<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::teleport_to_own_estate_ward_1130a52f3f::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentHousingSignboard {
  /// Readable binding for `read_packet_d5599ca38c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn read_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::HousingSignboardPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::read_packet_d5599ca38c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentHowTo {
  /// Readable binding for `get_adjusted_how_to_icon_id_b2840b21c7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_adjusted_how_to_icon_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: u8,
    arg2: u8
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_adjusted_how_to_icon_id_b2840b21c7::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::agent::AgentHowToNotice {
  /// Readable binding for `show_notice_5618f9f3fa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn show_notice<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::show_notice_5618f9f3fa::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentInclusionShop {
  /// Readable binding for `select_category_f91c9d607d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn select_category<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::select_category_f91c9d607d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentInspect {
  /// Readable binding for `examine_character_cf1ecaa01c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn examine_character<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::examine_character_cf1ecaa01c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentInspect {
  /// Readable binding for `receive_search_comment_2fdee5b383`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn receive_search_comment<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::receive_search_comment_2fdee5b383::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `dtor_db94b25782`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::ui::agent::AgentInterface, crate::native::support::CallError>
  {
    unsafe { Self::dtor_db94b25782::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `focus_addon_7a66f52f84`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn focus_addon<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::focus_addon_7a66f52f84::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `get_addon_id_10d32a5e95`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_addon_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_addon_id_10d32a5e95::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `hide_0c9a9c1605`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn hide<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::hide_0c9a9c1605::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `hide_addon_4e19b6b517`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn hide_addon<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::hide_addon_4e19b6b517::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `is_activatable_f87a55631d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_activatable<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_activatable_f87a55631d::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `is_addon_hidden_4eb0e7719b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_addon_hidden<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_addon_hidden_4eb0e7719b::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `is_addon_ready_78999910e2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_addon_ready<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_addon_ready_78999910e2::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `is_addon_shown_2eaaee7231`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_addon_shown<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_addon_shown_2eaaee7231::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `is_agent_active_7f5e845110`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_agent_active<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_agent_active_7f5e845110::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `on_class_job_change_4797115632`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_class_job_change<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_class_job_change_4797115632::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `on_level_change_374cf77926`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_level_change<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_level_change_374cf77926::<P>(receiver, context, arg0, arg1) }
  }
}
