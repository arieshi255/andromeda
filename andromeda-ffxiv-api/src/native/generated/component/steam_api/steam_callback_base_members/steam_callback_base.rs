// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SteamCallbackFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamCallbackFlags {
  #[doc = "source-name: GameServer"]
  pub const GAME_SERVER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamCallbackFlags {
  #[doc = "source-name: Registered"]
  pub const REGISTERED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamCallbackFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
