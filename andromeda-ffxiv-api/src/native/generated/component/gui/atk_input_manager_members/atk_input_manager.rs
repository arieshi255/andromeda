// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FocusEntry {
  #[doc = "source-name: AtkEventListener"]
  pub atk_event_listener: *mut crate::native::component::gui::AtkEventListener,
  #[doc = "source-name: AtkEventTarget"]
  pub atk_event_target: *mut crate::native::component::gui::AtkEventTarget,
  #[doc = "source-name: FocusParam"]
  pub focus_param: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SavedMouseClick {
  #[doc = "source-name: Timestamp"]
  pub timestamp: i32,
  #[doc = "source-name: X"]
  pub x: i16,
  #[doc = "source-name: Y"]
  pub y: i16
}
