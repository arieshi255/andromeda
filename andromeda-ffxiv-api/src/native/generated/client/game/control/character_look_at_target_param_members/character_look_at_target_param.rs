// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TargetInfoType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetInfoType {
  #[doc = "source-name: GameObjectId"]
  pub const GAME_OBJECT_ID: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetInfoType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetInfoType {
  #[doc = "source-name: Unk2"]
  pub const UNK2: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetInfoType {
  #[doc = "source-name: Unk3"]
  pub const UNK3: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetInfoType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
