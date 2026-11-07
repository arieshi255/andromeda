// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::HousingTerritory {
  /// Readable binding for `dtor_de508c969b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::game::HousingTerritory, crate::native::support::CallError> {
    unsafe { Self::dtor_de508c969b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::HousingTerritory {
  /// Readable binding for `is_loaded_5dbd412d55`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_loaded<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_loaded_5dbd412d55::<P>(receiver, context) }
  }
}
impl crate::native::client::game::HousingTerritory {
  /// Readable binding for `update_aa99030a6a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_aa99030a6a::<P>(receiver, context) }
  }
}
impl crate::native::client::game::instance_content::ContentDirector {
  /// Readable binding for `apply_map_effect_bd76001550`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn apply_map_effect<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u16,
    arg2: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::apply_map_effect_bd76001550::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::instance_content::ContentDirector {
  /// Readable binding for `get_content_time_max_8ea48129d4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_content_time_max<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_content_time_max_8ea48129d4::<P>(receiver, context) }
  }
}
impl crate::native::client::game::instance_content::ContentDirector {
  /// Readable binding for `get_current_level_122b3eabcd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_level<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_current_level_122b3eabcd::<P>(receiver, context) }
  }
}
impl crate::native::client::game::instance_content::ContentDirector {
  /// Readable binding for `get_instance_content_text_1e5691c93e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_instance_content_text<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::get_instance_content_text_1e5691c93e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::instance_content::ContentDirector {
  /// Readable binding for `get_max_level_f3ea41f926`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_max_level<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_max_level_f3ea41f926::<P>(receiver, context) }
  }
}
impl crate::native::client::game::instance_content::ContentDirector {
  /// Readable binding for `load_instance_content_texts_a2ef85fb97`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_instance_content_texts<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::load_instance_content_texts_a2ef85fb97::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::instance_content::ContentDirector {
  /// Readable binding for `play_map_effect_timeline_15ebbca9bf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn play_map_effect_timeline<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::play_map_effect_timeline_15ebbca9bf::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::instance_content::ContentDirector {
  /// Readable binding for `process_common_director_update_a2bfbb7120`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_common_director_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    arg4: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_common_director_update_a2bfbb7120::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::game::instance_content::ContentDirector {
  /// Readable binding for `process_director_specific_director_update_4742bd4c39`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_director_specific_director_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_director_specific_director_update_4742bd4c39::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::instance_content::DynamicEvent {
  /// Readable binding for `is_active_90ae3081fa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_active<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_active_90ae3081fa::<P>(receiver, context) }
  }
}
impl crate::native::client::game::instance_content::DynamicEventContainer {
  /// Readable binding for `get_current_event_47ec08720c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_event<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::instance_content::DynamicEvent,
    crate::native::support::CallError
  > {
    unsafe { Self::get_current_event_47ec08720c::<P>(receiver, context) }
  }
}
impl crate::native::client::game::instance_content::DynamicEventContainer {
  /// Readable binding for `get_instance_2f64c106bb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::instance_content::DynamicEventContainer,
    crate::native::support::CallError
  > {
    unsafe { Self::get_instance_2f64c106bb::<P>(context) }
  }
}
impl crate::native::client::game::instance_content::InstanceContentCrucibleOfTheUnbroken {
  /// Readable binding for `use_item_10d3c299c6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn use_item<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::use_item_10d3c299c6::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::instance_content::InstanceContentDeepDungeon {
  /// Readable binding for `use_pomander_c60490b8a0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn use_pomander<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::use_pomander_c60490b8a0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::instance_content::InstanceContentDeepDungeon {
  /// Readable binding for `use_stone_e949d46248`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn use_stone<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::use_stone_e949d46248::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::instance_content::InstanceContentDirector {
  /// Readable binding for `dispatch_content_specific_director_update_03ad6ba89b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dispatch_content_specific_director_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::dispatch_content_specific_director_update_03ad6ba89b::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::instance_content::InstanceContentDirector {
  /// Readable binding for `process_content_specific_director_update_4db2a0b369`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_content_specific_director_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    arg4: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe {
      Self::process_content_specific_director_update_4db2a0b369::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4)
    }
  }
}
impl crate::native::client::game::instance_content::PublicContentBozja {
  /// Readable binding for `get_instance_51ce90207f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::instance_content::PublicContentBozja,
    crate::native::support::CallError
  > {
    unsafe { Self::get_instance_51ce90207f::<P>(context) }
  }
}
impl crate::native::client::game::instance_content::PublicContentBozja {
  /// Readable binding for `get_state_eab8bfcce2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_state<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::instance_content::BozjaState,
    crate::native::support::CallError
  > {
    unsafe { Self::get_state_eab8bfcce2::<P>(context) }
  }
}
impl crate::native::client::game::instance_content::PublicContentBozja {
  /// Readable binding for `use_from_holster_453a5540d9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn use_from_holster<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::use_from_holster_453a5540d9::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::instance_content::PublicContentDirector {
  /// Readable binding for `dispatch_content_specific_director_update_8693458e6e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dispatch_content_specific_director_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::dispatch_content_specific_director_update_8693458e6e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::instance_content::PublicContentDirector {
  /// Readable binding for `process_content_specific_director_update_418578f4e2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_content_specific_director_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    arg4: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe {
      Self::process_content_specific_director_update_418578f4e2::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4)
    }
  }
}
impl crate::native::client::game::instance_content::PublicContentOccultCrescent {
  /// Readable binding for `change_support_job_f662583ee7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn change_support_job<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::change_support_job_f662583ee7::<P>(context, arg0) }
  }
}
impl crate::native::client::game::instance_content::PublicContentOccultCrescent {
  /// Readable binding for `get_instance_b790fa57c4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::instance_content::PublicContentOccultCrescent,
    crate::native::support::CallError
  > {
    unsafe { Self::get_instance_b790fa57c4::<P>(context) }
  }
}
impl crate::native::client::game::instance_content::PublicContentOccultCrescent {
  /// Readable binding for `get_mkd_data_030003182b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_mkd_data<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::instance_content::OccultCrescentMKDData,
    crate::native::support::CallError
  > {
    unsafe { Self::get_mkd_data_030003182b::<P>(context) }
  }
}
impl crate::native::client::game::instance_content::PublicContentOccultCrescent {
  /// Readable binding for `get_state_406c41801e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_state<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::instance_content::OccultCrescentState,
    crate::native::support::CallError
  > {
    unsafe { Self::get_state_406c41801e::<P>(context) }
  }
}
impl crate::native::client::game::instance_content::PublicContentOccultCrescent {
  /// Readable binding for `is_chain_target_3742f58bb3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_chain_target<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::Character
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_chain_target_3742f58bb3::<P>(context, arg0) }
  }
}
impl crate::native::client::game::InventoryContainer {
  /// Readable binding for `clear_8459a95d9e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::clear_8459a95d9e::<P>(receiver, context) }
  }
}
impl crate::native::client::game::InventoryContainer {
  /// Readable binding for `dtor_8e2fe0f74c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::game::InventoryContainer, crate::native::support::CallError> {
    unsafe { Self::dtor_8e2fe0f74c::<P>(receiver, context, arg0) }
  }
}
