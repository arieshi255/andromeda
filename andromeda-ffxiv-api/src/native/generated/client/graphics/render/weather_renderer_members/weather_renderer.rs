// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WeatherType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeatherType {
  #[doc = "source-name: Dust"]
  pub const DUST: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeatherType {
  #[doc = "source-name: Rain"]
  pub const RAIN: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeatherType {
  #[doc = "source-name: Snow"]
  pub const SNOW: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeatherType {
  #[doc = "source-name: Unk3"]
  pub const UNK3: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeatherType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
