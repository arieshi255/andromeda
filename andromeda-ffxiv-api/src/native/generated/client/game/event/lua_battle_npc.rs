// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LuaBattleNpc {
  #[doc = "source-name: LuaNpc"]
  pub lua_npc: crate::native::client::game::event::LuaNpc
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaBattleNpc {
  #[doc = "source-name: LuaNpc.LuaCharacter"]
  pub const BASE_LUA_NPC_LUA_CHARACTER_OFFSET: usize = 0;
  #[doc = "source-name: LuaNpc.LuaCharacter"]
  pub unsafe fn base_lua_npc_lua_character_ptr(&self) -> *const crate::native::client::game::event::LuaCharacter {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_NPC_LUA_CHARACTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaBattleNpc {
  #[doc = "source-name: LuaNpc.LuaState"]
  pub const BASE_LUA_NPC_LUA_STATE_OFFSET: usize = 120;
  #[doc = "source-name: LuaNpc.LuaState"]
  pub unsafe fn base_lua_npc_lua_state_ptr(&self) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_NPC_LUA_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaBattleNpc {
  #[doc = "source-name: LuaNpc.LuaString"]
  pub const BASE_LUA_NPC_LUA_STRING_OFFSET: usize = 16;
  #[doc = "source-name: LuaNpc.LuaString"]
  pub unsafe fn base_lua_npc_lua_string_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_NPC_LUA_STRING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaBattleNpc {
  #[doc = "source-name: LuaNpc.Object"]
  pub const BASE_LUA_NPC_OBJECT_OFFSET: usize = 8;
  #[doc = "source-name: LuaNpc.Object"]
  pub unsafe fn base_lua_npc_object_ptr(&self) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_NPC_OBJECT_OFFSET)
      .cast()
  }
}
