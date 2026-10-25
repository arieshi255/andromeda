// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct lua_Debug {
  #[doc = "source-name: _event"]
  pub _event: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: name"]
  pub name: *mut u8,
  #[doc = "source-name: namewhat"]
  pub namewhat: *mut u8,
  #[doc = "source-name: what"]
  pub what: *mut u8,
  #[doc = "source-name: source"]
  pub source: *mut u8,
  #[doc = "source-name: currentline"]
  pub currentline: i32,
  #[doc = "source-name: nups"]
  pub nups: i32,
  #[doc = "source-name: linedefined"]
  pub linedefined: i32,
  #[doc = "source-name: lastlinedefined"]
  pub lastlinedefined: i32,
  #[doc = "source-name: _short_src"]
  pub _short_src: [u8; 60],
  #[doc = "source-name: i_ci"]
  pub i_ci: i32
}
