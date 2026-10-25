// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LuaActor {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Object"]
  pub object: *mut crate::native::client::game::object::GameObject,
  #[doc = "source-name: LuaString"]
  pub lua_string: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: LuaState"]
  pub lua_state: *mut crate::native::common::lua::LuaState
}
