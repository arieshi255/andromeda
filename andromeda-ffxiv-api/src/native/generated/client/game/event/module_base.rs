// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ModuleBase {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: LuaState"]
  pub lua_state: *mut crate::native::common::lua::LuaState,
  #[doc = "source-name: LuaScriptLoader"]
  pub lua_script_loader:
    crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_modulebase,
  pub __tail: [u8; 8]
}
