// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GuildleveAssignmentCategoryList {
    #[doc = "source-name: Groups"]
    pub groups: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_guildleveassignmenteventhandler_guildleveassignmentgroup,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GuildleveAssignmentGroup {
    #[doc = "source-name: SubLists"]
    pub sub_lists: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_guildleveassignmenteventhandler_guildleveassignmentsublist,
    #[doc = "source-name: Flags"]
    pub flags: u32,
    pub __tail: [u8; 4],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GuildleveAssignmentLeve {
  #[doc = "source-name: LeveId"]
  pub leve_id: u16,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ClientName"]
  pub client_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ClassJobLevel"]
  pub class_job_level: u16,
  #[doc = "source-name: Unk0DA"]
  pub unk0da: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: GenreIcon"]
  pub genre_icon: u32,
  #[doc = "source-name: Unk0E0"]
  pub unk0e0: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GuildleveAssignmentSubList {
    #[doc = "source-name: Leves"]
    pub leves: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_guildleveassignmenteventhandler_guildleveassignmentleve,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GuildleveType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveType {
  #[doc = "source-name: Battlecraft"]
  pub const BATTLECRAFT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveType {
  #[doc = "source-name: Fieldcraft"]
  pub const FIELDCRAFT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveType {
  #[doc = "source-name: ImmortalFlames"]
  pub const IMMORTAL_FLAMES: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveType {
  #[doc = "source-name: Maelstrom"]
  pub const MAELSTROM: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveType {
  #[doc = "source-name: OrderOfTheTwinAdder"]
  pub const ORDER_OF_THE_TWIN_ADDER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveType {
  #[doc = "source-name: Tradecraft"]
  pub const TRADECRAFT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GuildleveType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RewardItem {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Item"]
  pub item: crate::native::client::game::InventoryItem,
  #[doc = "source-name: Unk0B0"]
  pub unk0b0: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: Unk0B4"]
  pub unk0b4: u32,
  #[doc = "source-name: Unk0B8"]
  pub unk0b8: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: Unk0BC"]
  pub unk0bc: u32
}
