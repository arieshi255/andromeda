// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct QuestType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestType {
  #[doc = "source-name: LeveQuest"]
  pub const LEVE_QUEST: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestType {
  #[doc = "source-name: NormalQuest"]
  pub const NORMAL_QUEST: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
