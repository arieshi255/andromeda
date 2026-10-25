// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharacterData {
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  #[doc = "source-name: State"]
  pub state: crate::native::client::ui::info::info_proxy_common_list_members::character_data_members::OnlineStatus,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: AccountId"]
  pub account_id: u64,
  #[doc = "source-name: ExtraFlags"]
  pub extra_flags: u32,
  #[doc = "source-name: Sort"]
  pub sort: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: CurrentWorld"]
  pub current_world: u16,
  #[doc = "source-name: HomeWorld"]
  pub home_world: u16,
  #[doc = "source-name: Location"]
  pub location: u16,
  #[doc = "source-name: GrandCompany"]
  pub grand_company: crate::native::client::ui::agent::GrandCompany,
  #[doc = "source-name: ClientLanguage"]
  pub client_language:
    crate::native::client::ui::info::info_proxy_common_list_members::character_data_members::Language,
  #[doc = "source-name: Languages"]
  pub languages: crate::native::client::ui::info::info_proxy_common_list_members::character_data_members::LanguageMask,
  pub __pad_2: [u8; 1],
  #[doc = "source-name: Sex"]
  pub sex: u8,
  #[doc = "source-name: Job"]
  pub job: u8,
  #[doc = "source-name: _name"]
  pub _name: [u8; 32],
  #[doc = "source-name: _FCTag"]
  pub _fc_tag: [u8; 6],
  pub __pad_3: [u8; 8],
  #[doc = "source-name: Index"]
  pub index: *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterIndex,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharacterIndex {
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: HomeWorld"]
  pub home_world: u16,
  pub __tail: [u8; 20]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DisplayGroup(pub i8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DisplayGroup {
  #[doc = "source-name: All"]
  pub const ALL: Self = Self(-1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DisplayGroup {
  #[doc = "source-name: Circle"]
  pub const CIRCLE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DisplayGroup {
  #[doc = "source-name: Club"]
  pub const CLUB: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DisplayGroup {
  #[doc = "source-name: Diamond"]
  pub const DIAMOND: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DisplayGroup {
  #[doc = "source-name: Heart"]
  pub const HEART: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DisplayGroup {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DisplayGroup {
  #[doc = "source-name: Spade"]
  pub const SPADE: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DisplayGroup {
  #[doc = "source-name: Star"]
  pub const STAR: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DisplayGroup {
  #[doc = "source-name: Triangle"]
  pub const TRIANGLE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DisplayGroup {
  pub const fn from_raw(value: i8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Sorting(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Sorting {
  #[doc = "source-name: Alphabetical"]
  pub const ALPHABETICAL: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Sorting {
  #[doc = "source-name: FriendNumber"]
  pub const FRIEND_NUMBER: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Sorting {
  #[doc = "source-name: HomeWorld"]
  pub const HOME_WORLD: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Sorting {
  #[doc = "source-name: Newest"]
  pub const NEWEST: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Sorting {
  #[doc = "source-name: Oldest"]
  pub const OLDEST: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Sorting {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
