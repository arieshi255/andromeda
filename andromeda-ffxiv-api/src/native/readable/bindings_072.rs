// Generated from accepted wrapper signatures; do not edit.
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `handle_mouse_down_873ca67d3c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_mouse_down<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkEvent,
    arg1: *mut crate::native::component::gui::atk_event_data_members::AtkMouseData
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::handle_mouse_down_873ca67d3c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `handle_mouse_up_5cc985de24`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_mouse_up<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkEvent,
    arg1: *mut crate::native::component::gui::atk_event_data_members::AtkMouseData,
    arg2: i32,
    arg3: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::handle_mouse_up_5cc985de24::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `handle_mouse_wheel_2162ccb142`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_mouse_wheel<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkEvent,
    arg1: *mut crate::native::component::gui::atk_event_data_members::AtkMouseData
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::handle_mouse_wheel_2162ccb142::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `is_item_visible_3b7d63d9ab`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_item_visible<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_item_visible_3b7d63d9ab::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `is_scroll_bar_being_dragged_6f3d220864`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_scroll_bar_being_dragged<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_scroll_bar_being_dragged_6f3d220864::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `recalculate_visible_items_64af88bd60`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn recalculate_visible_items<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::recalculate_visible_items_64af88bd60::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `scroll_to_item_52e0c557ca`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn scroll_to_item<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::scroll_to_item_52e0c557ca::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `select_item_0fbc8288ca`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn select_item<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::select_item_0fbc8288ca::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `set_drag_drop_payload_data_f715dca224`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_drag_drop_payload_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: i32,
    arg2: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_drag_drop_payload_data_f715dca224::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `set_item_count_6652369704`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_item_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_item_count_6652369704::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `set_item_disabled_state_8f35d3766d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_item_disabled_state<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_item_disabled_state_8f35d3766d::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `set_item_highlighted_state_3f5908b164`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_item_highlighted_state<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_item_highlighted_state_3f5908b164::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `set_item_icon_32cb88d0ca`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_item_icon<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_item_icon_32cb88d0ca::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `set_item_labels_600df466b0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_item_labels_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16,
    arg1: *mut *const core::ffi::c_char,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_item_labels_600df466b0::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `set_item_renderer_flags_d68e8aa513`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_item_renderer_flags<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_item_renderer_flags_d68e8aa513::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `set_size_700694fc2b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_size<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_size_700694fc2b::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `set_visible_column_count_e5ce2be61c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_visible_column_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_visible_column_count_e5ce2be61c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `set_visible_row_count_68da08c625`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_visible_row_count_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_visible_row_count_68da08c625::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `setup_renderer_e8bd47b09d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_renderer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkComponentListItemPopulator,
    arg1: *mut crate::native::component::gui::atk_component_list_members::ColumnNodeInfo,
    arg2: u8,
    arg3: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_renderer_e8bd47b09d::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `toggle_dropping_disabled_b1f9c62e31`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn toggle_dropping_disabled<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::toggle_dropping_disabled_b1f9c62e31::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `toggle_scroll_bar_visibility_a25bbdbc8c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn toggle_scroll_bar_visibility<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::toggle_scroll_bar_visibility_a25bbdbc8c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `toggle_scroll_snapping_d8650bb9c1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn toggle_scroll_snapping<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::toggle_scroll_snapping_d8650bb9c1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentList {
  /// Readable binding for `update_list_items_fcdf8deb15`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_list_items<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_list_items_fcdf8deb15::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkComponentListItemPopulator {
  /// Readable binding for `ctor_8e5febea28`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkEventListener,
    arg1: Option<
      unsafe extern "win64" fn(
        *mut crate::native::component::gui::AtkEventListener,
        *mut crate::native::component::gui::atk_component_list_item_populator_members::ListItemInfo,
        *mut *mut crate::native::component::gui::AtkResNode
      ) -> ()
    >
  ) -> core::result::Result<
    *mut crate::native::component::gui::AtkComponentListItemPopulator,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_8e5febea28::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkComponentListItemPopulator {
  /// Readable binding for `ctor_with_renderer_1cec165666`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor_with_renderer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkEventListener,
    arg1: Option<
      unsafe extern "win64" fn(
        *mut crate::native::component::gui::AtkEventListener,
        i32,
        *mut *mut crate::native::component::gui::AtkResNode,
        *mut crate::native::component::gui::AtkComponentListItemRenderer
      ) -> ()
    >
  ) -> core::result::Result<
    *mut crate::native::component::gui::AtkComponentListItemPopulator,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_with_renderer_1cec165666::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkComponentListItemRenderer {
  /// Readable binding for `ctor_c2334dc539`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::component::gui::AtkComponentListItemRenderer,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_c2334dc539::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkComponentListItemRenderer {
  /// Readable binding for `start_drag_drop_b28c8e1995`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn start_drag_drop<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u32,
    arg2: i32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkComponentDragDrop, crate::native::support::CallError>
  {
    unsafe { Self::start_drag_drop_b28c8e1995::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkComponentMap {
  /// Readable binding for `ctor_93d4d01ee1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::component::gui::AtkComponentMap, crate::native::support::CallError> {
    unsafe { Self::ctor_93d4d01ee1::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkComponentMap {
  /// Readable binding for `set_map_offset_f5899b0a48`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_map_offset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32,
    arg1: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_map_offset_f5899b0a48::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkComponentMap {
  /// Readable binding for `set_map_scale_e740bb8e6e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_map_scale_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_map_scale_e740bb8e6e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkComponentMap {
  /// Readable binding for `set_map_size_e4905401f9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_map_size<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32,
    arg1: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_map_size_e4905401f9::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkComponentNumericInput {
  /// Readable binding for `ctor_ac89d0234c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::component::gui::AtkComponentNumericInput,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_ac89d0234c::<P>(receiver, context) }
  }
}
