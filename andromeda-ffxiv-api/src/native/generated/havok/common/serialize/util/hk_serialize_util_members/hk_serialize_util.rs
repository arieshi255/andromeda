// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ErrorDetails {
    #[doc = "source-name: Id"]
    pub id: crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_errordetails_errorid__int,
    pub __pad_0: [u8; 4],
    #[doc = "source-name: DefaultMessage"]
    pub default_message: crate::native::havok::common::base::container::string::hkStringPtr,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LoadOptionBits(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LoadOptionBits {
  #[doc = "source-name: Default"]
  pub const DEFAULT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LoadOptionBits {
  #[doc = "source-name: FailIfVersioning"]
  pub const FAIL_IF_VERSIONING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LoadOptionBits {
  #[doc = "source-name: Forced"]
  pub const FORCED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LoadOptionBits {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LoadOptions {
    #[doc = "source-name: Flags"]
    pub flags: crate::native::havok::common::base::types::hkFlags__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_loadoptionbits__int,
    pub __pad_0: [u8; 4],
    #[doc = "source-name: ClassNameRegistry"]
    pub class_name_registry: *mut crate::native::havok::common::base::reflection::registry::hkClassNameRegistry,
    #[doc = "source-name: TypeInfoRegistry"]
    pub type_info_registry: *mut crate::native::havok::common::base::reflection::registry::hkTypeInfoRegistry,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SaveOptionBits(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SaveOptionBits {
  #[doc = "source-name: Concise"]
  pub const CONCISE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SaveOptionBits {
  #[doc = "source-name: Default"]
  pub const DEFAULT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SaveOptionBits {
  #[doc = "source-name: SerializeIgnoredMembers"]
  pub const SERIALIZE_IGNORED_MEMBERS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SaveOptionBits {
  #[doc = "source-name: TextFormat"]
  pub const TEXT_FORMAT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SaveOptionBits {
  #[doc = "source-name: WriteAttributes"]
  pub const WRITE_ATTRIBUTES: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SaveOptionBits {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SaveOptions {
    #[doc = "source-name: Flags"]
    pub flags: crate::native::havok::common::base::types::hkFlags__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_saveoptionbits__int,
}
