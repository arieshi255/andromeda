// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ModelType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelType {
  #[doc = "source-name: DemiHuman"]
  pub const DEMI_HUMAN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelType {
  #[doc = "source-name: Human"]
  pub const HUMAN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelType {
  #[doc = "source-name: Monster"]
  pub const MONSTER: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelType {
  #[doc = "source-name: Weapon"]
  pub const WEAPON: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SkeletonAnimationContainer {
    #[doc = "source-name: PartialSkeleton"]
    pub partial_skeleton: *mut crate::native::client::system::resource::handle::SkeletonResourceHandle,
    #[doc = "source-name: PapVector1"]
    pub pap_vector1: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle,
    #[doc = "source-name: PapVector2"]
    pub pap_vector2: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle,
    #[doc = "source-name: PapVector3"]
    pub pap_vector3: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle,
    pub __pad_0: [u8; 168],
    #[doc = "source-name: AnimationExchangeTable"]
    pub animation_exchange_table: *mut crate::native::client::system::resource::handle::ResourceHandle,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SlotStagingArea {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ModelResourceHandle"]
  pub model_resource_handle: *mut crate::native::client::system::resource::handle::ModelResourceHandle,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: _materialResourceHandles"]
  pub _material_resource_handles:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_materialresourcehandle;
      10],
  #[doc = "source-name: SkinMaterialResourceHandle"]
  pub skin_material_resource_handle: *mut crate::native::client::system::resource::handle::MaterialResourceHandle,
  pub __pad_2: [u8; 96],
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::graphics::scene::character_base_members::StagingAreaFlags,
  pub __tail: [u8; 12]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct StagingAreaFlags(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StagingAreaFlags {
  #[doc = "source-name: HasMaterials"]
  pub const HAS_MATERIALS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StagingAreaFlags {
  #[doc = "source-name: HasModel"]
  pub const HAS_MODEL: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StagingAreaFlags {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct StateFlag(pub u64);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StateFlag {
  #[doc = "source-name: HasUmbrella"]
  pub const HAS_UMBRELLA: Self = Self(65536);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StateFlag {
  #[doc = "source-name: ReaperEyes"]
  pub const REAPER_EYES: Self = Self(16777216);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StateFlag {
  #[doc = "source-name: ShadowsDisabled"]
  pub const SHADOWS_DISABLED: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StateFlag {
  #[doc = "source-name: Stealth"]
  pub const STEALTH: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StateFlag {
  #[doc = "source-name: VieraEarsChanging"]
  pub const VIERA_EARS_CHANGING: Self = Self(4294967296);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StateFlag {
  #[doc = "source-name: VieraEarsHidden"]
  pub const VIERA_EARS_HIDDEN: Self = Self(2147483648);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StateFlag {
  #[doc = "source-name: VisorChanging"]
  pub const VISOR_CHANGING: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StateFlag {
  #[doc = "source-name: VisorToggled"]
  pub const VISOR_TOGGLED: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StateFlag {
  pub const fn from_raw(value: u64) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u64 {
    self.0
  }
}
