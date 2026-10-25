// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Inspect {
  #[doc = "source-name: IsInspectRequested"]
  pub is_inspect_requested: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: RequestCooldown"]
  pub request_cooldown: f32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  #[doc = "source-name: Type"]
  pub type_: u8,
  pub __pad_2: [u8; 1],
  #[doc = "source-name: WorldId"]
  pub world_id: u16,
  #[doc = "source-name: _name"]
  pub _name: [u8; 64],
  #[doc = "source-name: _onlineId"]
  pub _online_id: [u8; 17],
  pub __pad_3: [u8; 15],
  #[doc = "source-name: Sex"]
  pub sex: u8,
  #[doc = "source-name: ClassJobId"]
  pub class_job_id: u8,
  #[doc = "source-name: Level"]
  pub level: u8,
  #[doc = "source-name: SyncedLevel"]
  pub synced_level: u8,
  #[doc = "source-name: AverageItemLevel"]
  pub average_item_level: u16,
  #[doc = "source-name: TitleId"]
  pub title_id: u16,
  #[doc = "source-name: GrandCompanyIndex"]
  pub grand_company_index: u8,
  #[doc = "source-name: GrandCompanyRank"]
  pub grand_company_rank: u8,
  #[doc = "source-name: CustomizeData"]
  pub customize_data: crate::native::client::game::character::CustomizeData,
  #[doc = "source-name: BuddyEquipTop"]
  pub buddy_equip_top: u8,
  #[doc = "source-name: BuddyEquipBody"]
  pub buddy_equip_body: u8,
  #[doc = "source-name: BuddyEquipLegs"]
  pub buddy_equip_legs: u8,
  pub __pad_4: [u8; 5],
  #[doc = "source-name: _weaponModelIds"]
  pub _weapon_model_ids: [crate::native::client::game::character::WeaponModelId; 2],
  #[doc = "source-name: _equipmentModelIds"]
  pub _equipment_model_ids: [crate::native::client::game::character::EquipmentModelId; 10],
  #[doc = "source-name: _glassesIds"]
  pub _glasses_ids: [u16; 2],
  #[doc = "source-name: _baseParams"]
  pub _base_params: [u32; 74],
  #[doc = "source-name: UnkWord22C"]
  pub unk_word22c: i16,
  #[doc = "source-name: GearVisibilityFlag"]
  pub gear_visibility_flag: crate::native::client::game::ui::InspectGearVisibilityFlag,
  pub __pad_5: [u8; 1],
  #[doc = "source-name: FreeCompanyCrestData"]
  pub free_company_crest_data: crate::native::client::ui::agent::CrestData,
  #[doc = "source-name: FreeCompanyCrestBitfield"]
  pub free_company_crest_bitfield: u8,
  #[doc = "source-name: _buddyOwnerName"]
  pub _buddy_owner_name: [u8; 64],
  #[doc = "source-name: BuddyRank"]
  pub buddy_rank: u8,
  #[doc = "source-name: BuddyStain"]
  pub buddy_stain: u8,
  #[doc = "source-name: BuddyDefenderLevel"]
  pub buddy_defender_level: u8,
  #[doc = "source-name: BuddyAttackerLevel"]
  pub buddy_attacker_level: u8,
  #[doc = "source-name: BuddyHealerLevel"]
  pub buddy_healer_level: u8,
  pub __pad_6: [u8; 6],
  #[doc = "source-name: _contentKeyValueData"]
  pub _content_key_value_data: [crate::native::std::StdPair__uint__uint; 3],
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct InspectGearVisibilityFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InspectGearVisibilityFlag {
  #[doc = "source-name: HeadgearHidden"]
  pub const HEADGEAR_HIDDEN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InspectGearVisibilityFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InspectGearVisibilityFlag {
  #[doc = "source-name: VisorClosed"]
  pub const VISOR_CLOSED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InspectGearVisibilityFlag {
  #[doc = "source-name: WeaponHidden"]
  pub const WEAPON_HIDDEN: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InspectGearVisibilityFlag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
