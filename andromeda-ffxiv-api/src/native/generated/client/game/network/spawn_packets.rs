// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CommonSpawnData {
  #[doc = "source-name: TargetId"]
  pub target_id: crate::native::client::game::object::GameObjectId,
  #[doc = "source-name: FreeCompanyCrestData"]
  pub free_company_crest_data: crate::native::client::ui::agent::CrestData,
  #[doc = "source-name: MainhandWeaponModel"]
  pub mainhand_weapon_model: crate::native::client::game::character::WeaponModelId,
  #[doc = "source-name: OffhandWeaponModel"]
  pub offhand_weapon_model: crate::native::client::game::character::WeaponModelId,
  #[doc = "source-name: CraftToolModel"]
  pub craft_tool_model: crate::native::client::game::character::WeaponModelId,
  #[doc = "source-name: CombatTaggerId"]
  pub combat_tagger_id: crate::native::client::game::object::GameObjectId,
  #[doc = "source-name: BaseId"]
  pub base_id: u32,
  #[doc = "source-name: NameId"]
  pub name_id: u32,
  #[doc = "source-name: LayoutId"]
  pub layout_id: u32,
  #[doc = "source-name: ObjectType"]
  pub object_type: u32,
  #[doc = "source-name: EventId"]
  pub event_id: u32,
  #[doc = "source-name: OwnerId"]
  pub owner_id: u32,
  #[doc = "source-name: TetherTargetId"]
  pub tether_target_id: u32,
  #[doc = "source-name: MaxHealthPoints"]
  pub max_health_points: u32,
  #[doc = "source-name: HealthPoints"]
  pub health_points: u32,
  #[doc = "source-name: DisplayFlags"]
  pub display_flags: u32,
  #[doc = "source-name: FateId"]
  pub fate_id: u16,
  #[doc = "source-name: MaxResourcePoints"]
  pub max_resource_points: u16,
  #[doc = "source-name: ResourcePoints"]
  pub resource_points: u16,
  #[doc = "source-name: Behavior"]
  pub behavior: u16,
  #[doc = "source-name: ModelChara"]
  pub model_chara: u16,
  #[doc = "source-name: Rotation"]
  pub rotation: u16,
  #[doc = "source-name: MountId"]
  pub mount_id: u16,
  #[doc = "source-name: CompanionId"]
  pub companion_id: u16,
  #[doc = "source-name: FollowMountId"]
  pub follow_mount_id: u16,
  #[doc = "source-name: OrnamentId"]
  pub ornament_id: u16,
  #[doc = "source-name: TetherId"]
  pub tether_id: u16,
  #[doc = "source-name: SpawnIndex"]
  pub spawn_index: u8,
  #[doc = "source-name: CharacterMode"]
  pub character_mode: crate::native::client::game::character::CharacterModes,
  #[doc = "source-name: ModeParam"]
  pub mode_param: u8,
  #[doc = "source-name: ObjectKind"]
  pub object_kind: crate::native::client::game::object::ObjectKind,
  #[doc = "source-name: SubKind"]
  pub sub_kind: u8,
  #[doc = "source-name: VoiceId"]
  pub voice_id: u8,
  #[doc = "source-name: FreeCompanyCrestBitfield"]
  pub free_company_crest_bitfield: u8,
  #[doc = "source-name: Battalion"]
  pub battalion: u8,
  #[doc = "source-name: Level"]
  pub level: u8,
  #[doc = "source-name: ClassJobId"]
  pub class_job_id: u8,
  #[doc = "source-name: EventState"]
  pub event_state: u8,
  #[doc = "source-name: IsHidden"]
  pub is_hidden: u8,
  #[doc = "source-name: CombatTagType"]
  pub combat_tag_type: u8,
  #[doc = "source-name: BuddyEquipHead"]
  pub buddy_equip_head: u8,
  #[doc = "source-name: BuddyEquipChest"]
  pub buddy_equip_chest: u8,
  #[doc = "source-name: BuddyEquipFeet"]
  pub buddy_equip_feet: u8,
  #[doc = "source-name: BuddyStain"]
  pub buddy_stain: u8,
  #[doc = "source-name: StatusLoopVfxId"]
  pub status_loop_vfx_id: u8,
  #[doc = "source-name: ForayRank"]
  pub foray_rank: u8,
  #[doc = "source-name: ForayElement"]
  pub foray_element: u8,
  #[doc = "source-name: ModelScaleId"]
  pub model_scale_id: u8,
  #[doc = "source-name: ModelState"]
  pub model_state: u8,
  #[doc = "source-name: ModelAttributeFlags"]
  pub model_attribute_flags: u8,
  #[doc = "source-name: AnimationState"]
  pub animation_state: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: _statusEffects"]
  pub _status_effects: [crate::native::client::game::network::common_spawn_data_members::StatusEffect; 30],
  #[doc = "source-name: Position"]
  pub position: crate::native::interop::framework::Vector3,
  #[doc = "source-name: _equipmentModelIds"]
  pub _equipment_model_ids: [crate::native::client::game::character::LegacyEquipmentModelId; 10],
  #[doc = "source-name: _modelStain2Ids"]
  pub _model_stain2_ids: [u8; 10],
  #[doc = "source-name: _glassesIds"]
  pub _glasses_ids: [u16; 2],
  #[doc = "source-name: _name"]
  pub _name: [u8; 32],
  #[doc = "source-name: CustomizeData"]
  pub customize_data: crate::native::client::game::character::CustomizeData,
  #[doc = "source-name: _freeCompanyTag"]
  pub _free_company_tag: [u8; 6],
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SpawnNpcPacket {
  pub __storage: [u8; 656]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: CharacterDataFlags"]
  pub const CHARACTER_DATA_FLAGS_OFFSET: usize = 8;
  #[doc = "source-name: CharacterDataFlags"]
  pub unsafe fn character_data_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_DATA_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: CharacterDataFlags"]
  pub unsafe fn set_character_data_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARACTER_DATA_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: CharacterDataIcon"]
  pub const CHARACTER_DATA_ICON_OFFSET: usize = 9;
  #[doc = "source-name: CharacterDataIcon"]
  pub unsafe fn character_data_icon(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_DATA_ICON_OFFSET).cast())
  }
  #[doc = "source-name: CharacterDataIcon"]
  pub unsafe fn set_character_data_icon(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHARACTER_DATA_ICON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: Common"]
  pub const COMMON_OFFSET: usize = 16;
  #[doc = "source-name: Common"]
  pub unsafe fn common(&self) -> crate::native::client::game::network::CommonSpawnData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMMON_OFFSET).cast())
  }
  #[doc = "source-name: Common"]
  pub unsafe fn set_common(&mut self, value: crate::native::client::game::network::CommonSpawnData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COMMON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: EventNpcInstanceId"]
  pub const EVENT_NPC_INSTANCE_ID_OFFSET: usize = 4;
  #[doc = "source-name: EventNpcInstanceId"]
  pub unsafe fn event_npc_instance_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_NPC_INSTANCE_ID_OFFSET).cast())
  }
  #[doc = "source-name: EventNpcInstanceId"]
  pub unsafe fn set_event_npc_instance_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EVENT_NPC_INSTANCE_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: GimmickId"]
  pub const GIMMICK_ID_OFFSET: usize = 0;
  #[doc = "source-name: GimmickId"]
  pub unsafe fn gimmick_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GIMMICK_ID_OFFSET).cast())
  }
  #[doc = "source-name: GimmickId"]
  pub unsafe fn set_gimmick_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GIMMICK_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: LinkFamily"]
  pub const LINK_FAMILY_OFFSET: usize = 12;
  #[doc = "source-name: LinkFamily"]
  pub unsafe fn link_family(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINK_FAMILY_OFFSET).cast())
  }
  #[doc = "source-name: LinkFamily"]
  pub unsafe fn set_link_family(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LINK_FAMILY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: LinkRange"]
  pub const LINK_RANGE_OFFSET: usize = 13;
  #[doc = "source-name: LinkRange"]
  pub unsafe fn link_range(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINK_RANGE_OFFSET).cast())
  }
  #[doc = "source-name: LinkRange"]
  pub unsafe fn set_link_range(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LINK_RANGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: MaxLinks"]
  pub const MAX_LINKS_OFFSET: usize = 11;
  #[doc = "source-name: MaxLinks"]
  pub unsafe fn max_links(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_LINKS_OFFSET).cast())
  }
  #[doc = "source-name: MaxLinks"]
  pub unsafe fn set_max_links(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_LINKS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: Unk288"]
  pub const UNK288_OFFSET: usize = 648;
  #[doc = "source-name: Unk288"]
  pub unsafe fn unk288(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK288_OFFSET).cast())
  }
  #[doc = "source-name: Unk288"]
  pub unsafe fn set_unk288(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK288_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: Unk289"]
  pub const UNK289_OFFSET: usize = 649;
  #[doc = "source-name: Unk289"]
  pub unsafe fn unk289(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK289_OFFSET).cast())
  }
  #[doc = "source-name: Unk289"]
  pub unsafe fn set_unk289(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK289_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: Unk28A"]
  pub const UNK28A_OFFSET: usize = 650;
  #[doc = "source-name: Unk28A"]
  pub unsafe fn unk28a(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK28A_OFFSET).cast())
  }
  #[doc = "source-name: Unk28A"]
  pub unsafe fn set_unk28a(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK28A_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: UnkA"]
  pub const UNK_A_OFFSET: usize = 10;
  #[doc = "source-name: UnkA"]
  pub unsafe fn unk_a(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_A_OFFSET).cast())
  }
  #[doc = "source-name: UnkA"]
  pub unsafe fn set_unk_a(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_A_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: UnkE"]
  pub const UNK_E_OFFSET: usize = 14;
  #[doc = "source-name: UnkE"]
  pub unsafe fn unk_e(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_E_OFFSET).cast())
  }
  #[doc = "source-name: UnkE"]
  pub unsafe fn set_unk_e(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_E_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnNpcPacket {
  #[doc = "source-name: UnkF"]
  pub const UNK_F_OFFSET: usize = 15;
  #[doc = "source-name: UnkF"]
  pub unsafe fn unk_f(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_F_OFFSET).cast())
  }
  #[doc = "source-name: UnkF"]
  pub unsafe fn set_unk_f(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_F_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SpawnObjectPacket {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: Arg1"]
  pub const ARG1_OFFSET: usize = 44;
  #[doc = "source-name: Arg1"]
  pub unsafe fn arg1(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARG1_OFFSET).cast())
  }
  #[doc = "source-name: Arg1"]
  pub unsafe fn set_arg1(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ARG1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: Arg2"]
  pub const ARG2_OFFSET: usize = 48;
  #[doc = "source-name: Arg2"]
  pub unsafe fn arg2(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARG2_OFFSET).cast())
  }
  #[doc = "source-name: Arg2"]
  pub unsafe fn set_arg2(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ARG2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: BaseId"]
  pub const BASE_ID_OFFSET: usize = 4;
  #[doc = "source-name: BaseId"]
  pub unsafe fn base_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BASE_ID_OFFSET).cast())
  }
  #[doc = "source-name: BaseId"]
  pub unsafe fn set_base_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BASE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: EntityId"]
  pub const ENTITY_ID_OFFSET: usize = 8;
  #[doc = "source-name: EntityId"]
  pub unsafe fn entity_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: EntityId"]
  pub unsafe fn set_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENTITY_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: EventId"]
  pub const EVENT_ID_OFFSET: usize = 16;
  #[doc = "source-name: EventId"]
  pub unsafe fn event_id(&self) -> crate::native::client::game::event::EventId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: EventId"]
  pub unsafe fn set_event_id(&mut self, value: crate::native::client::game::event::EventId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: EventState"]
  pub const EVENT_STATE_OFFSET: usize = 38;
  #[doc = "source-name: EventState"]
  pub unsafe fn event_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_STATE_OFFSET).cast())
  }
  #[doc = "source-name: EventState"]
  pub unsafe fn set_event_state(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: FateId"]
  pub const FATE_ID_OFFSET: usize = 36;
  #[doc = "source-name: FateId"]
  pub unsafe fn fate_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FATE_ID_OFFSET).cast())
  }
  #[doc = "source-name: FateId"]
  pub unsafe fn set_fate_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FATE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: GimmickId"]
  pub const GIMMICK_ID_OFFSET: usize = 24;
  #[doc = "source-name: GimmickId"]
  pub unsafe fn gimmick_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GIMMICK_ID_OFFSET).cast())
  }
  #[doc = "source-name: GimmickId"]
  pub unsafe fn set_gimmick_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GIMMICK_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: IsHidden"]
  pub const IS_HIDDEN_OFFSET: usize = 3;
  #[doc = "source-name: IsHidden"]
  pub unsafe fn is_hidden(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_HIDDEN_OFFSET).cast())
  }
  #[doc = "source-name: IsHidden"]
  pub unsafe fn set_is_hidden(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_HIDDEN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: IsTargetable"]
  pub const IS_TARGETABLE_OFFSET: usize = 2;
  #[doc = "source-name: IsTargetable"]
  pub unsafe fn is_targetable(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_TARGETABLE_OFFSET).cast())
  }
  #[doc = "source-name: IsTargetable"]
  pub unsafe fn set_is_targetable(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_TARGETABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: LayoutId"]
  pub const LAYOUT_ID_OFFSET: usize = 12;
  #[doc = "source-name: LayoutId"]
  pub unsafe fn layout_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAYOUT_ID_OFFSET).cast())
  }
  #[doc = "source-name: LayoutId"]
  pub unsafe fn set_layout_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LAYOUT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: ObjectIndex"]
  pub const OBJECT_INDEX_OFFSET: usize = 0;
  #[doc = "source-name: ObjectIndex"]
  pub unsafe fn object_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ObjectIndex"]
  pub unsafe fn set_object_index(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: ObjectKind"]
  pub const OBJECT_KIND_OFFSET: usize = 1;
  #[doc = "source-name: ObjectKind"]
  pub unsafe fn object_kind(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_KIND_OFFSET).cast())
  }
  #[doc = "source-name: ObjectKind"]
  pub unsafe fn set_object_kind(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_KIND_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: OwnerId"]
  pub const OWNER_ID_OFFSET: usize = 20;
  #[doc = "source-name: OwnerId"]
  pub unsafe fn owner_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_ID_OFFSET).cast())
  }
  #[doc = "source-name: OwnerId"]
  pub unsafe fn set_owner_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OWNER_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: PositionX"]
  pub const POSITION_X_OFFSET: usize = 52;
  #[doc = "source-name: PositionX"]
  pub unsafe fn position_x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POSITION_X_OFFSET).cast())
  }
  #[doc = "source-name: PositionX"]
  pub unsafe fn set_position_x(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POSITION_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: PositionY"]
  pub const POSITION_Y_OFFSET: usize = 56;
  #[doc = "source-name: PositionY"]
  pub unsafe fn position_y(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POSITION_Y_OFFSET).cast())
  }
  #[doc = "source-name: PositionY"]
  pub unsafe fn set_position_y(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POSITION_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: PositionZ"]
  pub const POSITION_Z_OFFSET: usize = 60;
  #[doc = "source-name: PositionZ"]
  pub unsafe fn position_z(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POSITION_Z_OFFSET).cast())
  }
  #[doc = "source-name: PositionZ"]
  pub unsafe fn set_position_z(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POSITION_Z_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: Radius"]
  pub const RADIUS_OFFSET: usize = 28;
  #[doc = "source-name: Radius"]
  pub unsafe fn radius(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RADIUS_OFFSET).cast())
  }
  #[doc = "source-name: Radius"]
  pub unsafe fn set_radius(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RADIUS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: Rotation"]
  pub const ROTATION_OFFSET: usize = 34;
  #[doc = "source-name: Rotation"]
  pub unsafe fn rotation(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: Rotation"]
  pub unsafe fn set_rotation(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROTATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: TargetableStatus"]
  pub const TARGETABLE_STATUS_OFFSET: usize = 2;
  #[doc = "source-name: TargetableStatus"]
  pub unsafe fn targetable_status(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGETABLE_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: TargetableStatus"]
  pub unsafe fn set_targetable_status(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGETABLE_STATUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnObjectPacket {
  #[doc = "source-name: Visibility"]
  pub const VISIBILITY_OFFSET: usize = 3;
  #[doc = "source-name: Visibility"]
  pub unsafe fn visibility(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VISIBILITY_OFFSET).cast())
  }
  #[doc = "source-name: Visibility"]
  pub unsafe fn set_visibility(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VISIBILITY_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SpawnPlayerPacket {
  pub __storage: [u8; 664]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnPlayerPacket {
  #[doc = "source-name: AccountId"]
  pub const ACCOUNT_ID_OFFSET: usize = 0;
  #[doc = "source-name: AccountId"]
  pub unsafe fn account_id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACCOUNT_ID_OFFSET).cast())
  }
  #[doc = "source-name: AccountId"]
  pub unsafe fn set_account_id(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACCOUNT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnPlayerPacket {
  #[doc = "source-name: Common"]
  pub const COMMON_OFFSET: usize = 32;
  #[doc = "source-name: Common"]
  pub unsafe fn common(&self) -> crate::native::client::game::network::CommonSpawnData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMMON_OFFSET).cast())
  }
  #[doc = "source-name: Common"]
  pub unsafe fn set_common(&mut self, value: crate::native::client::game::network::CommonSpawnData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COMMON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnPlayerPacket {
  #[doc = "source-name: ContentId"]
  pub const CONTENT_ID_OFFSET: usize = 8;
  #[doc = "source-name: ContentId"]
  pub unsafe fn content_id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ContentId"]
  pub unsafe fn set_content_id(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTENT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnPlayerPacket {
  #[doc = "source-name: CurrentWorldId"]
  pub const CURRENT_WORLD_ID_OFFSET: usize = 20;
  #[doc = "source-name: CurrentWorldId"]
  pub unsafe fn current_world_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_WORLD_ID_OFFSET).cast())
  }
  #[doc = "source-name: CurrentWorldId"]
  pub unsafe fn set_current_world_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_WORLD_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnPlayerPacket {
  #[doc = "source-name: GMRank"]
  pub const GM_RANK_OFFSET: usize = 24;
  #[doc = "source-name: GMRank"]
  pub unsafe fn gm_rank(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GM_RANK_OFFSET).cast())
  }
  #[doc = "source-name: GMRank"]
  pub unsafe fn set_gm_rank(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GM_RANK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnPlayerPacket {
  #[doc = "source-name: HomeWorldId"]
  pub const HOME_WORLD_ID_OFFSET: usize = 22;
  #[doc = "source-name: HomeWorldId"]
  pub unsafe fn home_world_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOME_WORLD_ID_OFFSET).cast())
  }
  #[doc = "source-name: HomeWorldId"]
  pub unsafe fn set_home_world_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOME_WORLD_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnPlayerPacket {
  #[doc = "source-name: OnlineStatus"]
  pub const ONLINE_STATUS_OFFSET: usize = 27;
  #[doc = "source-name: OnlineStatus"]
  pub unsafe fn online_status(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ONLINE_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: OnlineStatus"]
  pub unsafe fn set_online_status(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ONLINE_STATUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnPlayerPacket {
  #[doc = "source-name: Pose"]
  pub const POSE_OFFSET: usize = 28;
  #[doc = "source-name: Pose"]
  pub unsafe fn pose(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POSE_OFFSET).cast())
  }
  #[doc = "source-name: Pose"]
  pub unsafe fn set_pose(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POSE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnPlayerPacket {
  #[doc = "source-name: TimelineBaseOverride"]
  pub const TIMELINE_BASE_OVERRIDE_OFFSET: usize = 18;
  #[doc = "source-name: TimelineBaseOverride"]
  pub unsafe fn timeline_base_override(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIMELINE_BASE_OVERRIDE_OFFSET).cast())
  }
  #[doc = "source-name: TimelineBaseOverride"]
  pub unsafe fn set_timeline_base_override(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TIMELINE_BASE_OVERRIDE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnPlayerPacket {
  #[doc = "source-name: TitleId"]
  pub const TITLE_ID_OFFSET: usize = 16;
  #[doc = "source-name: TitleId"]
  pub unsafe fn title_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TITLE_ID_OFFSET).cast())
  }
  #[doc = "source-name: TitleId"]
  pub unsafe fn set_title_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TITLE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnPlayerPacket {
  #[doc = "source-name: Unk19"]
  pub const UNK19_OFFSET: usize = 25;
  #[doc = "source-name: Unk19"]
  pub unsafe fn unk19(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK19_OFFSET).cast())
  }
  #[doc = "source-name: Unk19"]
  pub unsafe fn set_unk19(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK19_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnPlayerPacket {
  #[doc = "source-name: Unk1D"]
  pub const UNK1D_OFFSET: usize = 29;
  #[doc = "source-name: Unk1D"]
  pub unsafe fn unk1d(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1D_OFFSET).cast())
  }
  #[doc = "source-name: Unk1D"]
  pub unsafe fn set_unk1d(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1D_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnPlayerPacket {
  #[doc = "source-name: Unk1F"]
  pub const UNK1F_OFFSET: usize = 31;
  #[doc = "source-name: Unk1F"]
  pub unsafe fn unk1f(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1F_OFFSET).cast())
  }
  #[doc = "source-name: Unk1F"]
  pub unsafe fn set_unk1f(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1F_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SpawnTreasurePacket {
  pub __storage: [u8; 112]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: BaseId"]
  pub const BASE_ID_OFFSET: usize = 0;
  #[doc = "source-name: BaseId"]
  pub unsafe fn base_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BASE_ID_OFFSET).cast())
  }
  #[doc = "source-name: BaseId"]
  pub unsafe fn set_base_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BASE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: ClaimTime"]
  pub const CLAIM_TIME_OFFSET: usize = 28;
  #[doc = "source-name: ClaimTime"]
  pub unsafe fn claim_time(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLAIM_TIME_OFFSET).cast())
  }
  #[doc = "source-name: ClaimTime"]
  pub unsafe fn set_claim_time(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLAIM_TIME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: CofferKind"]
  pub const COFFER_KIND_OFFSET: usize = 17;
  #[doc = "source-name: CofferKind"]
  pub unsafe fn coffer_kind(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COFFER_KIND_OFFSET).cast())
  }
  #[doc = "source-name: CofferKind"]
  pub unsafe fn set_coffer_kind(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COFFER_KIND_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: CountdownStartTime"]
  pub const COUNTDOWN_START_TIME_OFFSET: usize = 24;
  #[doc = "source-name: CountdownStartTime"]
  pub unsafe fn countdown_start_time(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COUNTDOWN_START_TIME_OFFSET).cast())
  }
  #[doc = "source-name: CountdownStartTime"]
  pub unsafe fn set_countdown_start_time(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COUNTDOWN_START_TIME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: CountdownTime"]
  pub const COUNTDOWN_TIME_OFFSET: usize = 20;
  #[doc = "source-name: CountdownTime"]
  pub unsafe fn countdown_time(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COUNTDOWN_TIME_OFFSET).cast())
  }
  #[doc = "source-name: CountdownTime"]
  pub unsafe fn set_countdown_time(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COUNTDOWN_TIME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: EntityId"]
  pub const ENTITY_ID_OFFSET: usize = 4;
  #[doc = "source-name: EntityId"]
  pub unsafe fn entity_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: EntityId"]
  pub unsafe fn set_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENTITY_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: EventId"]
  pub const EVENT_ID_OFFSET: usize = 32;
  #[doc = "source-name: EventId"]
  pub unsafe fn event_id(&self) -> crate::native::client::game::event::EventId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: EventId"]
  pub unsafe fn set_event_id(&mut self, value: crate::native::client::game::event::EventId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: EventState"]
  pub const EVENT_STATE_OFFSET: usize = 16;
  #[doc = "source-name: EventState"]
  pub unsafe fn event_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_STATE_OFFSET).cast())
  }
  #[doc = "source-name: EventState"]
  pub unsafe fn set_event_state(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: ExportedSGRowId"]
  pub const EXPORTED_SG_ROW_ID_OFFSET: usize = 36;
  #[doc = "source-name: ExportedSGRowId"]
  pub unsafe fn exported_sg_row_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXPORTED_SG_ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: ExportedSGRowId"]
  pub unsafe fn set_exported_sg_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXPORTED_SG_ROW_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: IsHidden"]
  pub const IS_HIDDEN_OFFSET: usize = 18;
  #[doc = "source-name: IsHidden"]
  pub unsafe fn is_hidden(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_HIDDEN_OFFSET).cast())
  }
  #[doc = "source-name: IsHidden"]
  pub unsafe fn set_is_hidden(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_HIDDEN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: ItemCount"]
  pub const ITEM_COUNT_OFFSET: usize = 15;
  #[doc = "source-name: ItemCount"]
  pub unsafe fn item_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ItemCount"]
  pub unsafe fn set_item_count(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: LayoutId"]
  pub const LAYOUT_ID_OFFSET: usize = 8;
  #[doc = "source-name: LayoutId"]
  pub unsafe fn layout_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAYOUT_ID_OFFSET).cast())
  }
  #[doc = "source-name: LayoutId"]
  pub unsafe fn set_layout_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LAYOUT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: NotTargetable"]
  pub const NOT_TARGETABLE_OFFSET: usize = 40;
  #[doc = "source-name: NotTargetable"]
  pub unsafe fn not_targetable(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NOT_TARGETABLE_OFFSET).cast())
  }
  #[doc = "source-name: NotTargetable"]
  pub unsafe fn set_not_targetable(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NOT_TARGETABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: ObjectIndex"]
  pub const OBJECT_INDEX_OFFSET: usize = 14;
  #[doc = "source-name: ObjectIndex"]
  pub unsafe fn object_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ObjectIndex"]
  pub unsafe fn set_object_index(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: PositionX"]
  pub const POSITION_X_OFFSET: usize = 42;
  #[doc = "source-name: PositionX"]
  pub unsafe fn position_x(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POSITION_X_OFFSET).cast())
  }
  #[doc = "source-name: PositionX"]
  pub unsafe fn set_position_x(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POSITION_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: PositionY"]
  pub const POSITION_Y_OFFSET: usize = 44;
  #[doc = "source-name: PositionY"]
  pub unsafe fn position_y(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POSITION_Y_OFFSET).cast())
  }
  #[doc = "source-name: PositionY"]
  pub unsafe fn set_position_y(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POSITION_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: PositionZ"]
  pub const POSITION_Z_OFFSET: usize = 46;
  #[doc = "source-name: PositionZ"]
  pub unsafe fn position_z(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POSITION_Z_OFFSET).cast())
  }
  #[doc = "source-name: PositionZ"]
  pub unsafe fn set_position_z(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POSITION_Z_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: Rotation"]
  pub const ROTATION_OFFSET: usize = 12;
  #[doc = "source-name: Rotation"]
  pub unsafe fn rotation(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: Rotation"]
  pub unsafe fn set_rotation(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROTATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: TargetableStatus"]
  pub const TARGETABLE_STATUS_OFFSET: usize = 40;
  #[doc = "source-name: TargetableStatus"]
  pub unsafe fn targetable_status(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGETABLE_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: TargetableStatus"]
  pub unsafe fn set_targetable_status(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGETABLE_STATUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: Visibility"]
  pub const VISIBILITY_OFFSET: usize = 18;
  #[doc = "source-name: Visibility"]
  pub unsafe fn visibility(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VISIBILITY_OFFSET).cast())
  }
  #[doc = "source-name: Visibility"]
  pub unsafe fn set_visibility(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VISIBILITY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpawnTreasurePacket {
  #[doc = "source-name: _lootableItemIds"]
  pub const _LOOTABLE_ITEM_IDS_OFFSET: usize = 48;
  #[doc = "source-name: _lootableItemIds"]
  pub unsafe fn _lootable_item_ids(&self) -> [u32; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LOOTABLE_ITEM_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _lootableItemIds"]
  pub unsafe fn set__lootable_item_ids(&mut self, value: [u32; 16]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_LOOTABLE_ITEM_IDS_OFFSET).cast(),
      value
    );
  }
}
