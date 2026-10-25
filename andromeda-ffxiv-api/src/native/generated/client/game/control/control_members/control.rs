// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FlightAllowedStatus(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FlightAllowedStatus {
  #[doc = "source-name: CanFly"]
  pub const CAN_FLY: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FlightAllowedStatus {
  #[doc = "source-name: DefaultCase"]
  pub const DEFAULT_CASE: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FlightAllowedStatus {
  #[doc = "source-name: IncompleteMountFlyingConditionQuest"]
  pub const INCOMPLETE_MOUNT_FLYING_CONDITION_QUEST: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FlightAllowedStatus {
  #[doc = "source-name: MountedButCannotFly"]
  pub const MOUNTED_BUT_CANNOT_FLY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FlightAllowedStatus {
  #[doc = "source-name: NotMounted"]
  pub const NOT_MOUNTED: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FlightAllowedStatus {
  #[doc = "source-name: PlayerOrMountNull"]
  pub const PLAYER_OR_MOUNT_NULL: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FlightAllowedStatus {
  #[doc = "source-name: Unk1"]
  pub const UNK1: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FlightAllowedStatus {
  #[doc = "source-name: Unk2"]
  pub const UNK2: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FlightAllowedStatus {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
