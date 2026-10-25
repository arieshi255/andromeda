// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Meld {
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Type"]
  pub type_: crate::native::client::game::emj::MeldType,
  pub __pad_1: [u8; 12],
  #[doc = "source-name: _tiles"]
  pub _tiles: [u32; 4],
  pub __tail: [u8; 48]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MeldType(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  #[doc = "source-name: AddedQuad"]
  pub const ADDED_QUAD: Self = Self(536870912);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  #[doc = "source-name: Claimed"]
  pub const CLAIMED: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  #[doc = "source-name: ConcealedQuad"]
  pub const CONCEALED_QUAD: Self = Self(1073741824);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  #[doc = "source-name: Open"]
  pub const OPEN: Self = Self(4194304);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  #[doc = "source-name: Pair"]
  pub const PAIR: Self = Self(67108864);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  #[doc = "source-name: Quad"]
  pub const QUAD: Self = Self(268435456);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  #[doc = "source-name: Sequence"]
  pub const SEQUENCE: Self = Self(33554432);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  #[doc = "source-name: Triplet"]
  pub const TRIPLET: Self = Self(134217728);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  #[doc = "source-name: Unknown"]
  pub const UNKNOWN: Self = Self(16777216);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  #[doc = "source-name: WaitKanchan"]
  pub const WAIT_KANCHAN: Self = Self(65536);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  #[doc = "source-name: WaitPenchan"]
  pub const WAIT_PENCHAN: Self = Self(131072);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  #[doc = "source-name: WaitRyanmen"]
  pub const WAIT_RYANMEN: Self = Self(262144);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeldType {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
