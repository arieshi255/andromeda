// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PointMenuContext {
  #[doc = "source-name: Agent"]
  pub agent: *mut crate::native::client::ui::agent::AgentPointMenu,
  #[doc = "source-name: unk08"]
  pub unk08: *mut core::ffi::c_void,
  #[doc = "source-name: unk10"]
  pub unk10: *mut core::ffi::c_void,
  #[doc = "source-name: SheetWaiter"]
  pub sheet_waiter: crate::native::common::component::excel::ExcelSheetWaiter,
  pub __pad_0: [u8; 112],
  #[doc = "source-name: TitleText"]
  pub title_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Entries"]
  pub entries: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentpointmenu_pointmenuentry,
  #[doc = "source-name: PointMenuId"]
  pub point_menu_id: i32,
  #[doc = "source-name: IsLoaded"]
  pub is_loaded: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PointMenuEntry {
  #[doc = "source-name: X"]
  pub x: f32,
  #[doc = "source-name: Y"]
  pub y: f32,
  #[doc = "source-name: ClickAreaX"]
  pub click_area_x: f32,
  #[doc = "source-name: ClickAreaY"]
  pub click_area_y: f32,
  #[doc = "source-name: ClickAreaWidth"]
  pub click_area_width: f32,
  #[doc = "source-name: ClickAreaHeight"]
  pub click_area_height: f32,
  #[doc = "source-name: PointMenuStringId"]
  pub point_menu_string_id: u16,
  #[doc = "source-name: Shape"]
  pub shape: u8,
  #[doc = "source-name: IsElliptical"]
  pub is_elliptical: u8,
  #[doc = "source-name: NavUp"]
  pub nav_up: u8,
  #[doc = "source-name: NavDown"]
  pub nav_down: u8,
  #[doc = "source-name: NavLeft"]
  pub nav_left: u8,
  #[doc = "source-name: NavRight"]
  pub nav_right: u8,
  #[doc = "source-name: Text"]
  pub text: crate::native::client::system::string::Utf8String
}
