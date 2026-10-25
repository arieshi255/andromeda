// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct EquipEvaluationData {
  #[doc = "source-name: Score"]
  pub score: u8,
  #[doc = "source-name: _itemEvaluations"]
  pub _item_evaluations: [u8; 11],
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct HighScoreData {
  #[doc = "source-name: Score"]
  pub score: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: _itemIds"]
  pub _item_ids: [u32; 11],
  #[doc = "source-name: _glassesIds"]
  pub _glasses_ids: [u16; 2],
  #[doc = "source-name: _stain0Ids"]
  pub _stain0_ids: [u8; 6],
  #[doc = "source-name: _stain1Ids"]
  pub _stain1_ids: [u8; 6],
  #[doc = "source-name: _itemEvaluations"]
  pub _item_evaluations: [u8; 11],
  pub __tail: [u8; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct PlayerInfoData {
  #[doc = "source-name: HighScore"]
  pub high_score: u8,
  #[doc = "source-name: Remaining"]
  pub remaining: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct PreviewData {
  #[doc = "source-name: HighScore"]
  pub high_score: u8,
  #[doc = "source-name: Remaining"]
  pub remaining: u8,
  #[doc = "source-name: WeeklyTheme"]
  pub weekly_theme: u16,
  #[doc = "source-name: _itemThemes"]
  pub _item_themes: [u16; 11],
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct ThemeData {
  #[doc = "source-name: WeeklyTheme"]
  pub weekly_theme: u16,
  #[doc = "source-name: _itemThemes"]
  pub _item_themes: [u16; 11]
}
