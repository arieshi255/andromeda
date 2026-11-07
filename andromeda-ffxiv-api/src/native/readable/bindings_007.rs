// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `update_timelines_by_bitmask_a3fd457ab0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_timelines_by_bitmask<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject,
    arg1: u32,
    arg2: u32,
    arg3: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_timelines_by_bitmask_a3fd457ab0::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::game::event::EventHandlerSelector {
  /// Readable binding for `instance_0cddee80ba`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_0cddee80ba::<P>(context) }
  }
}
impl crate::native::client::game::event::EventSceneModuleTaskManager {
  /// Readable binding for `add_group_pose_task_a1943b5c9d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_group_pose_task<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::event::EventSceneTaskInterface
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::add_group_pose_task_a1943b5c9d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventSceneModuleTaskManager {
  /// Readable binding for `add_task_b5a7cbc0aa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_task<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::event::EventSceneTaskInterface
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::add_task_b5a7cbc0aa::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::FishingEventHandler {
  /// Readable binding for `play_animation_5ec0c11af0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn play_animation<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::Character,
    arg1: u16,
    arg2: u64
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::play_animation_5ec0c11af0::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::event::FormatStringCallbackInterface {
  /// Readable binding for `dtor_28e5133343`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::game::event::FormatStringCallbackInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_28e5133343::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::FormatStringCallbackInterface {
  /// Readable binding for `handle_callback_0e8b8d9a7c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_callback<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: *mut crate::native::client::system::string::Utf8String,
    arg2: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_callback_0e8b8d9a7c::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::event::GatheringEventHandler {
  /// Readable binding for `setup_e57ed33d5b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut core::ffi::c_void,
    arg2: *mut crate::native::client::game::object::GatheringPointObject
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_e57ed33d5b::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `begin_agent_game_520fe61583`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn begin_agent_game<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::begin_agent_game_520fe61583::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `clear_event_scene_tasks_b9ffa26db6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear_event_scene_tasks<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::clear_event_scene_tasks_b9ffa26db6::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `close_game_ui_14b976f5c5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn close_game_ui<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::close_game_ui_14b976f5c5::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `create_e9d897577e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<
    *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
    crate::native::support::CallError
  > {
    unsafe { Self::create_e9d897577e::<P>(context, arg0) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `ctor_0669650be9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<
    *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_0669650be9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `finalize_game_d8b81c61b4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn finalize_game<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::finalize_game_d8b81c61b4::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `finalizer_42eed877e8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn finalizer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::finalizer_42eed877e8::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `get_or_create_director_todo_96d24e94b4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_or_create_director_todo<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::client::game::event::DirectorTodo, crate::native::support::CallError>
  {
    unsafe { Self::get_or_create_director_todo_96d24e94b4::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `on_excel_sheet_loaded_af538eaf16`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_excel_sheet_loaded<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: *mut *mut *mut core::ffi::c_void,
    arg2: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_excel_sheet_loaded_af538eaf16::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `open_game_ui_725117c5fa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_game_ui<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_game_ui_725117c5fa::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `pause_timer_f9fbe61486`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn pause_timer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::pause_timer_f9fbe61486::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `prepare_next_round_7b9fcaaaf7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn prepare_next_round<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::prepare_next_round_7b9fcaaaf7::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `reset_agent_and_shared_timelines_dd358180bb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_agent_and_shared_timelines<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_agent_and_shared_timelines_dd358180bb::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `reset_agent_states_except_2737afe781`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_agent_states_except<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_agent_states_except_2737afe781::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `send_agent_phase_message_56c903f59c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn send_agent_phase_message<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32,
    arg2: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::send_agent_phase_message_56c903f59c::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `send_agent_result_update_21eeec6e22`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn send_agent_result_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::send_agent_result_update_21eeec6e22::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `send_machine_action_a049b4c4a6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn send_machine_action<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::send_machine_action_a049b4c4a6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `set_progress_6c93ebc24c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_progress_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_progress_6c93ebc24c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `show_balloon_message_afefdd4067`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn show_balloon_message<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::show_balloon_message_afefdd4067::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `show_round_result_e5c361a80f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn show_round_result<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::show_round_result_e5c361a80f::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `start_game_ea8a901177`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn start_game<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::start_game_ea8a901177::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// Readable binding for `update_agent_and_director_todo_1f78d55235`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_agent_and_director_todo<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32,
    arg2: i32,
    arg3: i32,
    arg4: i32,
    arg5: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe {
      Self::update_agent_and_director_todo_1f78d55235::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5)
    }
  }
}
impl crate::native::client::game::event::ListenItemCallbackInterface {
  /// Readable binding for `dtor_2044d0d422`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::game::event::ListenItemCallbackInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_2044d0d422::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::QuestEventHandler {
  /// Readable binding for `get_todo_args_55ce4bd6b2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_todo_args<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::BattleChara,
    arg1: u8,
    arg2: *mut u32,
    arg3: *mut u32,
    arg4: *mut u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_todo_args_55ce4bd6b2::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
