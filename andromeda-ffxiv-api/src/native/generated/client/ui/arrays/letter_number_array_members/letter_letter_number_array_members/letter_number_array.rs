// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LetterLetterMessageStatus(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterMessageStatus {
  #[doc = "source-name: FromFriendRead"]
  pub const FROM_FRIEND_READ: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterMessageStatus {
  #[doc = "source-name: FromFriendReadButIgnored"]
  pub const FROM_FRIEND_READ_BUT_IGNORED: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterMessageStatus {
  #[doc = "source-name: FromFriendUnread"]
  pub const FROM_FRIEND_UNREAD: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterMessageStatus {
  #[doc = "source-name: FromGMRead"]
  pub const FROM_GM_READ: Self = Self(33);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterMessageStatus {
  #[doc = "source-name: FromGMReadButIgnored"]
  pub const FROM_GM_READ_BUT_IGNORED: Self = Self(35);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterMessageStatus {
  #[doc = "source-name: FromGMUnread"]
  pub const FROM_GM_UNREAD: Self = Self(34);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterMessageStatus {
  #[doc = "source-name: FromStoreRead"]
  pub const FROM_STORE_READ: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterMessageStatus {
  #[doc = "source-name: FromStoreReadButIgnored"]
  pub const FROM_STORE_READ_BUT_IGNORED: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterMessageStatus {
  #[doc = "source-name: FromStoreUnread"]
  pub const FROM_STORE_UNREAD: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterMessageStatus {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
