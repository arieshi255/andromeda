// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FishingNote {
  #[doc = "source-name: GameEventCallback"]
  pub game_event_callback: *mut crate::native::client::game::ui::GameEventCallback,
  pub __pad_0: [u8; 64],
  #[doc = "source-name: _loadStates"]
  pub _load_states: [crate::native::client::game::ui::FishingNoteLoadState; 2],
  #[doc = "source-name: Mode"]
  pub mode: u64,
  pub __pad_1: [u8; 24],
  #[doc = "source-name: FishingSpotSheetWaiter"]
  pub fishing_spot_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  #[doc = "source-name: FishParameterSheetWaiter"]
  pub fish_parameter_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  #[doc = "source-name: SpearfishingNotebookSheetWaiter"]
  pub spearfishing_notebook_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  #[doc = "source-name: SpearfishingItemSheetWaiter"]
  pub spearfishing_item_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  #[doc = "source-name: FishingNoteSheetWaiter"]
  pub fishing_note_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  pub __tail: [u8; 72]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FishingNoteLoadState(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingNoteLoadState {
  #[doc = "source-name: Loading"]
  pub const LOADING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingNoteLoadState {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingNoteLoadState {
  #[doc = "source-name: Ready"]
  pub const READY: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishingNoteLoadState {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
