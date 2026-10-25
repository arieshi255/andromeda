// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct PlayStaffRollTask {
  #[doc = "source-name: EventSceneTaskInterface"]
  pub event_scene_task_interface: crate::native::client::game::event::EventSceneTaskInterface,
  #[doc = "source-name: StaffRollType"]
  pub staff_roll_type: u32,
  #[doc = "source-name: Mode"]
  pub mode: crate::native::client::ui::CreditMode,
  #[doc = "source-name: StaffRollFlags"]
  pub staff_roll_flags: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: StartWaitTime"]
  pub start_wait_time: f32
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayStaffRollTask {
  #[doc = "source-name: EventSceneTaskInterface.Flags"]
  pub const BASE_EVENT_SCENE_TASK_INTERFACE_FLAGS_OFFSET: usize = 12;
  #[doc = "source-name: EventSceneTaskInterface.Flags"]
  pub unsafe fn base_event_scene_task_interface_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_SCENE_TASK_INTERFACE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayStaffRollTask {
  #[doc = "source-name: EventSceneTaskInterface.Type"]
  pub const BASE_EVENT_SCENE_TASK_INTERFACE_TYPE__OFFSET: usize = 8;
  #[doc = "source-name: EventSceneTaskInterface.Type"]
  pub unsafe fn base_event_scene_task_interface_type__ptr(
    &self
  ) -> *const crate::native::client::game::event::EventSceneTaskType {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_SCENE_TASK_INTERFACE_TYPE__OFFSET)
      .cast()
  }
}
