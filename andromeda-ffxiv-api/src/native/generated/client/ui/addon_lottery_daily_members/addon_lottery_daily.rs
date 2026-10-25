// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct GameBoardNumbers {
  #[doc = "source-name: Row1"]
  pub row1: crate::native::client::ui::addon_lottery_daily_members::GameNumberRow,
  #[doc = "source-name: Row2"]
  pub row2: crate::native::client::ui::addon_lottery_daily_members::GameNumberRow,
  #[doc = "source-name: Row3"]
  pub row3: crate::native::client::ui::addon_lottery_daily_members::GameNumberRow
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct GameNumberRow {
  #[doc = "source-name: Col1"]
  pub col1: i32,
  #[doc = "source-name: Col2"]
  pub col2: i32,
  #[doc = "source-name: Col3"]
  pub col3: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GameTileBoard {
  #[doc = "source-name: Row1"]
  pub row1: crate::native::client::ui::addon_lottery_daily_members::GameTileRow,
  #[doc = "source-name: Row2"]
  pub row2: crate::native::client::ui::addon_lottery_daily_members::GameTileRow,
  #[doc = "source-name: Row3"]
  pub row3: crate::native::client::ui::addon_lottery_daily_members::GameTileRow
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GameTileRow {
  #[doc = "source-name: Col1"]
  pub col1: *mut crate::native::component::gui::AtkComponentCheckBox,
  #[doc = "source-name: Col2"]
  pub col2: *mut crate::native::component::gui::AtkComponentCheckBox,
  #[doc = "source-name: Col3"]
  pub col3: *mut crate::native::component::gui::AtkComponentCheckBox
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LaneTileSelector {
  #[doc = "source-name: MajorDiagonal"]
  pub major_diagonal: *mut crate::native::component::gui::AtkComponentRadioButton,
  #[doc = "source-name: Col1"]
  pub col1: *mut crate::native::component::gui::AtkComponentRadioButton,
  #[doc = "source-name: Col2"]
  pub col2: *mut crate::native::component::gui::AtkComponentRadioButton,
  #[doc = "source-name: Col3"]
  pub col3: *mut crate::native::component::gui::AtkComponentRadioButton,
  #[doc = "source-name: MinorDiagonal"]
  pub minor_diagonal: *mut crate::native::component::gui::AtkComponentRadioButton,
  #[doc = "source-name: Row1"]
  pub row1: *mut crate::native::component::gui::AtkComponentRadioButton,
  #[doc = "source-name: Row2"]
  pub row2: *mut crate::native::component::gui::AtkComponentRadioButton,
  #[doc = "source-name: Row3"]
  pub row3: *mut crate::native::component::gui::AtkComponentRadioButton
}
