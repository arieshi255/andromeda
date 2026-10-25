// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ErrorId(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ErrorId {
  #[doc = "source-name: DeprecatedNotInitialized"]
  pub const DEPRECATED_NOT_INITIALIZED: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ErrorId {
  #[doc = "source-name: LoadFailed"]
  pub const LOAD_FAILED: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ErrorId {
  #[doc = "source-name: MaxId"]
  pub const MAX_ID: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ErrorId {
  #[doc = "source-name: NonHeapObject"]
  pub const NON_HEAP_OBJECT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ErrorId {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ErrorId {
  #[doc = "source-name: PackfilePlatform"]
  pub const PACKFILE_PLATFORM: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ErrorId {
  #[doc = "source-name: ReadFailed"]
  pub const READ_FAILED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ErrorId {
  #[doc = "source-name: UnsupportedFormat"]
  pub const UNSUPPORTED_FORMAT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ErrorId {
  #[doc = "source-name: VersioningFailed"]
  pub const VERSIONING_FAILED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ErrorId {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
