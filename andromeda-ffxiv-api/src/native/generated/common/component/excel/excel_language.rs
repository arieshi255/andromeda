// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ExcelLanguage(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelLanguage {
  #[doc = "source-name: ChineseSimplified"]
  pub const CHINESE_SIMPLIFIED: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelLanguage {
  #[doc = "source-name: ChineseTraditional"]
  pub const CHINESE_TRADITIONAL: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelLanguage {
  #[doc = "source-name: ChineseTraditional2"]
  pub const CHINESE_TRADITIONAL2: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelLanguage {
  #[doc = "source-name: English"]
  pub const ENGLISH: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelLanguage {
  #[doc = "source-name: French"]
  pub const FRENCH: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelLanguage {
  #[doc = "source-name: German"]
  pub const GERMAN: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelLanguage {
  #[doc = "source-name: Japanese"]
  pub const JAPANESE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelLanguage {
  #[doc = "source-name: Korean"]
  pub const KOREAN: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelLanguage {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelLanguage {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
