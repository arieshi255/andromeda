// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DirectorModule {
    #[doc = "source-name: ModuleBase"]
    pub module_base: crate::native::client::game::event::ModuleBase,
    #[doc = "source-name: DirectorList"]
    pub director_list: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_event_director,
    #[doc = "source-name: DirectorFactories"]
    pub director_factories: crate::native::std::StdMap__ushort__ffxivclientstructs_std_stdpair_nint_nint,
    pub __pad_0: [u8; 48],
    #[doc = "source-name: ActiveContentDirector"]
    pub active_content_director: *mut crate::native::client::game::instance_content::ContentDirector,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorModule {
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
impl DirectorModule {
  #[doc = "source-name: ModuleBase.LuaState"]
  pub const BASE_MODULE_BASE_LUA_STATE_OFFSET: usize = 8;
  #[doc = "source-name: ModuleBase.LuaState"]
  pub unsafe fn base_module_base_lua_state_ptr(&self) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_MODULE_BASE_LUA_STATE_OFFSET)
      .cast()
  }
}
