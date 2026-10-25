// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct lua_longjmp {
  #[doc = "source-name: previous"]
  pub previous: *mut crate::native::common::lua::lua_longjmp,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: _b"]
  pub _b: [crate::native::common::lua::lua_longjmp_members::jmp_buf; 16],
  #[doc = "source-name: status"]
  pub status: i32,
  pub __tail: [u8; 12]
}
