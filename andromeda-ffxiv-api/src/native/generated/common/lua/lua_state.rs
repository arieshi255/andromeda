// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LuaState {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: State"]
  pub state: *mut crate::native::common::lua::lua_State,
  #[doc = "source-name: GCEnabled"]
  pub gc_enabled: u8,
  pub __pad_1: [u8; 7],
  #[doc = "source-name: LastGCRestart"]
  pub last_gc_restart: i64,
  #[doc = "source-name: db_errorfb"]
  pub db_errorfb: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaState {
  pub const DB_ERRORFB_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Lua.lua_State))->int";
  pub const DB_ERRORFB_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LuaStatus(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaStatus {
  #[doc = "source-name: ErrErr"]
  pub const ERR_ERR: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaStatus {
  #[doc = "source-name: ErrMem"]
  pub const ERR_MEM: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaStatus {
  #[doc = "source-name: ErrRun"]
  pub const ERR_RUN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaStatus {
  #[doc = "source-name: ErrSyntax"]
  pub const ERR_SYNTAX: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaStatus {
  #[doc = "source-name: Ok"]
  pub const OK: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaStatus {
  #[doc = "source-name: Yield"]
  pub const YIELD: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaStatus {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LuaType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaType {
  #[doc = "source-name: Boolean"]
  pub const BOOLEAN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaType {
  #[doc = "source-name: Function"]
  pub const FUNCTION: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaType {
  #[doc = "source-name: LightUserData"]
  pub const LIGHT_USER_DATA: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaType {
  #[doc = "source-name: Nil"]
  pub const NIL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(-1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaType {
  #[doc = "source-name: Number"]
  pub const NUMBER: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaType {
  #[doc = "source-name: Proto"]
  pub const PROTO: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaType {
  #[doc = "source-name: String"]
  pub const STRING: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaType {
  #[doc = "source-name: Table"]
  pub const TABLE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaType {
  #[doc = "source-name: Thread"]
  pub const THREAD: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaType {
  #[doc = "source-name: Upval"]
  pub const UPVAL: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaType {
  #[doc = "source-name: UserData"]
  pub const USER_DATA: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
