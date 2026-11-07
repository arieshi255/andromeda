// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::event::QuestEventHandler {
  /// Readable binding for `is_todo_checked_2080b9957b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_todo_checked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::BattleChara,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_todo_checked_2080b9957b::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::event::RacingChocoboNameResolver {
  /// Readable binding for `ctor_fef865740e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::event::RacingChocoboNameResolver,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_fef865740e::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::RacingChocoboNameResolver {
  /// Readable binding for `resolve_065f21cf3e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn resolve<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::resolve_065f21cf3e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::event::RacingChocoboNameResolver {
  /// Readable binding for `set_callback_b2d72b0770`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_callback_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: Option<unsafe extern "win64" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> ()>,
    arg1: *mut core::ffi::c_void,
    arg2: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_callback_b2d72b0770::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::event::shop_event_handler_members::AgentProxy {
  /// Readable binding for `instance_956ab3c1ce`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_956ab3c1ce::<P>(context) }
  }
}
impl crate::native::client::game::event::ShopEventHandler {
  /// Readable binding for `execute_buy_a96201ed8b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn execute_buy<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::execute_buy_a96201ed8b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::EventItemManager {
  /// Readable binding for `get_treasure_hunt_rank_c6682f5d28`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_treasure_hunt_rank<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_treasure_hunt_rank_c6682f5d28::<P>(receiver, context) }
  }
}
impl crate::native::client::game::EventItemManager {
  /// Readable binding for `get_treasure_spot_sub_key_d889f26157`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_treasure_spot_sub_key<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_treasure_spot_sub_key_d889f26157::<P>(receiver, context) }
  }
}
impl crate::native::client::game::EventItemManager {
  /// Readable binding for `instance_0a1216534f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_0a1216534f::<P>(context) }
  }
}
impl crate::native::client::game::FashionCheckManager {
  /// Readable binding for `instance_fd961d35f2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::FashionCheckManager, crate::native::support::CallError>
  {
    unsafe { Self::instance_fd961d35f2::<P>(context) }
  }
}
impl crate::native::client::game::fate::FateContext {
  /// Readable binding for `try_get_position_and_radius_4964eed396`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn try_get_position_and_radius<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::interop::framework::Vector3,
    arg1: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::try_get_position_and_radius_4964eed396::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::fate::FateManager {
  /// Readable binding for `get_current_fate_id_a0359c0fca`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_fate_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_current_fate_id_a0359c0fca::<P>(receiver, context) }
  }
}
impl crate::native::client::game::fate::FateManager {
  /// Readable binding for `get_fate_by_id_905517fb78`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_fate_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<*mut crate::native::client::game::fate::FateContext, crate::native::support::CallError> {
    unsafe { Self::get_fate_by_id_905517fb78::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::fate::FateManager {
  /// Readable binding for `handle_fate_reward_packet_bb680b5bd1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_fate_reward_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::FateRewardPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_fate_reward_packet_bb680b5bd1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::fate::FateManager {
  /// Readable binding for `instance_ba66a65d05`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_ba66a65d05::<P>(context) }
  }
}
impl crate::native::client::game::fate::FateManager {
  /// Readable binding for `is_in_fate_radius_acca6572b2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_in_fate_radius<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_in_fate_radius_acca6572b2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::fate::FateManager {
  /// Readable binding for `is_synced_to_fate_952f874aa5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_synced_to_fate<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::fate::FateContext
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_synced_to_fate_952f874aa5::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::fate::FateManager {
  /// Readable binding for `level_sync_a97618dfd2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn level_sync<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::fate::FateContext, crate::native::support::CallError> {
    unsafe { Self::level_sync_a97618dfd2::<P>(receiver, context) }
  }
}
impl crate::native::client::game::fate::FateManager {
  /// Readable binding for `try_get_fate_position_69bc216ca5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn try_get_fate_position<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::try_get_fate_position_69bc216ca5::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::GameMain {
  /// Readable binding for `execute_command_313ffcc981`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn execute_command<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32,
    arg2: i32,
    arg3: i32,
    arg4: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::execute_command_313ffcc981::<P>(context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::game::GameMain {
  /// Readable binding for `execute_location_command_5f022b5cd1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn execute_location_command<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut crate::native::interop::framework::Vector3,
    arg2: i32,
    arg3: i32,
    arg4: i32,
    arg5: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::execute_location_command_5f022b5cd1::<P>(context, arg0, arg1, arg2, arg3, arg4, arg5) }
  }
}
impl crate::native::client::game::GameMain {
  /// Readable binding for `instance_3c8ff48a9d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_3c8ff48a9d::<P>(context) }
  }
}
impl crate::native::client::game::GameMain {
  /// Readable binding for `is_in_g_pose_6780a25d69`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_in_g_pose<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_in_g_pose_6780a25d69::<P>(context) }
  }
}
impl crate::native::client::game::GameMain {
  /// Readable binding for `is_in_idle_cam_e62a6e8b09`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_in_idle_cam<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_in_idle_cam_e62a6e8b09::<P>(context) }
  }
}
impl crate::native::client::game::GameMain {
  /// Readable binding for `is_in_instance_area_e03dd97d54`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_in_instance_area<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_in_instance_area_e03dd97d54::<P>(receiver, context) }
  }
}
impl crate::native::client::game::GameMain {
  /// Readable binding for `is_in_pv_p_area_7cecc6520a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_in_pv_p_area<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_in_pv_p_area_7cecc6520a::<P>(context) }
  }
}
impl crate::native::client::game::GameMain {
  /// Readable binding for `is_in_pv_p_instance_85e22d844c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_in_pv_p_instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_in_pv_p_instance_85e22d844c::<P>(context) }
  }
}
impl crate::native::client::game::gauge::JobGauge {
  /// Readable binding for `dtor_8fac6c78e6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::game::gauge::JobGauge, crate::native::support::CallError> {
    unsafe { Self::dtor_8fac6c78e6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::GcArmyManager {
  /// Readable binding for `get_member_c18cdf8196`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_member<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::client::game::GcArmyMember, crate::native::support::CallError> {
    unsafe { Self::get_member_c18cdf8196::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::GcArmyManager {
  /// Readable binding for `get_member_count_b6b9a62f5f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_member_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_member_count_b6b9a62f5f::<P>(receiver, context) }
  }
}
impl crate::native::client::game::GcArmyManager {
  /// Readable binding for `instance_743919ccd2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_743919ccd2::<P>(context) }
  }
}
impl crate::native::client::game::gold_saucer::GoldSaucerManager {
  /// Readable binding for `instance_0935874952`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_0935874952::<P>(context) }
  }
}
