// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventSceneModule {
  pub __pad_0: [u8; 24],
  #[doc = "source-name: EventSceneModuleUsualImpl"]
  pub event_scene_module_usual_impl: crate::native::client::game::event::EventSceneModuleUsualImpl,
  #[doc = "source-name: EventSceneModuleImplBase"]
  pub event_scene_module_impl_base: crate::native::client::game::event::EventSceneModuleImplBase,
  #[doc = "source-name: EventSceneModuleImpl"]
  pub event_scene_module_impl: *mut crate::native::client::game::event::EventSceneModuleImplBase,
  pub __pad_1: [u8; 88],
  #[doc = "source-name: TaskManager"]
  pub task_manager: crate::native::client::game::event::EventSceneModuleTaskManager,
  pub __pad_2: [u8; 304],
  #[doc = "source-name: EventGPoseController"]
  pub event_g_pose_controller: crate::native::client::game::event::EventGPoseController,
  #[doc = "source-name: EventIdleCamController"]
  pub event_idle_cam_controller: crate::native::client::game::event::EventIdleCamController,
  pub __tail: [u8; 1304]
}
