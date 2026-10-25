// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LuaRetainer {
  #[doc = "source-name: LuaCharacter"]
  pub lua_character: crate::native::client::game::event::LuaCharacter,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaRetainer {
  #[doc = "source-name: LuaCharacter.LuaActor"]
  pub const BASE_LUA_CHARACTER_LUA_ACTOR_OFFSET: usize = 0;
  #[doc = "source-name: LuaCharacter.LuaActor"]
  pub unsafe fn base_lua_character_lua_actor_ptr(&self) -> *const crate::native::client::game::event::LuaActor {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_CHARACTER_LUA_ACTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaRetainer {
  #[doc = "source-name: LuaCharacter.LuaState"]
  pub const BASE_LUA_CHARACTER_LUA_STATE_OFFSET: usize = 120;
  #[doc = "source-name: LuaCharacter.LuaState"]
  pub unsafe fn base_lua_character_lua_state_ptr(&self) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_CHARACTER_LUA_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaRetainer {
  #[doc = "source-name: LuaCharacter.LuaString"]
  pub const BASE_LUA_CHARACTER_LUA_STRING_OFFSET: usize = 16;
  #[doc = "source-name: LuaCharacter.LuaString"]
  pub unsafe fn base_lua_character_lua_string_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_CHARACTER_LUA_STRING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaRetainer {
  #[doc = "source-name: LuaCharacter.Object"]
  pub const BASE_LUA_CHARACTER_OBJECT_OFFSET: usize = 8;
  #[doc = "source-name: LuaCharacter.Object"]
  pub unsafe fn base_lua_character_object_ptr(&self) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_CHARACTER_OBJECT_OFFSET)
      .cast()
  }
}
