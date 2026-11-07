// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::group::group_manager_members::Group {
  /// Readable binding for `get_alliance_member_by_group_and_index_330faadbd8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_alliance_member_by_group_and_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32
  ) -> core::result::Result<*mut crate::native::client::game::group::PartyMember, crate::native::support::CallError> {
    unsafe { Self::get_alliance_member_by_group_and_index_330faadbd8::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::group::group_manager_members::Group {
  /// Readable binding for `get_alliance_member_by_index_e82dbf6fc9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_alliance_member_by_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<*mut crate::native::client::game::group::PartyMember, crate::native::support::CallError> {
    unsafe { Self::get_alliance_member_by_index_e82dbf6fc9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::group::group_manager_members::Group {
  /// Readable binding for `get_party_member_by_content_id_50dc4cd91e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_party_member_by_content_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<*mut crate::native::client::game::group::PartyMember, crate::native::support::CallError> {
    unsafe { Self::get_party_member_by_content_id_50dc4cd91e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::group::group_manager_members::Group {
  /// Readable binding for `get_party_member_by_entity_id_7fc66f407d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_party_member_by_entity_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::client::game::group::PartyMember, crate::native::support::CallError> {
    unsafe { Self::get_party_member_by_entity_id_7fc66f407d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::group::group_manager_members::Group {
  /// Readable binding for `get_party_member_by_index_d5360875ab`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_party_member_by_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<*mut crate::native::client::game::group::PartyMember, crate::native::support::CallError> {
    unsafe { Self::get_party_member_by_index_d5360875ab::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::group::group_manager_members::Group {
  /// Readable binding for `is_character_in_party_by_name_2ada00a444`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_character_in_party_by_name<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_character_in_party_by_name_2ada00a444::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::group::group_manager_members::Group {
  /// Readable binding for `is_entity_id_in_alliance_80a1a85d3f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_entity_id_in_alliance<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_entity_id_in_alliance_80a1a85d3f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::group::group_manager_members::Group {
  /// Readable binding for `is_entity_id_in_party_66e5883a48`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_entity_id_in_party<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_entity_id_in_party_66e5883a48::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::group::group_manager_members::Group {
  /// Readable binding for `is_entity_id_party_leader_34c092366b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_entity_id_party_leader<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_entity_id_party_leader_34c092366b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::HWDManager {
  /// Readable binding for `instance_f34329bcd7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_f34329bcd7::<P>(context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `get_airship_survey_duration_971f8c4e92`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_airship_survey_duration<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: i16
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_airship_survey_duration_971f8c4e92::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `get_airship_voyage_time_and_distance_4cf1fdff9f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_airship_voyage_time_and_distance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8,
    arg2: i16,
    arg3: *mut u32,
    arg4: *mut u32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_airship_voyage_time_and_distance_4cf1fdff9f::<P>(context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `get_current_division_b73464920d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_division<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_current_division_b73464920d::<P>(receiver, context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `get_current_plot_4386ab7677`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_plot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i8, crate::native::support::CallError> {
    unsafe { Self::get_current_plot_4386ab7677::<P>(receiver, context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `get_current_room_c638d04083`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_room<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i16, crate::native::support::CallError> {
    unsafe { Self::get_current_room_c638d04083::<P>(receiver, context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `get_current_ward_779eaa2985`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_ward<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i8, crate::native::support::CallError> {
    unsafe { Self::get_current_ward_779eaa2985::<P>(receiver, context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `get_furniture_manager_d003eba9d1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_furniture_manager<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::HousingFurnitureManager, crate::native::support::CallError>
  {
    unsafe { Self::get_furniture_manager_d003eba9d1::<P>(receiver, context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `get_inverted_brightness_b3e56254b6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_inverted_brightness<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_inverted_brightness_b3e56254b6::<P>(receiver, context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `get_original_house_territory_type_id_15b1cebd3f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_original_house_territory_type_id<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_original_house_territory_type_id_15b1cebd3f::<P>(context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `get_submarine_survey_duration_a9c3567c01`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_submarine_survey_duration<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: i16
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_submarine_survey_duration_a9c3567c01::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `get_submarine_voyage_distance_cf24715106`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_submarine_voyage_distance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_submarine_voyage_distance_cf24715106::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `get_submarine_voyage_time_2c54687781`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_submarine_voyage_time<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8,
    arg2: i16
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_submarine_voyage_time_2c54687781::<P>(context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `has_house_permissions_35bd93e2d0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_house_permissions<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_house_permissions_35bd93e2d0::<P>(receiver, context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `instance_c3af06a5ea`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_c3af06a5ea::<P>(context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `is_in_workshop_b97cfac2df`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_in_workshop<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_in_workshop_b97cfac2df::<P>(receiver, context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `is_inside_7aa0d7d4cb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_inside<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_inside_7aa0d7d4cb::<P>(receiver, context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `is_outside_1de08e0c3a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_outside<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_outside_1de08e0c3a::<P>(receiver, context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `is_submarine_exploration_explored_f357687e46`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_submarine_exploration_explored<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_submarine_exploration_explored_f357687e46::<P>(context, arg0) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `is_submarine_exploration_unlocked_807b6ce258`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_submarine_exploration_unlocked<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_submarine_exploration_unlocked_807b6ce258::<P>(context, arg0) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `move_to_entry_6ed15d5019`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn move_to_entry<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::move_to_entry_6ed15d5019::<P>(receiver, context) }
  }
}
impl crate::native::client::game::HousingManager {
  /// Readable binding for `request_ward_info_dd41dac889`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_ward_info<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_ward_info_dd41dac889::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::game::HousingTemporaryObject {
  /// Readable binding for `set_data_32eab424a1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u16,
    arg2: u8,
    arg3: u8,
    arg4: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_data_32eab424a1::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
