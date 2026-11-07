// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `to_upper_2cf231a156`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn to_upper<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8,
    arg2: u8,
    arg3: *mut u8
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::to_upper_2cf231a156::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::system::threading::Thread {
  /// Readable binding for `dtor_3eab5da7f7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::system::threading::Thread, crate::native::support::CallError>
  {
    unsafe { Self::dtor_3eab5da7f7::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::threading::Thread {
  /// Readable binding for `request_stop_5a0f981ba6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_stop<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_stop_5a0f981ba6::<P>(receiver, context) }
  }
}
impl crate::native::client::system::threading::Thread {
  /// Readable binding for `run_7d03b82980`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn run<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::run_7d03b82980::<P>(receiver, context) }
  }
}
impl crate::native::client::system::threading::ThreadManager {
  /// Readable binding for `instance_6ca76d7b1b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_6ca76d7b1b::<P>(context) }
  }
}
impl crate::native::client::ui::AddonAOZNotebook {
  /// Readable binding for `set_tab_caf703468c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_tab_caf703468c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::AddonActionBarBase {
  /// Readable binding for `pulse_action_bar_slot_4b32007dd9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn pulse_action_bar_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::pulse_action_bar_slot_4b32007dd9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonActionBarBase {
  /// Readable binding for `show_tooltip_98e2cdb91d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn show_tooltip<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkResNode,
    arg1: *mut crate::native::component::gui::NumberArrayData,
    arg2: *mut crate::native::component::gui::StringArrayData,
    arg3: i32,
    arg4: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::show_tooltip_98e2cdb91d::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::ui::AddonActionBarBase {
  /// Readable binding for `update_hotbar_slot_97c4ce9a9c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_hotbar_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::ActionBarSlot,
    arg1: *mut crate::native::component::gui::NumberArrayData,
    arg2: *mut crate::native::component::gui::StringArrayData,
    arg3: i32,
    arg4: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_hotbar_slot_97c4ce9a9c::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::ui::AddonActionCross {
  /// Readable binding for `get_bar_target_ccb17e8940`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_bar_target<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut u8
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_bar_target_ccb17e8940::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::ui::AddonAetherCurrent {
  /// Readable binding for `set_tab_4ae29cab24`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_tab_4ae29cab24::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonArmouryBoard {
  /// Readable binding for `next_tab_103e013f5d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn next_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::next_tab_103e013f5d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonArmouryBoard {
  /// Readable binding for `previous_tab_ee17f7a53b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn previous_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::previous_tab_ee17f7a53b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonBuddy {
  /// Readable binding for `set_tab_045d867183`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_tab_045d867183::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonCharaSelectWorldServer {
  /// Readable binding for `on_world_list_item_populate_27a65d92fc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_world_list_item_populate<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut *mut crate::native::component::gui::AtkResNode,
    arg2: *mut crate::native::component::gui::AtkComponentListItemRenderer
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_world_list_item_populate_27a65d92fc::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::AddonCharacter {
  /// Readable binding for `set_tab_71eab134ae`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_tab_71eab134ae::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonCharacterClass {
  /// Readable binding for `set_tab_d5ea7429a4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_tab_d5ea7429a4::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonChatLog {
  /// Readable binding for `change_tab_5cc0a7f40e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn change_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::change_tab_5cc0a7f40e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonChatLog {
  /// Readable binding for `is_zoomed_5996c0ac53`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_zoomed<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_zoomed_5996c0ac53::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::AddonContextMenu {
  /// Readable binding for `on_menu_selected_3c6362ce13`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_menu_selected<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::on_menu_selected_3c6362ce13::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::AddonFateProgress {
  /// Readable binding for `set_tab_9b86075137`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut crate::native::component::gui::AtkEvent
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_tab_9b86075137::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::AddonFlyText {
  /// Readable binding for `add_fly_text_dd9b861870`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_fly_text<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: *mut crate::native::component::gui::NumberArrayData,
    arg3: u32,
    arg4: u32,
    arg5: *mut crate::native::component::gui::StringArrayData,
    arg6: u32,
    arg7: u32,
    arg8: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe {
      Self::add_fly_text_dd9b861870::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8)
    }
  }
}
impl crate::native::client::ui::AddonGSInfoEditDeck {
  /// Readable binding for `set_selected_card_5aa7b5b52c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_selected_card<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_selected_card_5aa7b5b52c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonGathering {
  /// Readable binding for `notify_quick_gather_state_31fb2dc7f2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn notify_quick_gather_state<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::notify_quick_gather_state_31fb2dc7f2::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::AddonInventory {
  /// Readable binding for `set_tab_403c16ecaa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_tab_403c16ecaa::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonInventoryBuddy {
  /// Readable binding for `set_tab_2756382f86`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_tab_2756382f86::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonInventoryEvent {
  /// Readable binding for `set_tab_3928afb505`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_tab_3928afb505::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonInventoryExpansion {
  /// Readable binding for `set_tab_d04c6494f0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_tab_d04c6494f0::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::AddonInventoryLarge {
  /// Readable binding for `set_tab_8fca7fd5c7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_tab_8fca7fd5c7::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonInventoryRetainer {
  /// Readable binding for `set_tab_f1322b44f4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_tab_f1322b44f4::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonInventoryRetainerLarge {
  /// Readable binding for `set_tab_a02d72818c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_tab_a02d72818c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::AddonItemDetail {
  /// Readable binding for `generate_item_tooltip_2a29225ca4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn generate_item_tooltip<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::NumberArrayData,
    arg1: *mut crate::native::component::gui::StringArrayData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::generate_item_tooltip_2a29225ca4::<P>(receiver, context, arg0, arg1) }
  }
}
