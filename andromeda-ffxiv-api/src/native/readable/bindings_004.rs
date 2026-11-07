// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::control::EmoteController {
  /// Readable binding for `is_in_emote_loop_74d2d23c0d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_in_emote_loop<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_in_emote_loop_74d2d23c0d::<P>(receiver, context) }
  }
}
impl crate::native::client::game::control::EmoteController {
  /// Readable binding for `play_emote_94c2a7848d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn play_emote<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::control::emote_controller_members::PlayEmoteOption
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::play_emote_94c2a7848d::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::control::EmoteController {
  /// Readable binding for `try_get_emote_details_222e05b36e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn try_get_emote_details<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::control::emote_controller_members::EmoteDetails
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::try_get_emote_details_222e05b36e::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::game::control::EmoteManager {
  /// Readable binding for `can_execute_emote_288666412f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn can_execute_emote<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::can_execute_emote_288666412f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::control::EmoteManager {
  /// Readable binding for `execute_emote_5a73e28f4a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn execute_emote<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: *mut crate::native::client::game::control::emote_controller_members::PlayEmoteOption
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::execute_emote_5a73e28f4a::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::control::EmoteManager {
  /// Readable binding for `instance_fab799df3b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_fab799df3b::<P>(context) }
  }
}
impl crate::native::client::game::control::InputManager {
  /// Readable binding for `get_mouse_button_hold_state_05f1494e86`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_mouse_button_hold_state<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::get_mouse_button_hold_state_05f1494e86::<P>(context) }
  }
}
impl crate::native::client::game::control::InputManager {
  /// Readable binding for `instance_862ad92bc4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_862ad92bc4::<P>(context) }
  }
}
impl crate::native::client::game::control::InputManager {
  /// Readable binding for `is_auto_running_415cae627f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_auto_running<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_auto_running_415cae627f::<P>(context) }
  }
}
impl crate::native::client::game::control::move_control::MoveController {
  /// Readable binding for `is_diving_e803678ac1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_diving<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_diving_e803678ac1::<P>(receiver, context) }
  }
}
impl crate::native::client::game::control::move_control::MoveController {
  /// Readable binding for `is_flying_bae027c35d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_flying<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_flying_bae027c35d::<P>(receiver, context) }
  }
}
impl crate::native::client::game::control::SpectatorSystem {
  /// Readable binding for `focus_on_object_6904204176`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn focus_on_object<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::focus_on_object_6904204176::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::control::SpectatorSystem {
  /// Readable binding for `focus_on_spot_1025229f0d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn focus_on_spot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::focus_on_spot_1025229f0d::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::control::TargetSystem {
  /// Readable binding for `get_hard_target_acae3b655e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_hard_target<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::object::GameObject, crate::native::support::CallError> {
    unsafe { Self::get_hard_target_acae3b655e::<P>(receiver, context) }
  }
}
impl crate::native::client::game::control::TargetSystem {
  /// Readable binding for `get_mouse_over_object_0905490537`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_mouse_over_object<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32,
    arg2: *mut crate::native::client::game::control::GameObjectArray,
    arg3: *mut crate::native::client::game::Camera
  ) -> core::result::Result<*mut crate::native::client::game::object::GameObject, crate::native::support::CallError> {
    unsafe { Self::get_mouse_over_object_0905490537::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::game::control::TargetSystem {
  /// Readable binding for `get_soft_target_85315db80e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_soft_target<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::object::GameObject, crate::native::support::CallError> {
    unsafe { Self::get_soft_target_85315db80e::<P>(receiver, context) }
  }
}
impl crate::native::client::game::control::TargetSystem {
  /// Readable binding for `get_target_object_92ee26719f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_target_object<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::object::GameObject, crate::native::support::CallError> {
    unsafe { Self::get_target_object_92ee26719f::<P>(receiver, context) }
  }
}
impl crate::native::client::game::control::TargetSystem {
  /// Readable binding for `handle_targeting_keybinds_6bf4c46fef`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_targeting_keybinds<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_targeting_keybinds_6bf4c46fef::<P>(receiver, context) }
  }
}
impl crate::native::client::game::control::TargetSystem {
  /// Readable binding for `instance_a8b8981206`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_a8b8981206::<P>(context) }
  }
}
impl crate::native::client::game::control::TargetSystem {
  /// Readable binding for `interact_with_object_cca40b6461`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn interact_with_object<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject,
    arg1: u8
  ) -> core::result::Result<u64, crate::native::support::CallError> {
    unsafe { Self::interact_with_object_cca40b6461::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::control::TargetSystem {
  /// Readable binding for `is_object_in_view_range_7bf319022b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_object_in_view_range<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_object_in_view_range_7bf319022b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::control::TargetSystem {
  /// Readable binding for `is_object_on_screen_bb3ffb1811`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_object_on_screen<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_object_on_screen_bb3ffb1811::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::control::TargetSystem {
  /// Readable binding for `open_object_interaction_d4c47ec153`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_object_interaction<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_object_interaction_d4c47ec153::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::control::TargetSystem {
  /// Readable binding for `set_hard_target_5aba1b5a35`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_hard_target<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject,
    arg1: u8,
    arg2: u8,
    arg3: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_hard_target_5aba1b5a35::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::game::control::TargetSystem {
  /// Readable binding for `set_soft_target_585fd96135`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_soft_target<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_soft_target_585fd96135::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::CurrencyManager {
  /// Readable binding for `get_item_count_39d7c65ca8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_item_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_item_count_39d7c65ca8::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::CurrencyManager {
  /// Readable binding for `get_item_count_remaining_45a1dfb447`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_item_count_remaining<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_item_count_remaining_45a1dfb447::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::CurrencyManager {
  /// Readable binding for `get_item_id_by_special_id_e0c622ec0f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_item_id_by_special_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_item_id_by_special_id_e0c622ec0f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::CurrencyManager {
  /// Readable binding for `get_item_max_count_a272c7e6be`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_item_max_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_item_max_count_a272c7e6be::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::CurrencyManager {
  /// Readable binding for `has_item_d1455b1969`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_item<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_item_d1455b1969::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::CurrencyManager {
  /// Readable binding for `instance_70ce30b4a4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_70ce30b4a4::<P>(context) }
  }
}
impl crate::native::client::game::CurrencyManager {
  /// Readable binding for `is_item_limited_8c14d80bc4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_item_limited<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_item_limited_8c14d80bc4::<P>(receiver, context, arg0) }
  }
}
