// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct hkJobSpuType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobSpuType {
  #[doc = "source-name: Disabled"]
  pub const DISABLED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobSpuType {
  #[doc = "source-name: Enabled"]
  pub const ENABLED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobSpuType {
  #[doc = "source-name: Invalid"]
  pub const INVALID: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobSpuType {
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
pub struct hkJobType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: AnimationMapping"]
  pub const ANIMATION_MAPPING: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: AnimationSampleAndBlend"]
  pub const ANIMATION_SAMPLE_AND_BLEND: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: AnimationSampleAndCombine"]
  pub const ANIMATION_SAMPLE_AND_COMBINE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: Behavior"]
  pub const BEHAVIOR: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: CharacterProxy"]
  pub const CHARACTER_PROXY: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: Cloth"]
  pub const CLOTH: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: Collide"]
  pub const COLLIDE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: CollideStaticCompound"]
  pub const COLLIDE_STATIC_COMPOUND: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: CollisionQuery"]
  pub const COLLISION_QUERY: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: Destruction"]
  pub const DESTRUCTION: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: Dynamics"]
  pub const DYNAMICS: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: HavokMax"]
  pub const HAVOK_MAX: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: Max"]
  pub const MAX: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: RayCastQuery"]
  pub const RAY_CAST_QUERY: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: UnitTest"]
  pub const UNIT_TEST: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: User0"]
  pub const USER0: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  #[doc = "source-name: Vehicle"]
  pub const VEHICLE: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkJobType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
