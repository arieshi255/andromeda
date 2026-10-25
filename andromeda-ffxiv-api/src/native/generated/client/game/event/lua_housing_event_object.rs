// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LuaHousingEventObject {
  #[doc = "source-name: LuaActor"]
  pub lua_actor: crate::native::client::game::event::LuaActor,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaHousingEventObject {
  #[doc = "source-name: LuaActor.LuaState"]
  pub const BASE_LUA_ACTOR_LUA_STATE_OFFSET: usize = 120;
  #[doc = "source-name: LuaActor.LuaState"]
  pub unsafe fn base_lua_actor_lua_state_ptr(&self) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_ACTOR_LUA_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaHousingEventObject {
  #[doc = "source-name: LuaActor.LuaString"]
  pub const BASE_LUA_ACTOR_LUA_STRING_OFFSET: usize = 16;
  #[doc = "source-name: LuaActor.LuaString"]
  pub unsafe fn base_lua_actor_lua_string_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_ACTOR_LUA_STRING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaHousingEventObject {
  #[doc = "source-name: LuaActor.Object"]
  pub const BASE_LUA_ACTOR_OBJECT_OFFSET: usize = 8;
  #[doc = "source-name: LuaActor.Object"]
  pub unsafe fn base_lua_actor_object_ptr(&self) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_ACTOR_OBJECT_OFFSET)
      .cast()
  }
}
