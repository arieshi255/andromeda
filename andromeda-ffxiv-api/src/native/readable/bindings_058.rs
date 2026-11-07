// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::ui::misc::MountListModule {
  /// Readable binding for `add_to_unseen_mounts_44ac436e17`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_to_unseen_mounts<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::add_to_unseen_mounts_44ac436e17::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::MountListModule {
  /// Readable binding for `remove_from_favorites_4b8a713714`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_from_favorites<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::remove_from_favorites_4b8a713714::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::MountListModule {
  /// Readable binding for `remove_from_unseen_mounts_b3e687b2a7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_from_unseen_mounts<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::remove_from_unseen_mounts_b3e687b2a7::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::PronounModule {
  /// Readable binding for `process_string_ce39f94c75`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_string<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: u8,
    arg2: i32
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::process_string_ce39f94c75::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `create_gearset_internal_ff1cb78e89`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_gearset_internal<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::create_gearset_internal_ff1cb78e89::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `create_gearset_5ae73ba1a6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::create_gearset_5ae73ba1a6::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `delete_gearset_23f17b928a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn delete_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::delete_gearset_23f17b928a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `equip_gearset_59ff7d9265`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn equip_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::equip_gearset_59ff7d9265::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `equip_gearset_internal_9db42a7432`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn equip_gearset_internal<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::equip_gearset_internal_9db42a7432::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `find_gearset_id_by_name_de3c20bea2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn find_gearset_id_by_name<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::find_gearset_id_by_name_de3c20bea2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `first_empty_gearset_slot_2be3169f6c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn first_empty_gearset_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::first_empty_gearset_slot_2be3169f6c::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `get_banner_index_8d681c28ba`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_banner_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<i8, crate::native::support::CallError> {
    unsafe { Self::get_banner_index_8d681c28ba::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `get_class_job_icon_for_gearset_a5b264a898`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_class_job_icon_for_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_class_job_icon_for_gearset_a5b264a898::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `get_gearset_f76be14667`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<
    *mut crate::native::client::ui::misc::rapture_gearset_module_members::GearsetEntry,
    crate::native::support::CallError
  > {
    unsafe { Self::get_gearset_f76be14667::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `has_linked_banner_54045130af`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_linked_banner<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_linked_banner_54045130af::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `has_linked_banner_by_enabled_index_8faea9069a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_linked_banner_by_enabled_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_linked_banner_by_enabled_index_8faea9069a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `has_linked_glamour_plate_b46eba9751`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_linked_glamour_plate<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_linked_glamour_plate_b46eba9751::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `is_item_registered_to_gearset_ae88152307`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_item_registered_to_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::InventoryItem,
    arg1: *mut core::ffi::c_void,
    arg2: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_item_registered_to_gearset_ae88152307::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `is_valid_gearset_6d3a5ed689`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_valid_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_valid_gearset_6d3a5ed689::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `link_glamour_plate_95737d89be`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn link_glamour_plate<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::link_glamour_plate_95737d89be::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `reassign_gearset_id_7c36611ded`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reassign_gearset_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::reassign_gearset_id_7c36611ded::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `rename_gearset_3db40aab2f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn rename_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::rename_gearset_3db40aab2f::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `resolve_id_from_enabled_index_f781848964`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn resolve_id_from_enabled_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::resolve_id_from_enabled_index_f781848964::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `set_banner_index_e1cf34b839`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_banner_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: i8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_banner_index_e1cf34b839::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::RaptureGearsetModule {
  /// Readable binding for `update_gearset_1c6def7214`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_gearset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::update_gearset_1c6def7214::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback {
  /// Readable binding for `dtor_31b4fb14b0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_31b4fb14b0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback {
  /// Readable binding for `reset_all_hotbars_38a33f7263`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_all_hotbars<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::RaptureHotbarModule
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::reset_all_hotbars_38a33f7263::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback {
  /// Readable binding for `reset_pv_e_hotbars_for_class_54fbb8aec2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_pv_e_hotbars_for_class<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::RaptureHotbarModule,
    arg1: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::reset_pv_e_hotbars_for_class_54fbb8aec2::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback {
  /// Readable binding for `reset_pv_p_hotbars_for_class_01cae68b20`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_pv_p_hotbars_for_class<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::RaptureHotbarModule,
    arg1: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::reset_pv_p_hotbars_for_class_01cae68b20::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot {
  /// Readable binding for `clear_193c14a441`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::clear_193c14a441::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot {
  /// Readable binding for `get_apparent_icon_recast_charges_64f4490954`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_apparent_icon_recast_charges<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_apparent_icon_recast_charges_64f4490954::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot {
  /// Readable binding for `get_slot_action_cooldown_percentage_5d9de4f963`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_slot_action_cooldown_percentage<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut i32,
    arg1: i32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_slot_action_cooldown_percentage_5d9de4f963::<P>(receiver, context, arg0, arg1) }
  }
}
