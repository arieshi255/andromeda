// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct DeepDungeonChestInfo {
  #[doc = "source-name: ChestType"]
  pub chest_type: u8,
  #[doc = "source-name: RoomIndex"]
  pub room_index: i8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct DeepDungeonItemInfo {
  #[doc = "source-name: ItemId"]
  pub item_id: u8,
  #[doc = "source-name: Count"]
  pub count: u8,
  #[doc = "source-name: Flags"]
  pub flags: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct DeepDungeonPartyInfo {
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  #[doc = "source-name: RoomIndex"]
  pub room_index: i8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RoomFlags(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoomFlags {
  #[doc = "source-name: ConnectionE"]
  pub const CONNECTION_E: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoomFlags {
  #[doc = "source-name: ConnectionN"]
  pub const CONNECTION_N: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoomFlags {
  #[doc = "source-name: ConnectionS"]
  pub const CONNECTION_S: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoomFlags {
  #[doc = "source-name: ConnectionW"]
  pub const CONNECTION_W: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoomFlags {
  #[doc = "source-name: Home"]
  pub const HOME: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoomFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoomFlags {
  #[doc = "source-name: Passage"]
  pub const PASSAGE: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoomFlags {
  #[doc = "source-name: Return"]
  pub const RETURN_: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoomFlags {
  #[doc = "source-name: Revealed"]
  pub const REVEALED: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoomFlags {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}
