// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LuaActorModule {
    #[doc = "source-name: ModuleBase"]
    pub module_base: crate::native::client::game::event::ModuleBase,
    #[doc = "source-name: ActorMap"]
    pub actor_map: crate::native::std::StdMap__ulong__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_event_luaactor,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaActorModule {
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
impl LuaActorModule {
  #[doc = "source-name: ModuleBase.LuaState"]
  pub const BASE_MODULE_BASE_LUA_STATE_OFFSET: usize = 8;
  #[doc = "source-name: ModuleBase.LuaState"]
  pub unsafe fn base_module_base_lua_state_ptr(&self) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_MODULE_BASE_LUA_STATE_OFFSET)
      .cast()
  }
}
