// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BlendHintEnum(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlendHintEnum {
  #[doc = "source-name: Additive"]
  pub const ADDITIVE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlendHintEnum {
  #[doc = "source-name: AdditiveDeprecated"]
  pub const ADDITIVE_DEPRECATED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlendHintEnum {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlendHintEnum {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(4))]
pub struct DefaultStruct {
  #[doc = "source-name: DefaultOffsets"]
  pub default_offsets: *mut i32,
  pub __pad_0: [u8; 16],
  #[doc = "source-name: BlendHint"]
  pub blend_hint: u8,
  pub __tail: [u8; 3]
}
