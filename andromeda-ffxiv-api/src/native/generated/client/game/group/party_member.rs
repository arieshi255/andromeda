// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PartyMember {
  #[doc = "source-name: StatusManager"]
  pub status_manager: crate::native::client::game::StatusManager,
  #[doc = "source-name: Position"]
  pub position: crate::native::common::math::Vector3,
  #[doc = "source-name: AccountId"]
  pub account_id: u64,
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  #[doc = "source-name: PetEntityId"]
  pub pet_entity_id: u32,
  #[doc = "source-name: CompanionEntityId"]
  pub companion_entity_id: u32,
  #[doc = "source-name: CurrentHP"]
  pub current_hp: u32,
  #[doc = "source-name: MaxHP"]
  pub max_hp: u32,
  #[doc = "source-name: CurrentMP"]
  pub current_mp: u16,
  #[doc = "source-name: MaxMP"]
  pub max_mp: u16,
  #[doc = "source-name: TerritoryType"]
  pub territory_type: u16,
  #[doc = "source-name: HomeWorld"]
  pub home_world: u16,
  #[doc = "source-name: _name"]
  pub _name: [u8; 64],
  pub __pad_0: [u8; 4],
  #[doc = "source-name: NameOverride"]
  pub name_override: *mut crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Sex"]
  pub sex: u8,
  #[doc = "source-name: ClassJob"]
  pub class_job: u8,
  #[doc = "source-name: Level"]
  pub level: u8,
  #[doc = "source-name: DamageShield"]
  pub damage_shield: u8,
  #[doc = "source-name: _contentKeyValueData"]
  pub _content_key_value_data: [crate::native::std::StdPair__uint__uint; 3],
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __tail: [u8; 11]
}
