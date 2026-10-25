// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct hkArrayFlags(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkArrayFlags {
  #[doc = "source-name: AllocatedFromSpu"]
  pub const ALLOCATED_FROM_SPU: Self = Self(1073741824);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkArrayFlags {
  #[doc = "source-name: CapacityMask"]
  pub const CAPACITY_MASK: Self = Self(1073741823);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkArrayFlags {
  #[doc = "source-name: DontDeallocate"]
  pub const DONT_DEALLOCATE: Self = Self(2147483648);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkArrayFlags {
  #[doc = "source-name: FlagMask"]
  pub const FLAG_MASK: Self = Self(3221225472);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkArrayFlags {
  #[doc = "source-name: ForceSigned"]
  pub const FORCE_SIGNED: Self = Self(4294967295);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkArrayFlags {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
