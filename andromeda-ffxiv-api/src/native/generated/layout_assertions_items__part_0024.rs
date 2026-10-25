use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::GameWindow>() == 104);
  assert!(align_of::<crate::native::client::system::framework::GameWindow>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::GameWindow, argument_count) == 0);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::GameWindow, arguments) == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::GameWindow, frame_delta_time) == 16);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::GameWindow, window_handle) == 24);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::GameWindow, window_width) == 32);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::GameWindow, window_height) == 36);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::GameWindow, last_window_pos_x) == 40);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::GameWindow, last_window_pos_y) == 44);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::GameWindow, borderless) == 49);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::GameWindow, min_width) == 88);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::GameWindow, min_height) == 92);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::JobListArgArrayAndIndex>() == 168);
  assert!(align_of::<crate::native::client::system::framework::JobListArgArrayAndIndex>() == 8);
  assert!(crate::native::client::system::framework::JobListArgArrayAndIndex::JOB_LIST_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::system::framework::JobListArgArrayAndIndex::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::system::framework::JobListArgArrayAndIndex::TASK_OFFSET == 56);
  assert!(crate::native::client::system::framework::JobListArgArrayAndIndex::ARGS_OFFSET == 112);
  assert!(crate::native::client::system::framework::JobListArgArrayAndIndex::CLAIM_LIMIT_OFFSET == 120);
  assert!(crate::native::client::system::framework::JobListArgArrayAndIndex::CLAIMED_TASKS_OFFSET == 124);
  assert!(crate::native::client::system::framework::JobListArgArrayAndIndex::FUNCTION_OFFSET == 128);
  assert!(crate::native::client::system::framework::JobListArgArrayAndIndex::OBJECT_OFFSET == 136);
  assert!(crate::native::client::system::framework::JobListArgArrayAndIndex::THUNK_OFFSET == 144);
  assert!(crate::native::client::system::framework::JobListArgArrayAndIndex::NEXT_INDEX_OFFSET == 160);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::JobListInterface>() == 56);
  assert!(align_of::<crate::native::client::system::framework::JobListInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::JobListInterface,
      virtual_table
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::system::framework::JobListInterface, task_count) == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::JobListInterface,
      pending_tasks
    ) == 12
  );
  assert!(core::mem::offset_of!(crate::native::client::system::framework::JobListInterface, done_event) == 16);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::JobListInterface,
      completion_function
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::JobListInterface,
      completion_object
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::JobListNoArg>() == 152);
  assert!(align_of::<crate::native::client::system::framework::JobListNoArg>() == 8);
  assert!(crate::native::client::system::framework::JobListNoArg::JOB_LIST_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::system::framework::JobListNoArg::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::system::framework::JobListNoArg::TASK_OFFSET == 56);
  assert!(crate::native::client::system::framework::JobListNoArg::CLAIM_LIMIT_OFFSET == 112);
  assert!(crate::native::client::system::framework::JobListNoArg::CLAIMED_TASKS_OFFSET == 116);
  assert!(crate::native::client::system::framework::JobListNoArg::FUNCTION_OFFSET == 120);
  assert!(crate::native::client::system::framework::JobListNoArg::OBJECT_OFFSET == 128);
  assert!(crate::native::client::system::framework::JobListNoArg::THUNK_OFFSET == 136);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::JobQueue>() == 19504);
  assert!(align_of::<crate::native::client::system::framework::JobQueue>() == 4);
  assert!(crate::native::client::system::framework::JobQueue::WRITE_INDEX_OFFSET == 0);
  assert!(crate::native::client::system::framework::JobQueue::READ_INDEX_OFFSET == 4);
  assert!(crate::native::client::system::framework::JobQueue::LOCK_OFFSET == 8);
  assert!(crate::native::client::system::framework::JobQueue::_ENTRIES_OFFSET == 48);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::Task>() == 56);
  assert!(align_of::<crate::native::client::system::framework::Task>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::Task, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::Task, runner) == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::Task, framework) == 16);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::Task, func) == 24);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::Task, name) == 32);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::Task, previous) == 40);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::Task, next) == 48);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::TaskManagerOsDataBytes>() == 76);
  assert!(align_of::<crate::native::client::system::framework::TaskManagerOsDataBytes>() == 1);
  assert!(crate::native::client::system::framework::TaskManagerOsDataBytes::HANDLE_OFFSET == 64);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::system::framework::environment_manager_members::EnvironmentManagerVirtualTable>() ==
      16
  );
  assert!(
    align_of::<crate::native::client::system::framework::environment_manager_members::EnvironmentManagerVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::environment_manager_members::EnvironmentManagerVirtualTable,
      execute
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::environment_manager_members::ModeUpdateOp>() == 12);
  assert!(align_of::<crate::native::client::system::framework::environment_manager_members::ModeUpdateOp>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::environment_manager_members::ModeUpdateOp,
      type_
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::environment_manager_members::ModeUpdateOp,
      param1
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::environment_manager_members::ModeUpdateOp,
      param2
    ) == 6
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::environment_manager_members::ModeUpdateOp,
      param3
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::framework_members::ExVersionString>() == 32);
  assert!(align_of::<crate::native::client::system::framework::framework_members::ExVersionString>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::framework_members::ExVersionString,
      _version
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::framework_members::FrameworkVirtualTable>() == 40);
  assert!(align_of::<crate::native::client::system::framework::framework_members::FrameworkVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::framework_members::FrameworkVirtualTable,
      setup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::framework_members::FrameworkVirtualTable,
      destroy
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::framework_members::FrameworkVirtualTable,
      free
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::framework_members::FrameworkVirtualTable,
      tick
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::job_list_arg_array_and_index_members::JobListArgArrayAndIndexVirtualTable>() == 40);
  assert!(align_of::<crate::native::client::system::framework::job_list_arg_array_and_index_members::JobListArgArrayAndIndexVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::job_list_arg_array_and_index_members::JobListArgArrayAndIndexVirtualTable, get_job) == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::job_list_arg_array_and_index_members::JobListArgArrayAndIndexVirtualTable, prepare) == 16);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::job_list_arg_array_and_index_members::JobListArgArrayAndIndexVirtualTable, wait) == 24);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::job_list_arg_array_and_index_members::JobListArgArrayAndIndexVirtualTable, get_task_count) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::job_list_interface_members::JobDescriptor>() == 32);
  assert!(align_of::<crate::native::client::system::framework::job_list_interface_members::JobDescriptor>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::job_list_interface_members::JobDescriptor,
      invoker
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::job_list_interface_members::JobDescriptor,
      object
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::job_list_interface_members::JobDescriptor,
      function
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::job_list_interface_members::JobDescriptor,
      object_offset
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::system::framework::job_list_interface_members::JobListInterfaceVirtualTable>() ==
      40
  );
  assert!(
    align_of::<crate::native::client::system::framework::job_list_interface_members::JobListInterfaceVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::job_list_interface_members::JobListInterfaceVirtualTable,
      get_job
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::job_list_interface_members::JobListInterfaceVirtualTable,
      prepare
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::job_list_interface_members::JobListInterfaceVirtualTable,
      wait
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::job_list_interface_members::JobListInterfaceVirtualTable,
      get_task_count
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::system::framework::job_list_no_arg_members::JobListNoArgVirtualTable>() == 40
  );
  assert!(
    align_of::<crate::native::client::system::framework::job_list_no_arg_members::JobListNoArgVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::job_list_no_arg_members::JobListNoArgVirtualTable,
      get_job
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::job_list_no_arg_members::JobListNoArgVirtualTable,
      prepare
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::job_list_no_arg_members::JobListNoArgVirtualTable,
      wait
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::job_list_no_arg_members::JobListNoArgVirtualTable,
      get_task_count
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::job_queue_members::JobQueueListData>() == 152);
  assert!(align_of::<crate::native::client::system::framework::job_queue_members::JobQueueListData>() == 8);
  assert!(crate::native::client::system::framework::job_queue_members::JobQueueListData::TASK_OFFSET == 0);
  assert!(crate::native::client::system::framework::job_queue_members::JobQueueListData::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::system::framework::job_queue_members::JobQueueListData::JOB_OFFSET == 56);
  assert!(crate::native::client::system::framework::job_queue_members::JobQueueListData::DIRECT_FUNCTION_OFFSET == 88);
  assert!(crate::native::client::system::framework::job_queue_members::JobQueueListData::DIRECT_OBJECT_OFFSET == 96);
  assert!(
    crate::native::client::system::framework::job_queue_members::JobQueueListData::CONTEXT_OVERRIDE_OFFSET == 128
  );
  assert!(
    crate::native::client::system::framework::job_queue_members::JobQueueListData::COMPLETION_EVENT_OFFSET == 136
  );
  assert!(
    crate::native::client::system::framework::job_queue_members::JobQueueListData::USE_CONTEXT_OVERRIDE_OFFSET == 144
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::job_queue_members::job_queue_list_data_members::JobQueueListDataVirtualTable>() == 16);
  assert!(align_of::<crate::native::client::system::framework::job_queue_members::job_queue_list_data_members::JobQueueListDataVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::job_queue_members::job_queue_list_data_members::JobQueueListDataVirtualTable, execute) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::task_manager_members::JobPoolBytes>() == 76);
  assert!(align_of::<crate::native::client::system::framework::task_manager_members::JobPoolBytes>() == 1);
  assert!(crate::native::client::system::framework::task_manager_members::JobPoolBytes::INITIALIZED_OFFSET == 0);
  assert!(crate::native::client::system::framework::task_manager_members::JobPoolBytes::THREADS_OFFSET == 8);
  assert!(crate::native::client::system::framework::task_manager_members::JobPoolBytes::THREAD_COUNT_OFFSET == 16);
  assert!(crate::native::client::system::framework::task_manager_members::JobPoolBytes::UNK38_OFFSET == 56);
  assert!(crate::native::client::system::framework::task_manager_members::JobPoolBytes::HANDLE_OFFSET == 64);
  assert!(crate::native::client::system::framework::task_manager_members::JobPoolBytes::UNK48_OFFSET == 72);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::task_manager_members::RootTask>() == 120);
  assert!(align_of::<crate::native::client::system::framework::task_manager_members::RootTask>() == 8);
  assert!(crate::native::client::system::framework::task_manager_members::RootTask::TASK_OFFSET == 0);
  assert!(crate::native::client::system::framework::task_manager_members::RootTask::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::system::framework::task_manager_members::RootTask::UNK_TASK_OFFSET == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::system::framework::task_manager_members::job_pool_members::InnerThread>() == 72
  );
  assert!(
    align_of::<crate::native::client::system::framework::task_manager_members::job_pool_members::InnerThread>() == 8
  );
  assert!(
    crate::native::client::system::framework::task_manager_members::job_pool_members::InnerThread::THREAD_OFFSET == 0
  );
  assert!(
    crate::native::client::system::framework::task_manager_members::job_pool_members::InnerThread::VIRTUAL_TABLE_OFFSET ==
      0
  );
  assert!(
    crate::native::client::system::framework::task_manager_members::job_pool_members::InnerThread::POOL_OFFSET == 40
  );
  assert!(
    crate::native::client::system::framework::task_manager_members::job_pool_members::InnerThread::INDEX_OFFSET == 48
  );
  assert!(
    crate::native::client::system::framework::task_manager_members::job_pool_members::InnerThread::UNK34_OFFSET == 52
  );
  assert!(
    crate::native::client::system::framework::task_manager_members::job_pool_members::InnerThread::UNK35_OFFSET == 53
  );
  assert!(
    crate::native::client::system::framework::task_manager_members::job_pool_members::InnerThread::PENDING_WAKES_OFFSET ==
      56
  );
  assert!(
    crate::native::client::system::framework::task_manager_members::job_pool_members::InnerThread::EVENT_HANDLE2_OFFSET ==
      64
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::task_manager_members::job_pool_members::inner_thread_members::InnerThreadVirtualTable>() == 48);
  assert!(align_of::<crate::native::client::system::framework::task_manager_members::job_pool_members::inner_thread_members::InnerThreadVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::task_manager_members::job_pool_members::inner_thread_members::InnerThreadVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::task_manager_members::job_pool_members::inner_thread_members::InnerThreadVirtualTable, request_stop) == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::framework::task_manager_members::job_pool_members::inner_thread_members::InnerThreadVirtualTable, run) == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::system::framework::task_manager_members::root_task_members::RootTaskVirtualTable>(
    ) == 16
  );
  assert!(
    align_of::<crate::native::client::system::framework::task_manager_members::root_task_members::RootTaskVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::task_manager_members::root_task_members::RootTaskVirtualTable,
      execute
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::framework::task_members::TaskVirtualTable>() == 16);
  assert!(align_of::<crate::native::client::system::framework::task_members::TaskVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::framework::task_members::TaskVirtualTable,
      execute
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::ClipBoard>() == 224);
  assert!(align_of::<crate::native::client::system::input::ClipBoard>() == 8);
  assert!(crate::native::client::system::input::ClipBoard::CLIP_BOARD_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::system::input::ClipBoard::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::system::input::ClipBoard::SYSTEM_CLIPBOARD_TEXT_OFFSET == 8);
  assert!(crate::native::client::system::input::ClipBoard::COPY_STAGING_TEXT_OFFSET == 112);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::ClipBoardInterface>() == 8);
  assert!(align_of::<crate::native::client::system::input::ClipBoardInterface>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::input::ClipBoardInterface, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::Cursor>() == 888);
  assert!(align_of::<crate::native::client::system::input::Cursor>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::input::Cursor, use_software_cursor) == 9);
  assert!(core::mem::offset_of!(crate::native::client::system::input::Cursor, software_cursor_scale) == 10);
  assert!(core::mem::offset_of!(crate::native::client::system::input::Cursor, is_cursor_visible) == 11);
  assert!(core::mem::offset_of!(crate::native::client::system::input::Cursor, mouse_not_cpatured) == 12);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::Cursor,
      is_cursor_outside_view_port
    ) == 13
  );
  assert!(core::mem::offset_of!(crate::native::client::system::input::Cursor, active_cursor_type) == 16);
  assert!(core::mem::offset_of!(crate::native::client::system::input::Cursor, _cursor_handles) == 432);
  assert!(core::mem::offset_of!(crate::native::client::system::input::Cursor, _cursor_names) == 568);
  assert!(core::mem::offset_of!(crate::native::client::system::input::Cursor, hardware_cursor_size) == 704);
  assert!(core::mem::offset_of!(crate::native::client::system::input::Cursor, software_cursor_texture) == 712);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::Cursor,
      show_software_cursor_trajectory
    ) == 872
  );
  assert!(core::mem::offset_of!(crate::native::client::system::input::Cursor, use_os_hardware_cursor) == 880);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::CursorInputData>() == 48);
  assert!(align_of::<crate::native::client::system::input::CursorInputData>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::system::input::CursorInputData, position_x) == 0);
  assert!(core::mem::offset_of!(crate::native::client::system::input::CursorInputData, position_y) == 4);
  assert!(core::mem::offset_of!(crate::native::client::system::input::CursorInputData, mouse_wheel) == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::CursorInputData,
      mouse_button_held_flags
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::CursorInputData,
      mouse_button_pressed_flags
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::CursorInputData,
      mouse_button_released_flags
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::CursorInputData,
      mouse_button_held_throttled_flags
    ) == 24
  );
  assert!(core::mem::offset_of!(crate::native::client::system::input::CursorInputData, delta_x) == 32);
  assert!(core::mem::offset_of!(crate::native::client::system::input::CursorInputData, delta_y) == 36);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::CursorInputData,
      is_game_window_focused
    ) == 44
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::GamepadInputData>() == 588);
  assert!(align_of::<crate::native::client::system::input::GamepadInputData>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, left_stick_x) == 0);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, left_stick_y) == 4);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, right_stick_x) == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, right_stick_y) == 12);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, buttons) == 16);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, buttons_pressed) == 20);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, buttons_released) == 24);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, buttons_repeat) == 32);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, square) == 36);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, cross) == 40);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, circle) == 44);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, triangle) == 48);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, l1) == 52);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, r1) == 56);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, l2) == 60);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, r2) == 64);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, start) == 72);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, l3) == 76);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, r3) == 80);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, ps_button) == 84);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, select) == 88);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, mute_button) == 92);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, left_stick_left) == 164);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, left_stick_right) == 168);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, left_stick_up) == 196);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, left_stick_down) == 200);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, right_stick_left) == 228);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::GamepadInputData,
      right_stick_right
    ) == 232
  );
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, right_stick_up) == 324);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, right_stick_down) == 328);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, d_pad_left) == 388);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, d_pad_right) == 392);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, d_pad_up) == 396);
  assert!(core::mem::offset_of!(crate::native::client::system::input::GamepadInputData, d_pad_down) == 400);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::InputData>() == 2512);
  assert!(align_of::<crate::native::client::system::input::InputData>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::input::InputData, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::system::input::InputData, gamepad_inputs) == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::input::InputData, gamepad_inputs2) == 596);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::InputData,
      ui_filtered_cursor_inputs
    ) == 1184
  );
  assert!(core::mem::offset_of!(crate::native::client::system::input::InputData, cursor_inputs) == 1232);
  assert!(core::mem::offset_of!(crate::native::client::system::input::InputData, keyboard_inputs) == 1280);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::InputData,
      current_gamepad_modifier
    ) == 2452
  );
  assert!(core::mem::offset_of!(crate::native::client::system::input::InputData, current_key_modifier) == 2453);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::InputData,
      current_mouse_drag_buttons
    ) == 2476
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::InputData,
      gamepad_inputs2_buttons_changed
    ) == 2478
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::InputData,
      cursor_positions_changed
    ) == 2479
  );
  assert!(core::mem::offset_of!(crate::native::client::system::input::InputData, keyboard_inputs_changed) == 2480);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::InputData,
      ui_filtered_cursor_inputs_buttons_changed
    ) == 2481
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::InputData,
      gamepad_inputs_buttons_changed
    ) == 2482
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::InputData,
      current_gamepad_inputs_filter
    ) == 2483
  );
  assert!(core::mem::offset_of!(crate::native::client::system::input::InputData, num_keybinds) == 2484);
  assert!(core::mem::offset_of!(crate::native::client::system::input::InputData, keybinds) == 2488);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::InputData,
      input_code_modified_callback
    ) == 2504
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::InputDevice>() == 8);
  assert!(align_of::<crate::native::client::system::input::InputDevice>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::InputDeviceManager>() == 56);
  assert!(align_of::<crate::native::client::system::input::InputDeviceManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::input::InputDeviceManager, pad_device) == 0);
  assert!(core::mem::offset_of!(crate::native::client::system::input::InputDeviceManager, mouse_device) == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::InputDeviceManager,
      keyboard_device
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::InputDeviceManager,
      vibration_control
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::KeySetting>() == 2);
  assert!(align_of::<crate::native::client::system::input::KeySetting>() == 1);
  assert!(crate::native::client::system::input::KeySetting::KEY_OFFSET == 0);
  assert!(crate::native::client::system::input::KeySetting::GAMEPAD_MODIFIER_OFFSET == 1);
  assert!(crate::native::client::system::input::KeySetting::KEY_MODIFIER_OFFSET == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::KeybindBytes>() == 11);
  assert!(align_of::<crate::native::client::system::input::KeybindBytes>() == 1);
  assert!(crate::native::client::system::input::KeybindBytes::_KEY_SETTINGS_OFFSET == 0);
  assert!(crate::native::client::system::input::KeybindBytes::_GAMEPAD_SETTINGS_OFFSET == 4);
  assert!(crate::native::client::system::input::KeybindBytes::UNK8_OFFSET == 8);
  assert!(crate::native::client::system::input::KeybindBytes::UNK_A_OFFSET == 10);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::KeyboardDevice>() == 64);
  assert!(align_of::<crate::native::client::system::input::KeyboardDevice>() == 8);
  assert!(crate::native::client::system::input::KeyboardDevice::KEYBOARD_DEVICE_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::system::input::KeyboardDevice::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::system::input::KeyboardDevice::REPEAT_COUNTER_OFFSET == 8);
  assert!(crate::native::client::system::input::KeyboardDevice::GAME_WINDOW_OFFSET == 40);
  assert!(crate::native::client::system::input::KeyboardDevice::IS_KEYBOARD_CONNECTED_OFFSET == 48);
  assert!(crate::native::client::system::input::KeyboardDevice::UNK_THREAD_OFFSET == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::KeyboardDeviceInterface>() == 8);
  assert!(align_of::<crate::native::client::system::input::KeyboardDeviceInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::KeyboardDeviceInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::KeyboardInputData>() == 1172);
  assert!(align_of::<crate::native::client::system::input::KeyboardInputData>() == 2);
  assert!(crate::native::client::system::input::KeyboardInputData::_KEY_STATE_OFFSET == 4);
  assert!(crate::native::client::system::input::KeyboardInputData::KEY_HELD_KEYCODE_OFFSET == 645);
  assert!(crate::native::client::system::input::KeyboardInputData::LAST_KEY_CHAR_KEY_CODE_OFFSET == 648);
  assert!(crate::native::client::system::input::KeyboardInputData::LAST_KEY_CHAR_OFFSET == 656);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::MouseDevice>() == 72);
  assert!(align_of::<crate::native::client::system::input::MouseDevice>() == 8);
  assert!(crate::native::client::system::input::MouseDevice::MOUSE_DEVICE_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::system::input::MouseDevice::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::system::input::MouseDevice::REPEAT_COUNTER_OFFSET == 8);
  assert!(crate::native::client::system::input::MouseDevice::DIRECT_INPUT_DEVICE_OFFSET == 48);
  assert!(crate::native::client::system::input::MouseDevice::IS_ACQUIRED_OFFSET == 56);
  assert!(crate::native::client::system::input::MouseDevice::GAME_WINDOW_OFFSET == 64);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::MouseDeviceInterface>() == 8);
  assert!(align_of::<crate::native::client::system::input::MouseDeviceInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::MouseDeviceInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::PadDevice>() == 20360);
  assert!(align_of::<crate::native::client::system::input::PadDevice>() == 8);
  assert!(crate::native::client::system::input::PadDevice::PAD_DEVICE_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::system::input::PadDevice::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::system::input::PadDevice::INPUT_DEVICE_OFFSET == 24);
  assert!(crate::native::client::system::input::PadDevice::REPEAT_COUNTER_OFFSET == 32);
  assert!(crate::native::client::system::input::PadDevice::GAMEPAD_DEVICES_OFFSET == 72);
  assert!(crate::native::client::system::input::PadDevice::GAMEPAD_DEVICES2_OFFSET == 96);
  assert!(crate::native::client::system::input::PadDevice::GAMEPAD_INPUT_DATA_OFFSET == 120);
  assert!(crate::native::client::system::input::PadDevice::SETTINGS_OFFSET == 708);
  assert!(crate::native::client::system::input::PadDevice::SYSTEM_CONFIG_OFFSET == 1080);
  assert!(crate::native::client::system::input::PadDevice::ACTIVE_GAMEPAD_DEVICE_INDEX_OFFSET == 1088);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::PadDeviceInterface>() == 24);
  assert!(align_of::<crate::native::client::system::input::PadDeviceInterface>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::input::PadDeviceInterface, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::RepeatCounter>() == 32);
  assert!(align_of::<crate::native::client::system::input::RepeatCounter>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::system::input::RepeatCounter, input_device) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::SoftKeyboardDeviceInterface>() == 8);
  assert!(align_of::<crate::native::client::system::input::SoftKeyboardDeviceInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::SoftKeyboardDeviceInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::TextService>() == 48);
  assert!(align_of::<crate::native::client::system::input::TextService>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::TextServiceInterface>() == 8);
  assert!(align_of::<crate::native::client::system::input::TextServiceInterface>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::VibrationControl>() == 296);
  assert!(align_of::<crate::native::client::system::input::VibrationControl>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::system::input::VibrationControl, is_vibrating) == 284);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::system::input::clip_board_interface_members::ClipBoardInterfaceVirtualTable>() ==
      40
  );
  assert!(
    align_of::<crate::native::client::system::input::clip_board_interface_members::ClipBoardInterfaceVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::clip_board_interface_members::ClipBoardInterfaceVirtualTable,
      write_to_system_clipboard
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::clip_board_interface_members::ClipBoardInterfaceVirtualTable,
      get_system_clipboard_text
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::clip_board_interface_members::ClipBoardInterfaceVirtualTable,
      set_copy_staging_text
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::clip_board_interface_members::ClipBoardInterfaceVirtualTable,
      apply_copy_staging_text
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::clip_board_members::ClipBoardVirtualTable>() == 40);
  assert!(align_of::<crate::native::client::system::input::clip_board_members::ClipBoardVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::clip_board_members::ClipBoardVirtualTable,
      write_to_system_clipboard
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::clip_board_members::ClipBoardVirtualTable,
      get_system_clipboard_text
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::clip_board_members::ClipBoardVirtualTable,
      set_copy_staging_text
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::clip_board_members::ClipBoardVirtualTable,
      apply_copy_staging_text
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::input_data_members::InputCodeModifiedInterface>() == 8);
  assert!(align_of::<crate::native::client::system::input::input_data_members::InputCodeModifiedInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::input_data_members::InputCodeModifiedInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::input_data_members::InputDataVirtualTable>() == 24);
  assert!(align_of::<crate::native::client::system::input::input_data_members::InputDataVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::input_data_members::InputDataVirtualTable,
      set_keybind
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::input_data_members::input_code_modified_interface_members::InputCodeModifiedInterfaceVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::system::input::input_data_members::input_code_modified_interface_members::InputCodeModifiedInterfaceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::input::input_data_members::input_code_modified_interface_members::InputCodeModifiedInterfaceVirtualTable, on_input_code_modified) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::client::system::input::keyboard_device_interface_members::KeyboardDeviceInterfaceVirtualTable
    >() ==
      64
  );
  assert!(
    align_of::<
      crate::native::client::system::input::keyboard_device_interface_members::KeyboardDeviceInterfaceVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_interface_members::KeyboardDeviceInterfaceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_interface_members::KeyboardDeviceInterfaceVirtualTable,
      initialize
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_interface_members::KeyboardDeviceInterfaceVirtualTable,
      update
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_interface_members::KeyboardDeviceInterfaceVirtualTable,
      deinitialize
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_interface_members::KeyboardDeviceInterfaceVirtualTable,
      get_data
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_interface_members::KeyboardDeviceInterfaceVirtualTable,
      reset_state
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_interface_members::KeyboardDeviceInterfaceVirtualTable,
      send_key
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_interface_members::KeyboardDeviceInterfaceVirtualTable,
      get_is_keyboard_connected
    ) == 56
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::keyboard_device_members::KeyboardDeviceVirtualTable>() == 64);
  assert!(align_of::<crate::native::client::system::input::keyboard_device_members::KeyboardDeviceVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_members::KeyboardDeviceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_members::KeyboardDeviceVirtualTable,
      initialize
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_members::KeyboardDeviceVirtualTable,
      update
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_members::KeyboardDeviceVirtualTable,
      deinitialize
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_members::KeyboardDeviceVirtualTable,
      get_data
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_members::KeyboardDeviceVirtualTable,
      reset_state
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_members::KeyboardDeviceVirtualTable,
      send_key
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::keyboard_device_members::KeyboardDeviceVirtualTable,
      get_is_keyboard_connected
    ) == 56
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::system::input::mouse_device_interface_members::MouseDeviceInterfaceVirtualTable>() ==
      56
  );
  assert!(
    align_of::<crate::native::client::system::input::mouse_device_interface_members::MouseDeviceInterfaceVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_interface_members::MouseDeviceInterfaceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_interface_members::MouseDeviceInterfaceVirtualTable,
      initialize
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_interface_members::MouseDeviceInterfaceVirtualTable,
      update
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_interface_members::MouseDeviceInterfaceVirtualTable,
      deinitialize
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_interface_members::MouseDeviceInterfaceVirtualTable,
      get_data
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_interface_members::MouseDeviceInterfaceVirtualTable,
      reset_state
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_interface_members::MouseDeviceInterfaceVirtualTable,
      set_acquired
    ) == 48
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::mouse_device_members::MouseDeviceVirtualTable>() == 56);
  assert!(align_of::<crate::native::client::system::input::mouse_device_members::MouseDeviceVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_members::MouseDeviceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_members::MouseDeviceVirtualTable,
      initialize
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_members::MouseDeviceVirtualTable,
      update
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_members::MouseDeviceVirtualTable,
      deinitialize
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_members::MouseDeviceVirtualTable,
      get_data
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_members::MouseDeviceVirtualTable,
      reset_state
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::mouse_device_members::MouseDeviceVirtualTable,
      set_acquired
    ) == 48
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable>() ==
      216
  );
  assert!(
    align_of::<crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable>() ==
      8
  );
  assert!(
    crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::DTOR_OFFSET ==
      0
  );
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::INITIALIZE_OFFSET == 8);
  assert!(
    crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::POLL_OFFSET ==
      16
  );
  assert!(
    crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::UPDATE_OFFSET ==
      16
  );
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::DEINITIALIZE_OFFSET == 24);
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::GET_NUMBER_OF_DEVICES_OFFSET == 32);
  assert!(
    crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::GET_DATA_OFFSET ==
      40
  );
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::SET_ACTIVE_DEVICE_OFFSET == 48);
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::GET_ACTIVE_DEVICE_INDEX_OFFSET == 56);
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::APPLY_FORCE_FEEDBACK_OFFSET == 64);
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::APPLY_SETTINGS_OFFSET == 72);
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::LOAD_INPUT_MAPPING_OFFSET == 80);
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::RESET_INPUT_MAPPING_OFFSET == 88);
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::CLEAR_PAD_DATA_OFFSET == 96);
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::SET_VIBRATION_OFFSET == 104);
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::SET_POV_INPUT_DISABLED_OFFSET == 112);
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::GET_POV_INPUT_DISABLED_OFFSET == 120);
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::IS_DUAL_SENSE_OFFSET == 200);
  assert!(crate::native::client::system::input::pad_device_interface_members::PadDeviceInterfaceVirtualTable::IS_DUAL_SHOCK4_OFFSET == 208);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::pad_device_members::AxisAspects>() == 16);
  assert!(align_of::<crate::native::client::system::input::pad_device_members::AxisAspects>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::AxisAspects,
      position
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::AxisAspects,
      velocity
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::AxisAspects,
      acceleration
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::AxisAspects,
      force
    ) == 12
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::pad_device_members::AxisCalibration>() == 48);
  assert!(align_of::<crate::native::client::system::input::pad_device_members::AxisCalibration>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::AxisCalibration,
      position
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::AxisCalibration,
      velocity
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::AxisCalibration,
      acceleration
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::AxisCalibration,
      force
    ) == 36
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::pad_device_members::GamepadDevice>() == 2152);
  assert!(align_of::<crate::native::client::system::input::pad_device_members::GamepadDevice>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      is_polling_required
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      use_default_input_mapping
    ) == 1
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      _buttons
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      index
    ) == 36
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      number_of_axes
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      lx
    ) == 412
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      ly
    ) == 428
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      lz
    ) == 444
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      rx
    ) == 460
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      ry
    ) == 476
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      rz
    ) == 492
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      slider
    ) == 508
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      d_pad_x
    ) == 524
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      d_pad_y
    ) == 528
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      x_input_state
    ) == 532
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      lx_calibration
    ) == 548
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      ly_calibration
    ) == 596
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      lz_calibration
    ) == 644
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      rx_calibration
    ) == 692
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      ry_calibration
    ) == 740
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      rz_calibration
    ) == 788
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      slider_calibration
    ) == 836
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      capabilities
    ) == 884
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      device_info
    ) == 928
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      direct_input_device
    ) == 2064
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      direct_input_effect
    ) == 2072
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      dead_zone
    ) == 2080
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      pov_input_disabled
    ) == 2084
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::GamepadDevice,
      _alias
    ) == 2085
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable>() == 216);
  assert!(align_of::<crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable>() == 8);
  assert!(crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::DTOR_OFFSET == 0);
  assert!(crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::INITIALIZE_OFFSET == 8);
  assert!(crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::POLL_OFFSET == 16);
  assert!(crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::UPDATE_OFFSET == 16);
  assert!(crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::DEINITIALIZE_OFFSET == 24);
  assert!(
    crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::GET_NUMBER_OF_DEVICES_OFFSET == 32
  );
  assert!(crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::GET_DATA_OFFSET == 40);
  assert!(
    crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::SET_ACTIVE_DEVICE_OFFSET == 48
  );
  assert!(
    crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::GET_ACTIVE_DEVICE_INDEX_OFFSET ==
      56
  );
  assert!(
    crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::APPLY_FORCE_FEEDBACK_OFFSET == 64
  );
  assert!(crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::APPLY_SETTINGS_OFFSET == 72);
  assert!(
    crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::LOAD_INPUT_MAPPING_OFFSET == 80
  );
  assert!(
    crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::RESET_INPUT_MAPPING_OFFSET == 88
  );
  assert!(crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::CLEAR_PAD_DATA_OFFSET == 96);
  assert!(crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::SET_VIBRATION_OFFSET == 104);
  assert!(
    crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::SET_POV_INPUT_DISABLED_OFFSET ==
      112
  );
  assert!(
    crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::GET_POV_INPUT_DISABLED_OFFSET ==
      120
  );
  assert!(crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::IS_DUAL_SENSE_OFFSET == 200);
  assert!(
    crate::native::client::system::input::pad_device_members::PadDeviceVirtualTable::IS_DUAL_SHOCK4_OFFSET == 208
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::pad_device_members::PadSettings>() == 372);
  assert!(align_of::<crate::native::client::system::input::pad_device_members::PadSettings>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::PadSettings,
      pad_guid
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::PadSettings,
      instance_guid
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::PadSettings,
      product_guid
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::PadSettings,
      active_instance_guid
    ) == 36
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::PadSettings,
      active_product_guid
    ) == 52
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::PadSettings,
      always_input
    ) == 68
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::PadSettings,
      dead_area
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::PadSettings,
      _alias
    ) == 76
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::PadSettings,
      force_feed_back
    ) == 100
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::PadSettings,
      pov_input_disabled
    ) == 360
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::PadSettings,
      pad_available
    ) == 361
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::system::input::pad_device_members::axis_calibration_members::AxisAspectCalibration>(
    ) == 12
  );
  assert!(
    align_of::<crate::native::client::system::input::pad_device_members::axis_calibration_members::AxisAspectCalibration>(
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::axis_calibration_members::AxisAspectCalibration,
      offset
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::pad_device_members::axis_calibration_members::AxisAspectCalibration,
      sensitivity
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardDeviceInterfaceVirtualTable>() == 64);
  assert!(align_of::<crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardDeviceInterfaceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardDeviceInterfaceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardDeviceInterfaceVirtualTable, enable) == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardDeviceInterfaceVirtualTable, dump_input) == 16);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardDeviceInterfaceVirtualTable, disable) == 24);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardDeviceInterfaceVirtualTable, is_enabled) == 32);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardDeviceInterfaceVirtualTable, open_soft_keyboard) == 40);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardDeviceInterfaceVirtualTable, close_soft_keyboard) == 48);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardDeviceInterfaceVirtualTable, is_soft_keyboard_open) == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface>(
    ) == 8
  );
  assert!(
    align_of::<crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::soft_keyboard_device_interface_members::soft_keyboard_input_interface_members::SoftKeyboardInputInterfaceVirtualTable>() == 40);
  assert!(align_of::<crate::native::client::system::input::soft_keyboard_device_interface_members::soft_keyboard_input_interface_members::SoftKeyboardInputInterfaceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboard_device_interface_members::soft_keyboard_input_interface_members::SoftKeyboardInputInterfaceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboard_device_interface_members::soft_keyboard_input_interface_members::SoftKeyboardInputInterfaceVirtualTable, write_string) == 16);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboard_device_interface_members::soft_keyboard_input_interface_members::SoftKeyboardInputInterfaceVirtualTable, get_input_max_length) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::soft_keyboards::SteamGamepadSoftKeyboard>() == 24);
  assert!(align_of::<crate::native::client::system::input::soft_keyboards::SteamGamepadSoftKeyboard>() == 8);
  assert!(crate::native::client::system::input::soft_keyboards::SteamGamepadSoftKeyboard::SOFT_KEYBOARD_DEVICE_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::system::input::soft_keyboards::SteamGamepadSoftKeyboard::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::system::input::soft_keyboards::SteamGamepadSoftKeyboard::ENABLED_OFFSET == 8);
  assert!(
    crate::native::client::system::input::soft_keyboards::SteamGamepadSoftKeyboard::TARGET_INPUT_INTERFACE_OFFSET == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::soft_keyboards::steam_gamepad_soft_keyboard_members::SteamGamepadSoftKeyboardVirtualTable>() == 64);
  assert!(align_of::<crate::native::client::system::input::soft_keyboards::steam_gamepad_soft_keyboard_members::SteamGamepadSoftKeyboardVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboards::steam_gamepad_soft_keyboard_members::SteamGamepadSoftKeyboardVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboards::steam_gamepad_soft_keyboard_members::SteamGamepadSoftKeyboardVirtualTable, enable) == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboards::steam_gamepad_soft_keyboard_members::SteamGamepadSoftKeyboardVirtualTable, dump_input) == 16);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboards::steam_gamepad_soft_keyboard_members::SteamGamepadSoftKeyboardVirtualTable, disable) == 24);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboards::steam_gamepad_soft_keyboard_members::SteamGamepadSoftKeyboardVirtualTable, is_enabled) == 32);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboards::steam_gamepad_soft_keyboard_members::SteamGamepadSoftKeyboardVirtualTable, open_soft_keyboard) == 40);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboards::steam_gamepad_soft_keyboard_members::SteamGamepadSoftKeyboardVirtualTable, close_soft_keyboard) == 48);
  assert!(core::mem::offset_of!(crate::native::client::system::input::soft_keyboards::steam_gamepad_soft_keyboard_members::SteamGamepadSoftKeyboardVirtualTable, is_soft_keyboard_open) == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::input::text_service_interface_members::TextServiceEvent>() == 8);
  assert!(align_of::<crate::native::client::system::input::text_service_interface_members::TextServiceEvent>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::memory::IMemoryModule>() == 8);
  assert!(align_of::<crate::native::client::system::memory::IMemoryModule>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::memory::IMemoryModule, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::memory::IMemorySpace>() == 8);
  assert!(align_of::<crate::native::client::system::memory::IMemorySpace>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::memory::IMemorySpace, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::memory::MemoryPool>() == 1);
  assert!(align_of::<crate::native::client::system::memory::MemoryPool>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::memory::i_memory_module_members::IMemoryModuleVirtualTable>() == 64);
  assert!(align_of::<crate::native::client::system::memory::i_memory_module_members::IMemoryModuleVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::i_memory_module_members::IMemoryModuleVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::i_memory_module_members::IMemoryModuleVirtualTable,
      aligned_malloc
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::i_memory_module_members::IMemoryModuleVirtualTable,
      aligned_malloc2
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::i_memory_module_members::IMemoryModuleVirtualTable,
      aligned_realloc
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::i_memory_module_members::IMemoryModuleVirtualTable,
      free
    ) == 56
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::memory::i_memory_space_members::IMemorySpaceVirtualTable>() == 80);
  assert!(align_of::<crate::native::client::system::memory::i_memory_space_members::IMemorySpaceVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::i_memory_space_members::IMemorySpaceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::i_memory_space_members::IMemorySpaceVirtualTable,
      malloc
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::i_memory_space_members::IMemorySpaceVirtualTable,
      aligned_malloc
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::i_memory_space_members::IMemorySpaceVirtualTable,
      aligned_realloc
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::i_memory_space_members::IMemorySpaceVirtualTable,
      aligned_free
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::i_memory_space_members::IMemorySpaceVirtualTable,
      get_memory_module
    ) == 72
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::memory::regular::DefaultSpace>() == 40);
  assert!(align_of::<crate::native::client::system::memory::regular::DefaultSpace>() == 8);
  assert!(crate::native::client::system::memory::regular::DefaultSpace::I_MEMORY_SPACE_OFFSET == 0);
  assert!(crate::native::client::system::memory::regular::DefaultSpace::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::system::memory::regular::DefaultSpace::MEMORY_MODULE_OFFSET == 8);
  assert!(crate::native::client::system::memory::regular::DefaultSpace::MIN_ALIGNMENT_OFFSET == 16);
  assert!(crate::native::client::system::memory::regular::DefaultSpace::UNK20_OFFSET == 32);
  assert!(crate::native::client::system::memory::regular::DefaultSpace::UNK21_OFFSET == 33);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::memory::regular::SystemAllocator>() == 8);
  assert!(align_of::<crate::native::client::system::memory::regular::SystemAllocator>() == 8);
  assert!(crate::native::client::system::memory::regular::SystemAllocator::I_MEMORY_MODULE_OFFSET == 0);
  assert!(crate::native::client::system::memory::regular::SystemAllocator::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::system::memory::regular::default_space_members::DefaultSpaceVirtualTable>() == 128
  );
  assert!(
    align_of::<crate::native::client::system::memory::regular::default_space_members::DefaultSpaceVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::regular::default_space_members::DefaultSpaceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::regular::default_space_members::DefaultSpaceVirtualTable,
      malloc
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::regular::default_space_members::DefaultSpaceVirtualTable,
      aligned_malloc
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::regular::default_space_members::DefaultSpaceVirtualTable,
      aligned_realloc
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::regular::default_space_members::DefaultSpaceVirtualTable,
      aligned_free
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::regular::default_space_members::DefaultSpaceVirtualTable,
      get_memory_module
    ) == 72
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::system::memory::regular::system_allocator_members::SystemAllocatorVirtualTable>() ==
      112
  );
  assert!(
    align_of::<crate::native::client::system::memory::regular::system_allocator_members::SystemAllocatorVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::regular::system_allocator_members::SystemAllocatorVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::regular::system_allocator_members::SystemAllocatorVirtualTable,
      aligned_malloc
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::regular::system_allocator_members::SystemAllocatorVirtualTable,
      aligned_malloc2
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::regular::system_allocator_members::SystemAllocatorVirtualTable,
      aligned_realloc
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::memory::regular::system_allocator_members::SystemAllocatorVirtualTable,
      free
    ) == 56
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::photo::ScreenShot>() == 648);
  assert!(align_of::<crate::native::client::system::photo::ScreenShot>() == 8);
  assert!(crate::native::client::system::photo::ScreenShot::TASK_OFFSET == 0);
  assert!(crate::native::client::system::photo::ScreenShot::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::system::photo::ScreenShot::THREAD_PTR_OFFSET == 56);
  assert!(crate::native::client::system::photo::ScreenShot::CAN_TAKE_SCREEN_SHOT_OFFSET == 64);
  assert!(crate::native::client::system::photo::ScreenShot::SCREEN_SHOT_REQUESTED_OFFSET == 65);
  assert!(crate::native::client::system::photo::ScreenShot::CALLBACK_PARAM_OFFSET == 72);
  assert!(crate::native::client::system::photo::ScreenShot::EVENT_HANDLE_OFFSET == 80);
  assert!(crate::native::client::system::photo::ScreenShot::SCREEN_SHOT_RESULT_OFFSET == 92);
  assert!(crate::native::client::system::photo::ScreenShot::SCREEN_SHOT_TIMESTAMP_OFFSET == 96);
  assert!(crate::native::client::system::photo::ScreenShot::SCREEN_SHOT_CALLBACK_FUNC_OFFSET == 104);
  assert!(crate::native::client::system::photo::ScreenShot::SCREEN_SHOT_FILE_FORMAT_OFFSET == 112);
  assert!(crate::native::client::system::photo::ScreenShot::SCREEN_SHOT_LOCATION_OFFSET == 120);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::photo::screen_shot_members::ScreenShotThread>() == 648);
  assert!(align_of::<crate::native::client::system::photo::screen_shot_members::ScreenShotThread>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::photo::screen_shot_members::ScreenShotThread,
      target_file_format
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::photo::screen_shot_members::ScreenShotThread,
      parent
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::photo::screen_shot_members::ScreenShotThread,
      event_handle
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::photo::screen_shot_members::ScreenShotThread,
      critical_section
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::photo::screen_shot_members::ScreenShotThread,
      screen_shot_storage_directory
    ) == 120
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::photo::screen_shot_members::ScreenShotVirtualTable>() == 16);
  assert!(align_of::<crate::native::client::system::photo::screen_shot_members::ScreenShotVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::photo::screen_shot_members::ScreenShotVirtualTable,
      execute
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::resource::ResourceEventListener>() == 8);
  assert!(align_of::<crate::native::client::system::resource::ResourceEventListener>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::system::resource::ResourceEventListener,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::resource::ResourceGraph>() == 3200);
  assert!(align_of::<crate::native::client::system::resource::ResourceGraph>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::system::resource::ResourceGraph, _containers) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::resource::ResourceManager>() == 5928);
  assert!(align_of::<crate::native::client::system::resource::ResourceManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::system::resource::ResourceManager, resource_graph) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::resource::handle::AmbientSetResourceHandle>() == 200);
  assert!(align_of::<crate::native::client::system::resource::handle::AmbientSetResourceHandle>() == 8);
  assert!(
    crate::native::client::system::resource::handle::AmbientSetResourceHandle::DEFAULT_RESOURCE_HANDLE_OFFSET == 0
  );
  assert!(crate::native::client::system::resource::handle::AmbientSetResourceHandle::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::resource::handle::AnimationExchangeTableResourceHandle>() == 208);
  assert!(align_of::<crate::native::client::system::resource::handle::AnimationExchangeTableResourceHandle>() == 8);
  assert!(crate::native::client::system::resource::handle::AnimationExchangeTableResourceHandle::DEFAULT_RESOURCE_HANDLE_OFFSET == 0);
  assert!(
    crate::native::client::system::resource::handle::AnimationExchangeTableResourceHandle::VIRTUAL_TABLE_OFFSET == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::resource::handle::AnimationWorkTableResourceHandle>() == 232);
  assert!(align_of::<crate::native::client::system::resource::handle::AnimationWorkTableResourceHandle>() == 8);
  assert!(
    crate::native::client::system::resource::handle::AnimationWorkTableResourceHandle::DEFAULT_RESOURCE_HANDLE_OFFSET ==
      0
  );
  assert!(crate::native::client::system::resource::handle::AnimationWorkTableResourceHandle::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::resource::handle::ApricotResourceHandle>() == 200);
  assert!(align_of::<crate::native::client::system::resource::handle::ApricotResourceHandle>() == 8);
  assert!(crate::native::client::system::resource::handle::ApricotResourceHandle::DEFAULT_RESOURCE_HANDLE_OFFSET == 0);
  assert!(crate::native::client::system::resource::handle::ApricotResourceHandle::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::system::resource::handle::ApricotResourceHandle::VFX_RESOURCE_OBJECT_OFFSET == 192);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::resource::handle::ApricotTextureResourceHandle>() == 208);
  assert!(align_of::<crate::native::client::system::resource::handle::ApricotTextureResourceHandle>() == 8);
  assert!(
    crate::native::client::system::resource::handle::ApricotTextureResourceHandle::DEFAULT_RESOURCE_HANDLE_OFFSET == 0
  );
  assert!(crate::native::client::system::resource::handle::ApricotTextureResourceHandle::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::system::resource::handle::ApricotTextureResourceHandle::TEXTURE_OFFSET == 192);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::resource::handle::AttachOffsetResourceHandle>() == 192);
  assert!(align_of::<crate::native::client::system::resource::handle::AttachOffsetResourceHandle>() == 8);
  assert!(
    crate::native::client::system::resource::handle::AttachOffsetResourceHandle::DEFAULT_RESOURCE_HANDLE_OFFSET == 0
  );
  assert!(crate::native::client::system::resource::handle::AttachOffsetResourceHandle::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::system::resource::handle::AutoShakeIkResourceHandle>() == 544);
  assert!(align_of::<crate::native::client::system::resource::handle::AutoShakeIkResourceHandle>() == 8);
  assert!(
    crate::native::client::system::resource::handle::AutoShakeIkResourceHandle::DEFAULT_RESOURCE_HANDLE_OFFSET == 0
  );
  assert!(crate::native::client::system::resource::handle::AutoShakeIkResourceHandle::VIRTUAL_TABLE_OFFSET == 0);
};
