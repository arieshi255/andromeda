// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PlayCutSceneTask {
  #[doc = "source-name: EventSceneTaskInterface"]
  pub event_scene_task_interface: crate::native::client::game::event::EventSceneTaskInterface,
  #[doc = "source-name: CutscenePath"]
  pub cutscene_path: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: CutsceneId"]
  pub cutscene_id: u32,
  #[doc = "source-name: _cutsceneArgs"]
  pub _cutscene_args: [i32; 4],
  #[doc = "source-name: IsCutSceneControllerCreated"]
  pub is_cut_scene_controller_created: u8,
  #[doc = "source-name: HasPlaybackBegun"]
  pub has_playback_begun: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: Unk8F"]
  pub unk8f: u8
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayCutSceneTask {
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
impl PlayCutSceneTask {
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
