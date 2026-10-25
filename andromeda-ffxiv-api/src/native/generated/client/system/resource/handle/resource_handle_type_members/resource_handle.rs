// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct HandleCategory(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: Bg"]
  pub const BG: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: BgCommon"]
  pub const BG_COMMON: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: Chara"]
  pub const CHARA: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: Common"]
  pub const COMMON: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: Cut"]
  pub const CUT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: Debug"]
  pub const DEBUG: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: Exd"]
  pub const EXD: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: GameScript"]
  pub const GAME_SCRIPT: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: MaxCount"]
  pub const MAX_COUNT: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: Music"]
  pub const MUSIC: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: Shader"]
  pub const SHADER: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: Sound"]
  pub const SOUND: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: SqpackTest"]
  pub const SQPACK_TEST: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: Ui"]
  pub const UI: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: UiScript"]
  pub const UI_SCRIPT: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  #[doc = "source-name: Vfx"]
  pub const VFX: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HandleCategory {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}
