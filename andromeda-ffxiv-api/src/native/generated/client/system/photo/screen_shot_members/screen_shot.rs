// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ScreenShotResultCode(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShotResultCode {
  #[doc = "source-name: NoDiskSpace"]
  pub const NO_DISK_SPACE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShotResultCode {
  #[doc = "source-name: Success"]
  pub const SUCCESS: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShotResultCode {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TargetFileFormat(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetFileFormat {
  #[doc = "source-name: Bmp"]
  pub const BMP: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetFileFormat {
  #[doc = "source-name: Dds"]
  pub const DDS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetFileFormat {
  #[doc = "source-name: Jpg"]
  pub const JPG: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetFileFormat {
  #[doc = "source-name: Png"]
  pub const PNG: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetFileFormat {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
