// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FileMode(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileMode {
  #[doc = "source-name: AppendFile"]
  pub const APPEND_FILE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileMode {
  #[doc = "source-name: GetSize"]
  pub const GET_SIZE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileMode {
  #[doc = "source-name: LoadFileResource"]
  pub const LOAD_FILE_RESOURCE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileMode {
  #[doc = "source-name: LoadIndexResource"]
  pub const LOAD_INDEX_RESOURCE: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileMode {
  #[doc = "source-name: LoadSqPackResource"]
  pub const LOAD_SQ_PACK_RESOURCE: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileMode {
  #[doc = "source-name: LoadUnpackedResource"]
  pub const LOAD_UNPACKED_RESOURCE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileMode {
  #[doc = "source-name: Seek"]
  pub const SEEK: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileMode {
  #[doc = "source-name: WriteFile"]
  pub const WRITE_FILE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileMode {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
