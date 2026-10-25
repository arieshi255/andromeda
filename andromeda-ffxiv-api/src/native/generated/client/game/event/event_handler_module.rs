// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventHandlerModule {
    #[doc = "source-name: ModuleBase"]
    pub module_base: crate::native::client::game::event::ModuleBase,
    #[doc = "source-name: EventHandlerMap"]
    pub event_handler_map: crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_event_eventhandler,
    #[doc = "source-name: EventHandlerFactories"]
    pub event_handler_factories: crate::native::std::StdMap__ushort__ffxivclientstructs_std_stdpair_nint_nint,
    #[doc = "source-name: CraftEventHandler"]
    pub craft_event_handler: *mut crate::native::client::game::event::CraftEventHandler,
    #[doc = "source-name: CraftLeveClientEventHandler"]
    pub craft_leve_client_event_handler: *mut crate::native::client::game::event::CraftLeveClientEventHandler,
    #[doc = "source-name: FishingEventHandler"]
    pub fishing_event_handler: *mut crate::native::client::game::event::FishingEventHandler,
    #[doc = "source-name: ExitRangeEventHandler"]
    pub exit_range_event_handler: *mut crate::native::client::game::event::ExitRangeEventHandler,
    #[doc = "source-name: TripleTriadEventHandler"]
    pub triple_triad_event_handler: *mut crate::native::client::game::event::TripleTriadEventHandler,
    #[doc = "source-name: GroupPoseEventHandler"]
    pub group_pose_event_handler: *mut crate::native::client::game::event::GroupPoseEventHandler,
    #[doc = "source-name: IdleCameraEventHandler"]
    pub idle_camera_event_handler: *mut crate::native::client::game::event::IdleCameraEventHandler,
    pub __tail: [u8; 40],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerModule {
  #[doc = "source-name: ModuleBase.LuaScriptLoader"]
  pub const BASE_MODULE_BASE_LUA_SCRIPT_LOADER_OFFSET: usize = 16;
  #[doc = "source-name: ModuleBase.LuaScriptLoader"]
  pub unsafe fn base_module_base_lua_script_loader_ptr(
    &self
  ) -> *const crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_modulebase
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_MODULE_BASE_LUA_SCRIPT_LOADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerModule {
  #[doc = "source-name: ModuleBase.LuaState"]
  pub const BASE_MODULE_BASE_LUA_STATE_OFFSET: usize = 8;
  #[doc = "source-name: ModuleBase.LuaState"]
  pub unsafe fn base_module_base_lua_state_ptr(&self) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_MODULE_BASE_LUA_STATE_OFFSET)
      .cast()
  }
}
