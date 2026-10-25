// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ClientSelectData {
  #[doc = "source-name: Base"]
  pub base: crate::native::application::network::work_definitions::Base,
  #[doc = "source-name: _displayName"]
  pub _display_name: [u8; 32],
  #[doc = "source-name: CurrentClass"]
  pub current_class: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: _classLv"]
  pub _class_lv: [u16; 32],
  #[doc = "source-name: Race"]
  pub race: u8,
  #[doc = "source-name: Tribe"]
  pub tribe: u8,
  #[doc = "source-name: Sex"]
  pub sex: u8,
  #[doc = "source-name: BirthMonth"]
  pub birth_month: u8,
  #[doc = "source-name: Birthday"]
  pub birthday: u8,
  #[doc = "source-name: GuardianDeity"]
  pub guardian_deity: u8,
  #[doc = "source-name: FirstClass"]
  pub first_class: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: ZoneId"]
  pub zone_id: u16,
  #[doc = "source-name: TerritoryType"]
  pub territory_type: u16,
  #[doc = "source-name: ContentFinderCondition"]
  pub content_finder_condition: u16,
  #[doc = "source-name: CustomizeData"]
  pub customize_data: crate::native::client::game::character::CustomizeData,
  pub __pad_2: [u8; 6],
  #[doc = "source-name: ModelMainWeapon"]
  pub model_main_weapon: u64,
  #[doc = "source-name: ModelSubWeapon"]
  pub model_sub_weapon: u64,
  #[doc = "source-name: _modelEquip"]
  pub _model_equip: [u32; 10],
  #[doc = "source-name: _equipStain1"]
  pub _equip_stain1: [u8; 10],
  #[doc = "source-name: _glasses"]
  pub _glasses: [u16; 2],
  pub __pad_3: [u8; 2],
  #[doc = "source-name: AdditionalTimeEndRemake"]
  pub additional_time_end_remake: u32,
  #[doc = "source-name: RemakeFlag"]
  pub remake_flag: u32,
  #[doc = "source-name: ConfigFlags"]
  pub config_flags: crate::native::application::network::work_definitions::ClientSelectDataConfigFlags,
  #[doc = "source-name: VoiceId"]
  pub voice_id: u8,
  #[doc = "source-name: IsNewGame"]
  pub is_new_game: u8,
  #[doc = "source-name: _worldName"]
  pub _world_name: [u8; 32],
  pub __pad_4: [u8; 4],
  #[doc = "source-name: LoginStatus"]
  pub login_status: u64,
  #[doc = "source-name: IsOutTerritory"]
  pub is_out_territory: u8,
  pub __tail: [u8; 39]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ClientSelectDataConfigFlags(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientSelectDataConfigFlags {
  #[doc = "source-name: CloseVisor"]
  pub const CLOSE_VISOR: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientSelectDataConfigFlags {
  #[doc = "source-name: HideHead"]
  pub const HIDE_HEAD: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientSelectDataConfigFlags {
  #[doc = "source-name: HideLegacyMark"]
  pub const HIDE_LEGACY_MARK: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientSelectDataConfigFlags {
  #[doc = "source-name: HideVieraEars"]
  pub const HIDE_VIERA_EARS: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientSelectDataConfigFlags {
  #[doc = "source-name: HideWeapon"]
  pub const HIDE_WEAPON: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientSelectDataConfigFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientSelectDataConfigFlags {
  #[doc = "source-name: StoreCraftedItemsInInventory"]
  pub const STORE_CRAFTED_ITEMS_IN_INVENTORY: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientSelectDataConfigFlags {
  #[doc = "source-name: StoreNewItemsInArmouryChest"]
  pub const STORE_NEW_ITEMS_IN_ARMOURY_CHEST: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientSelectDataConfigFlags {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}
