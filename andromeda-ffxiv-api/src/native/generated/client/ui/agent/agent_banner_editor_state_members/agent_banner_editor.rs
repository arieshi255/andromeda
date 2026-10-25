// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharaCardDesignCategoryEntry {
  #[doc = "source-name: Row"]
  pub row: *mut core::ffi::c_void,
  #[doc = "source-name: RowId"]
  pub row_id: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Dataset {
  #[doc = "source-name: SortedEntries"]
  pub sorted_entries: *mut *mut crate::native::client::ui::agent::agent_banner_editor_state_members::DatasetEntry,
  #[doc = "source-name: SortedEntriesCount"]
  pub sorted_entries_count: u32,
  #[doc = "source-name: MaxSortedEntriesCount"]
  pub max_sorted_entries_count: u32,
  #[doc = "source-name: UnlockedEntries"]
  pub unlocked_entries: *mut *mut crate::native::client::ui::agent::agent_banner_editor_state_members::DatasetEntry,
  #[doc = "source-name: UnlockedEntriesCount"]
  pub unlocked_entries_count: u32,
  #[doc = "source-name: MaxUnlockedEntriesCount"]
  pub max_unlocked_entries_count: u32,
  #[doc = "source-name: UnsortedEntries"]
  pub unsorted_entries: *mut crate::native::client::ui::agent::agent_banner_editor_state_members::DatasetEntry,
  #[doc = "source-name: UnsortedEntriesCount"]
  pub unsorted_entries_count: u32,
  #[doc = "source-name: DatasetIndex"]
  pub dataset_index: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DatasetEntry {
  #[doc = "source-name: Row"]
  pub row: isize,
  #[doc = "source-name: SupplementalRow"]
  pub supplemental_row: isize,
  #[doc = "source-name: RowId"]
  pub row_id: u16,
  #[doc = "source-name: SortKey"]
  pub sort_key: u16,
  #[doc = "source-name: BannerConditionUnlockState"]
  pub banner_condition_unlock_state: u8,
  #[doc = "source-name: ClassJobMatches"]
  pub class_job_matches: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EditorOpenType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EditorOpenType {
  #[doc = "source-name: AdventurerPlate"]
  pub const ADVENTURER_PLATE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EditorOpenType {
  #[doc = "source-name: Gearset"]
  pub const GEARSET: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EditorOpenType {
  #[doc = "source-name: Portrait"]
  pub const PORTRAIT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EditorOpenType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
