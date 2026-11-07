// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::wks::WKSModuleBase {
  /// Readable binding for `dtor_0c097fcefc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::game::wks::WKSModuleBase, crate::native::support::CallError> {
    unsafe { Self::dtor_0c097fcefc::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::wks::WKSModuleBase {
  /// Readable binding for `process_packet_f17b351d79`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::process_packet_f17b351d79::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::wks::WKSModuleBase {
  /// Readable binding for `set_int_data_c45a53a525`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_int_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32,
    arg2: i32,
    arg3: i32,
    arg4: i32,
    arg5: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_int_data_c45a53a525::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5) }
  }
}
impl crate::native::client::game::wks::WKSResearchModule {
  /// Readable binding for `get_current_analysis_b6f67612a0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_analysis<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_current_analysis_b6f67612a0::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::wks::WKSResearchModule {
  /// Readable binding for `get_max_analysis_838636bd39`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_max_analysis<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_max_analysis_838636bd39::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::wks::WKSResearchModule {
  /// Readable binding for `get_needed_analysis_0c89be9071`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_needed_analysis<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_needed_analysis_0c89be9071::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::wks::WKSResearchModule {
  /// Readable binding for `is_type_available_84dd4fcdbd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_type_available<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_type_available_84dd4fcdbd::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::WeatherManager {
  /// Readable binding for `get_current_weather_ee86c8b014`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_weather<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_current_weather_ee86c8b014::<P>(receiver, context) }
  }
}
impl crate::native::client::game::WeatherManager {
  /// Readable binding for `get_individual_weather_a79c5c4a2a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_individual_weather<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_individual_weather_a79c5c4a2a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::WeatherManager {
  /// Readable binding for `get_weather_for_daytime_a34c57f47c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_weather_for_daytime<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_weather_for_daytime_a34c57f47c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::WeatherManager {
  /// Readable binding for `get_weather_for_hour_44ea9f5b56`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_weather_for_hour<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_weather_for_hour_44ea9f5b56::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::WeatherManager {
  /// Readable binding for `has_individual_weather_14ae1429e3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_individual_weather<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_individual_weather_14ae1429e3::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::WeatherManager {
  /// Readable binding for `instance_0094475eb3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_0094475eb3::<P>(context) }
  }
}
impl crate::native::client::game::weather_manager_members::WeatherInterface {
  /// Readable binding for `dtor_7f12456a2f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::game::weather_manager_members::WeatherInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_7f12456a2f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::weather_manager_members::WeatherInterface {
  /// Readable binding for `get_current_weather_id_130f6f2862`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_weather_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_current_weather_id_130f6f2862::<P>(receiver, context) }
  }
}
impl crate::native::client::game::weather_manager_members::WeatherInterface {
  /// Readable binding for `get_daytime_fade_length_225284de26`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_daytime_fade_length<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_daytime_fade_length_225284de26::<P>(receiver, context) }
  }
}
impl crate::native::client::game::weather_manager_members::WeatherInterface {
  /// Readable binding for `get_is_current_weather_forced_6962f3157a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_is_current_weather_forced<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_is_current_weather_forced_6962f3157a::<P>(receiver, context) }
  }
}
impl crate::native::client::game::weather_manager_members::WeatherInterface {
  /// Readable binding for `get_is_next_weather_forced_0f8fa66a32`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_is_next_weather_forced<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_is_next_weather_forced_0f8fa66a32::<P>(receiver, context) }
  }
}
impl crate::native::client::game::weather_manager_members::WeatherInterface {
  /// Readable binding for `get_next_weather_id_0b715d7d03`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_next_weather_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_next_weather_id_0b715d7d03::<P>(receiver, context) }
  }
}
impl crate::native::client::game::weather_manager_members::WeatherInterface {
  /// Readable binding for `is_active_0d16e11102`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_active<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_active_0d16e11102::<P>(receiver, context) }
  }
}
impl crate::native::client::game::weather_manager_members::WeatherInterface {
  /// Readable binding for `set_next_weather_b1bd6cc72b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_next_weather<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: f32,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_next_weather_b1bd6cc72b::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::weather_manager_members::WeatherInterface {
  /// Readable binding for `update_2b23e75733`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::update_2b23e75733::<P>(receiver, context) }
  }
}
impl crate::native::client::game::XBMManager {
  /// Readable binding for `handle_pet_list_packet_4f6c3519fe`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_pet_list_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: isize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_pet_list_packet_4f6c3519fe::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::XBMManager {
  /// Readable binding for `instance_a046018ddd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_a046018ddd::<P>(context) }
  }
}
impl crate::native::client::game::XBMManager {
  /// Readable binding for `is_pet_unlocked_8f7b12f21c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_pet_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_pet_unlocked_8f7b12f21c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::XBMManager {
  /// Readable binding for `set_pet_unlocked_1b7be7df1b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_pet_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_pet_unlocked_1b7be7df1b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ZoneSharedGroupManager {
  /// Readable binding for `refresh_05549d8d18`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn refresh<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::refresh_05549d8d18::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::AllocatorManager {
  /// Readable binding for `cleanup_b1ed0dd0db`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn cleanup<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::cleanup_b1ed0dd0db::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::AllocatorManager {
  /// Readable binding for `dtor_fb1f5cc2a1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::graphics::AllocatorManager, crate::native::support::CallError>
  {
    unsafe { Self::dtor_fb1f5cc2a1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::AllocatorManager {
  /// Readable binding for `initialize_1905aab17b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::initialize_1905aab17b::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::AllocatorManager {
  /// Readable binding for `instance_cd6226dfe0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_cd6226dfe0::<P>(context) }
  }
}
impl crate::native::client::graphics::animation::AnimationController {
  /// Readable binding for `apply_intro_check_684fa120ab`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn apply_intro_check<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::apply_intro_check_684fa120ab::<P>(receiver, context) }
  }
}
