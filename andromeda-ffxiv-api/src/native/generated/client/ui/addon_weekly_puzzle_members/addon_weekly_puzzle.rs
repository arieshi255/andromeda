// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GameTileBoard {
  #[doc = "source-name: Row1"]
  pub row1: crate::native::client::ui::addon_weekly_puzzle_members::GameTileRow,
  #[doc = "source-name: Row2"]
  pub row2: crate::native::client::ui::addon_weekly_puzzle_members::GameTileRow,
  #[doc = "source-name: Row3"]
  pub row3: crate::native::client::ui::addon_weekly_puzzle_members::GameTileRow,
  #[doc = "source-name: Row4"]
  pub row4: crate::native::client::ui::addon_weekly_puzzle_members::GameTileRow,
  #[doc = "source-name: Row5"]
  pub row5: crate::native::client::ui::addon_weekly_puzzle_members::GameTileRow,
  #[doc = "source-name: Row6"]
  pub row6: crate::native::client::ui::addon_weekly_puzzle_members::GameTileRow
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GameTileItem {
  #[doc = "source-name: self"]
  pub self_: *mut crate::native::client::ui::AddonWeeklyPuzzle,
  #[doc = "source-name: Button"]
  pub button: *mut crate::native::component::gui::AtkComponentButton,
  #[doc = "source-name: RevealedIconResNode"]
  pub revealed_icon_res_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: UnkRes20"]
  pub unk_res20: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: RevealedTileResNode"]
  pub revealed_tile_res_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Unk28"]
  pub unk28: i64
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GameTileRow {
  #[doc = "source-name: Col1"]
  pub col1: crate::native::client::ui::addon_weekly_puzzle_members::GameTileItem,
  #[doc = "source-name: Col2"]
  pub col2: crate::native::client::ui::addon_weekly_puzzle_members::GameTileItem,
  #[doc = "source-name: Col3"]
  pub col3: crate::native::client::ui::addon_weekly_puzzle_members::GameTileItem,
  #[doc = "source-name: Col4"]
  pub col4: crate::native::client::ui::addon_weekly_puzzle_members::GameTileItem,
  #[doc = "source-name: Col5"]
  pub col5: crate::native::client::ui::addon_weekly_puzzle_members::GameTileItem,
  #[doc = "source-name: Col6"]
  pub col6: crate::native::client::ui::addon_weekly_puzzle_members::GameTileItem
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RewardPanelItem {
  #[doc = "source-name: CompBase"]
  pub comp_base: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: Res"]
  pub res: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: NameText"]
  pub name_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: RewardText"]
  pub reward_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: Unk20"]
  pub unk20: i64
}
