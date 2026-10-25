// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ExcelColumnType(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: Bool"]
  pub const BOOL: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: Float32"]
  pub const FLOAT32: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: Int16"]
  pub const INT16: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: Int32"]
  pub const INT32: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: Int64"]
  pub const INT64: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: Int8"]
  pub const INT8: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: PackedBool0"]
  pub const PACKED_BOOL0: Self = Self(25);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: PackedBool1"]
  pub const PACKED_BOOL1: Self = Self(26);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: PackedBool2"]
  pub const PACKED_BOOL2: Self = Self(27);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: PackedBool3"]
  pub const PACKED_BOOL3: Self = Self(28);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: PackedBool4"]
  pub const PACKED_BOOL4: Self = Self(29);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: PackedBool5"]
  pub const PACKED_BOOL5: Self = Self(30);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: PackedBool6"]
  pub const PACKED_BOOL6: Self = Self(31);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: PackedBool7"]
  pub const PACKED_BOOL7: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: String"]
  pub const STRING: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: UInt16"]
  pub const U_INT16: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: UInt32"]
  pub const U_INT32: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: UInt64"]
  pub const U_INT64: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  #[doc = "source-name: UInt8"]
  pub const U_INT8: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelColumnType {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}
