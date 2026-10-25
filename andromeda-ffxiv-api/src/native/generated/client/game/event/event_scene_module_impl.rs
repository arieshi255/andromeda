// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventSceneModuleImplBase {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: EventSceneModule"]
  pub event_scene_module: *mut crate::native::client::game::event::EventSceneModule
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventSceneModuleUsualImpl {
  #[doc = "source-name: EventSceneModuleImplBase"]
  pub event_scene_module_impl_base: crate::native::client::game::event::EventSceneModuleImplBase
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventSceneModuleUsualImpl {
  #[doc = "source-name: EventSceneModuleImplBase.EventSceneModule"]
  pub const BASE_EVENT_SCENE_MODULE_IMPL_BASE_EVENT_SCENE_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: EventSceneModuleImplBase.EventSceneModule"]
  pub unsafe fn base_event_scene_module_impl_base_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_SCENE_MODULE_IMPL_BASE_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
