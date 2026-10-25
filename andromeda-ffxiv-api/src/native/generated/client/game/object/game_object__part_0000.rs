// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BattleNpcSubKind(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleNpcSubKind {
  #[doc = "source-name: BNpcPart"]
  pub const B_NPC_PART: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleNpcSubKind {
  #[doc = "source-name: Buddy"]
  pub const BUDDY: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleNpcSubKind {
  #[doc = "source-name: Combatant"]
  pub const COMBATANT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleNpcSubKind {
  #[doc = "source-name: LovmMinion"]
  pub const LOVM_MINION: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleNpcSubKind {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleNpcSubKind {
  #[doc = "source-name: NpcPartyMember"]
  pub const NPC_PARTY_MEMBER: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleNpcSubKind {
  #[doc = "source-name: Pet"]
  pub const PET: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleNpcSubKind {
  #[doc = "source-name: Player"]
  pub const PLAYER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleNpcSubKind {
  #[doc = "source-name: RaceChocobo"]
  pub const RACE_CHOCOBO: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleNpcSubKind {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GameObject {
  pub __storage: [u8; 416]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: BaseId"]
  pub const BASE_ID_OFFSET: usize = 132;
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
impl GameObject {
  #[doc = "source-name: BattleNpcSubKind"]
  pub const BATTLE_NPC_SUB_KIND_OFFSET: usize = 145;
  #[doc = "source-name: BattleNpcSubKind"]
  pub unsafe fn battle_npc_sub_kind(&self) -> crate::native::client::game::object::BattleNpcSubKind {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BATTLE_NPC_SUB_KIND_OFFSET).cast())
  }
  #[doc = "source-name: BattleNpcSubKind"]
  pub unsafe fn set_battle_npc_sub_kind(&mut self, value: crate::native::client::game::object::BattleNpcSubKind) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BATTLE_NPC_SUB_KIND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: CameraOffset"]
  pub const CAMERA_OFFSET_OFFSET: usize = 304;
  #[doc = "source-name: CameraOffset"]
  pub unsafe fn camera_offset(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: CameraOffset"]
  pub unsafe fn set_camera_offset(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAMERA_OFFSET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: CameraOffsetTarget"]
  pub const CAMERA_OFFSET_TARGET_OFFSET: usize = 384;
  #[doc = "source-name: CameraOffsetTarget"]
  pub unsafe fn camera_offset_target(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_OFFSET_TARGET_OFFSET).cast())
  }
  #[doc = "source-name: CameraOffsetTarget"]
  pub unsafe fn set_camera_offset_target(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CAMERA_OFFSET_TARGET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: CurrentDistance"]
  pub const CURRENT_DISTANCE_OFFSET: usize = 148;
  #[doc = "source-name: CurrentDistance"]
  pub unsafe fn current_distance(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentDistance"]
  pub unsafe fn set_current_distance(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_DISTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: CurrentTargetStatus"]
  pub const CURRENT_TARGET_STATUS_OFFSET: usize = 147;
  #[doc = "source-name: CurrentTargetStatus"]
  pub unsafe fn current_target_status(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_TARGET_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: CurrentTargetStatus"]
  pub unsafe fn set_current_target_status(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_TARGET_STATUS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: DefaultPosition"]
  pub const DEFAULT_POSITION_OFFSET: usize = 16;
  #[doc = "source-name: DefaultPosition"]
  pub unsafe fn default_position(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEFAULT_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: DefaultPosition"]
  pub unsafe fn set_default_position(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEFAULT_POSITION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: DefaultRotation"]
  pub const DEFAULT_ROTATION_OFFSET: usize = 32;
  #[doc = "source-name: DefaultRotation"]
  pub unsafe fn default_rotation(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEFAULT_ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: DefaultRotation"]
  pub unsafe fn set_default_rotation(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEFAULT_ROTATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: DrawObject"]
  pub const DRAW_OBJECT_OFFSET: usize = 256;
  #[doc = "source-name: DrawObject"]
  pub unsafe fn draw_object(&self) -> *mut crate::native::client::graphics::scene::DrawObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAW_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: DrawObject"]
  pub unsafe fn set_draw_object(&mut self, value: *mut crate::native::client::graphics::scene::DrawObject) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAW_OBJECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: DrawOffset"]
  pub const DRAW_OFFSET_OFFSET: usize = 224;
  #[doc = "source-name: DrawOffset"]
  pub unsafe fn draw_offset(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAW_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: DrawOffset"]
  pub unsafe fn set_draw_offset(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAW_OFFSET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: EntityId"]
  pub const ENTITY_ID_OFFSET: usize = 120;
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
impl GameObject {
  #[doc = "source-name: EventHandler"]
  pub const EVENT_HANDLER_OFFSET: usize = 352;
  #[doc = "source-name: EventHandler"]
  pub unsafe fn event_handler(&self) -> *mut crate::native::client::game::event::EventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: EventHandler"]
  pub unsafe fn set_event_handler(&mut self, value: *mut crate::native::client::game::event::EventHandler) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_HANDLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: EventId"]
  pub const EVENT_ID_OFFSET: usize = 244;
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
impl GameObject {
  #[doc = "source-name: EventState"]
  pub const EVENT_STATE_OFFSET: usize = 112;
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
impl GameObject {
  #[doc = "source-name: FateId"]
  pub const FATE_ID_OFFSET: usize = 248;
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
impl GameObject {
  #[doc = "source-name: GimmickId"]
  pub const GIMMICK_ID_OFFSET: usize = 128;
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
impl GameObject {
  #[doc = "source-name: Height"]
  pub const HEIGHT_OFFSET: usize = 200;
  #[doc = "source-name: Height"]
  pub unsafe fn height(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: Height"]
  pub unsafe fn set_height(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HEIGHT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: HitboxRadius"]
  pub const HITBOX_RADIUS_OFFSET: usize = 208;
  #[doc = "source-name: HitboxRadius"]
  pub unsafe fn hitbox_radius(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HITBOX_RADIUS_OFFSET).cast())
  }
  #[doc = "source-name: HitboxRadius"]
  pub unsafe fn set_hitbox_radius(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HITBOX_RADIUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: LayoutId"]
  pub const LAYOUT_ID_OFFSET: usize = 124;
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
impl GameObject {
  #[doc = "source-name: LuaActor"]
  pub const LUA_ACTOR_OFFSET: usize = 344;
  #[doc = "source-name: LuaActor"]
  pub unsafe fn lua_actor(&self) -> *mut crate::native::client::game::event::LuaActor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LUA_ACTOR_OFFSET).cast())
  }
  #[doc = "source-name: LuaActor"]
  pub unsafe fn set_lua_actor(&mut self, value: *mut crate::native::client::game::event::LuaActor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LUA_ACTOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: NamePlateIconId"]
  pub const NAME_PLATE_ICON_ID_OFFSET: usize = 272;
  #[doc = "source-name: NamePlateIconId"]
  pub unsafe fn name_plate_icon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_PLATE_ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: NamePlateIconId"]
  pub unsafe fn set_name_plate_icon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NAME_PLATE_ICON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: NameplateOffset"]
  pub const NAMEPLATE_OFFSET_OFFSET: usize = 288;
  #[doc = "source-name: NameplateOffset"]
  pub unsafe fn nameplate_offset(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAMEPLATE_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: NameplateOffset"]
  pub unsafe fn set_nameplate_offset(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NAMEPLATE_OFFSET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: NameplateOffsetScaleMultiplier"]
  pub const NAMEPLATE_OFFSET_SCALE_MULTIPLIER_OFFSET: usize = 364;
  #[doc = "source-name: NameplateOffsetScaleMultiplier"]
  pub unsafe fn nameplate_offset_scale_multiplier(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::NAMEPLATE_OFFSET_SCALE_MULTIPLIER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: NameplateOffsetScaleMultiplier"]
  pub unsafe fn set_nameplate_offset_scale_multiplier(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NAMEPLATE_OFFSET_SCALE_MULTIPLIER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: NameplateOffsetTarget"]
  pub const NAMEPLATE_OFFSET_TARGET_OFFSET: usize = 368;
  #[doc = "source-name: NameplateOffsetTarget"]
  pub unsafe fn nameplate_offset_target(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAMEPLATE_OFFSET_TARGET_OFFSET).cast())
  }
  #[doc = "source-name: NameplateOffsetTarget"]
  pub unsafe fn set_nameplate_offset_target(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NAMEPLATE_OFFSET_TARGET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: NextDistance"]
  pub const NEXT_DISTANCE_OFFSET: usize = 150;
  #[doc = "source-name: NextDistance"]
  pub unsafe fn next_distance(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEXT_DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: NextDistance"]
  pub unsafe fn set_next_distance(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NEXT_DISTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: NextTargetStatus"]
  pub const NEXT_TARGET_STATUS_OFFSET: usize = 149;
  #[doc = "source-name: NextTargetStatus"]
  pub unsafe fn next_target_status(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEXT_TARGET_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: NextTargetStatus"]
  pub unsafe fn set_next_target_status(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NEXT_TARGET_STATUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: ObjectIndex"]
  pub const OBJECT_INDEX_OFFSET: usize = 140;
  #[doc = "source-name: ObjectIndex"]
  pub unsafe fn object_index(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ObjectIndex"]
  pub unsafe fn set_object_index(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: ObjectKind"]
  pub const OBJECT_KIND_OFFSET: usize = 144;
  #[doc = "source-name: ObjectKind"]
  pub unsafe fn object_kind(&self) -> crate::native::client::game::object::ObjectKind {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_KIND_OFFSET).cast())
  }
  #[doc = "source-name: ObjectKind"]
  pub unsafe fn set_object_kind(&mut self, value: crate::native::client::game::object::ObjectKind) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_KIND_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: OwnerId"]
  pub const OWNER_ID_OFFSET: usize = 136;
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
impl GameObject {
  #[doc = "source-name: Position"]
  pub const POSITION_OFFSET: usize = 176;
  #[doc = "source-name: Position"]
  pub unsafe fn position(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POSITION_OFFSET).cast())
  }
  #[doc = "source-name: Position"]
  pub unsafe fn set_position(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POSITION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: RenderFlags"]
  pub const RENDER_FLAGS_OFFSET: usize = 280;
  #[doc = "source-name: RenderFlags"]
  pub unsafe fn render_flags(&self) -> crate::native::client::game::object::VisibilityFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RENDER_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: RenderFlags"]
  pub unsafe fn set_render_flags(&mut self, value: crate::native::client::game::object::VisibilityFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RENDER_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: Rotation"]
  pub const ROTATION_OFFSET: usize = 192;
  #[doc = "source-name: Rotation"]
  pub unsafe fn rotation(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: Rotation"]
  pub unsafe fn set_rotation(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROTATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: Scale"]
  pub const SCALE_OFFSET: usize = 196;
  #[doc = "source-name: Scale"]
  pub unsafe fn scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCALE_OFFSET).cast())
  }
  #[doc = "source-name: Scale"]
  pub unsafe fn set_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCALE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: Sex"]
  pub const SEX_OFFSET: usize = 146;
  #[doc = "source-name: Sex"]
  pub unsafe fn sex(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEX_OFFSET).cast())
  }
  #[doc = "source-name: Sex"]
  pub unsafe fn set_sex(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: SharedGroupLayoutInstance"]
  pub const SHARED_GROUP_LAYOUT_INSTANCE_OFFSET: usize = 264;
  #[doc = "source-name: SharedGroupLayoutInstance"]
  pub unsafe fn shared_group_layout_instance(
    &self
  ) -> *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SHARED_GROUP_LAYOUT_INSTANCE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SharedGroupLayoutInstance"]
  pub unsafe fn set_shared_group_layout_instance(
    &mut self,
    value: *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHARED_GROUP_LAYOUT_INSTANCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: SubKind"]
  pub const SUB_KIND_OFFSET: usize = 145;
  #[doc = "source-name: SubKind"]
  pub unsafe fn sub_kind(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUB_KIND_OFFSET).cast())
  }
  #[doc = "source-name: SubKind"]
  pub unsafe fn set_sub_kind(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SUB_KIND_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: TargetStatus"]
  pub const TARGET_STATUS_OFFSET: usize = 149;
  #[doc = "source-name: TargetStatus"]
  pub unsafe fn target_status(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: TargetStatus"]
  pub unsafe fn set_target_status(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_STATUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: TargetableStatus"]
  pub const TARGETABLE_STATUS_OFFSET: usize = 154;
  #[doc = "source-name: TargetableStatus"]
  pub unsafe fn targetable_status(&self) -> crate::native::client::game::object::ObjectTargetableFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGETABLE_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: TargetableStatus"]
  pub unsafe fn set_targetable_status(&mut self, value: crate::native::client::game::object::ObjectTargetableFlags) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGETABLE_STATUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: UpdateFlags"]
  pub const UPDATE_FLAGS_OFFSET: usize = 155;
  #[doc = "source-name: UpdateFlags"]
  pub unsafe fn update_flags(&self) -> crate::native::client::game::object::ObjectUpdateFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: UpdateFlags"]
  pub unsafe fn set_update_flags(&mut self, value: crate::native::client::game::object::ObjectUpdateFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UPDATE_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: VfxScale"]
  pub const VFX_SCALE_OFFSET: usize = 204;
  #[doc = "source-name: VfxScale"]
  pub unsafe fn vfx_scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VFX_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: VfxScale"]
  pub unsafe fn set_vfx_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VFX_SCALE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::object::game_object_members::GameObjectVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::object::game_object_members::GameObjectVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: Visibility"]
  pub const VISIBILITY_OFFSET: usize = 151;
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
impl GameObject {
  #[doc = "source-name: YalmDistanceFromPlayerX"]
  pub const YALM_DISTANCE_FROM_PLAYER_X_OFFSET: usize = 148;
  #[doc = "source-name: YalmDistanceFromPlayerX"]
  pub unsafe fn yalm_distance_from_player_x(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::YALM_DISTANCE_FROM_PLAYER_X_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: YalmDistanceFromPlayerX"]
  pub unsafe fn set_yalm_distance_from_player_x(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::YALM_DISTANCE_FROM_PLAYER_X_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: YalmDistanceFromPlayerZ"]
  pub const YALM_DISTANCE_FROM_PLAYER_Z_OFFSET: usize = 150;
  #[doc = "source-name: YalmDistanceFromPlayerZ"]
  pub unsafe fn yalm_distance_from_player_z(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::YALM_DISTANCE_FROM_PLAYER_Z_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: YalmDistanceFromPlayerZ"]
  pub unsafe fn set_yalm_distance_from_player_z(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::YALM_DISTANCE_FROM_PLAYER_Z_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObject {
  #[doc = "source-name: _name"]
  pub const _NAME_OFFSET: usize = 48;
  #[doc = "source-name: _name"]
  pub unsafe fn _name(&self) -> [u8; 64] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_NAME_OFFSET).cast())
  }
  #[doc = "source-name: _name"]
  pub unsafe fn set__name(&mut self, value: [u8; 64]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_NAME_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GameObjectId {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObjectId {
  #[doc = "source-name: Id"]
  pub const ID_OFFSET: usize = 0;
  #[doc = "source-name: Id"]
  pub unsafe fn id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ID_OFFSET).cast())
  }
  #[doc = "source-name: Id"]
  pub unsafe fn set_id(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObjectId {
  #[doc = "source-name: ObjectId"]
  pub const OBJECT_ID_OFFSET: usize = 0;
  #[doc = "source-name: ObjectId"]
  pub unsafe fn object_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ObjectId"]
  pub unsafe fn set_object_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObjectId {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 4;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ObjectHighlightColor(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectHighlightColor {
  #[doc = "source-name: Black"]
  pub const BLACK: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectHighlightColor {
  #[doc = "source-name: Blue"]
  pub const BLUE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectHighlightColor {
  #[doc = "source-name: Green"]
  pub const GREEN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectHighlightColor {
  #[doc = "source-name: Magenta"]
  pub const MAGENTA: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectHighlightColor {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectHighlightColor {
  #[doc = "source-name: Orange"]
  pub const ORANGE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectHighlightColor {
  #[doc = "source-name: Red"]
  pub const RED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectHighlightColor {
  #[doc = "source-name: Yellow"]
  pub const YELLOW: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectHighlightColor {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ObjectKind(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: Aetheryte"]
  pub const AETHERYTE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: AreaObject"]
  pub const AREA_OBJECT: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: BattleNpc"]
  pub const BATTLE_NPC: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: CardStand"]
  pub const CARD_STAND: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: Companion"]
  pub const COMPANION: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: Cutscene"]
  pub const CUTSCENE: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: EventNpc"]
  pub const EVENT_NPC: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: EventObj"]
  pub const EVENT_OBJ: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: FollowMount"]
  pub const FOLLOW_MOUNT: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: GatheringPoint"]
  pub const GATHERING_POINT: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: HousingEventObject"]
  pub const HOUSING_EVENT_OBJECT: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: Mount"]
  pub const MOUNT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: Ornament"]
  pub const ORNAMENT: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: Pc"]
  pub const PC: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: ReactionEventObject"]
  pub const REACTION_EVENT_OBJECT: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: Retainer"]
  pub const RETAINER: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  #[doc = "source-name: Treasure"]
  pub const TREASURE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectKind {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ObjectTargetableFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectTargetableFlags {
  #[doc = "source-name: IsTargetable"]
  pub const IS_TARGETABLE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectTargetableFlags {
  #[doc = "source-name: ReadyToDraw"]
  pub const READY_TO_DRAW: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectTargetableFlags {
  #[doc = "source-name: Unk0"]
  pub const UNK0: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectTargetableFlags {
  #[doc = "source-name: Unk1"]
  pub const UNK1: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectTargetableFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ObjectType {
  #[doc = "source-name: Value"]
  pub value: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ObjectUpdateFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectUpdateFlags {
  #[doc = "source-name: EventId"]
  pub const EVENT_ID: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectUpdateFlags {
  #[doc = "source-name: Name"]
  pub const NAME: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectUpdateFlags {
  #[doc = "source-name: TargetableStatus"]
  pub const TARGETABLE_STATUS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectUpdateFlags {
  #[doc = "source-name: Unk16"]
  pub const UNK16: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectUpdateFlags {
  #[doc = "source-name: Unk2"]
  pub const UNK2: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectUpdateFlags {
  #[doc = "source-name: Unk32"]
  pub const UNK32: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectUpdateFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TargetType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetType {
  #[doc = "source-name: Alliance"]
  pub const ALLIANCE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetType {
  #[doc = "source-name: Enemy"]
  pub const ENEMY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetType {
  #[doc = "source-name: Minion"]
  pub const MINION: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetType {
  #[doc = "source-name: NonPartyPc"]
  pub const NON_PARTY_PC: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetType {
  #[doc = "source-name: NpcOrObject"]
  pub const NPC_OR_OBJECT: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetType {
  #[doc = "source-name: Party"]
  pub const PARTY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetType {
  #[doc = "source-name: Pet"]
  pub const PET: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetType {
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
pub struct VisibilityFlags(pub u64);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VisibilityFlags {
  #[doc = "source-name: Model"]
  pub const MODEL: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VisibilityFlags {
  #[doc = "source-name: Nameplate"]
  pub const NAMEPLATE: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VisibilityFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VisibilityFlags {
  pub const fn from_raw(value: u64) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u64 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: DisableDraw
  /// Generated native callable for DisableDraw.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn disable_draw_d5514046f7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d5514046f723>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_223e27e7b8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::client::game::object::GameObject, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_223e27e7b886>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8
      )
        -> *mut crate::native::client::game::object::GameObject =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: EnableDraw
  /// Generated native callable for EnableDraw.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn enable_draw_e2bc2a151f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e2bc2a151fe1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetAsCharacter
  /// Generated native callable for GetAsCharacter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_character_4e79abc36a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::character::Character, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4e79abc36a14>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::client::game::character::Character =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetCenterPosition
  /// Generated native callable for GetCenterPosition.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_center_position_a7e13b8e29<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_center: *mut crate::native::common::math::Vector3
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a7e13b8e29a7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::common::math::Vector3) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, out_center) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetCharacterBase
  /// Generated native callable for GetCharacterBase.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_character_base_87f740aab8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::graphics::scene::CharacterBase, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_87f740aab8cb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::client::graphics::scene::CharacterBase =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetDrawObject
  /// Generated native callable for GetDrawObject.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_draw_object_5ae9e9baa3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::graphics::scene::DrawObject, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5ae9e9baa3ce>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::client::graphics::scene::DrawObject =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetEventHandlersImpl
  /// Generated native callable for GetEventHandlersImpl.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_event_handlers_impl_8191fe7f7f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_handlers: *mut *mut crate::native::client::game::event::EventHandler
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8191fe7f7fd1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut *mut crate::native::client::game::event::EventHandler
      ) -> i32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, out_handlers) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetHeight
  /// Generated native callable for GetHeight.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_height_7642c6ce54<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<f32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7642c6ce548b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> f32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetIsTargetable
  /// Generated native callable for GetIsTargetable.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_is_targetable_e9215b3273<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e9215b3273be>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetNameId
  /// Generated native callable for GetNameId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_name_id_c1db5a25c6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c1db5a25c631>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetNamePlateColorType
  /// Generated native callable for GetNamePlateColorType.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_name_plate_color_type_d7da04b303<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d7da04b30392>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetNamePlateWorldPosition
  /// Generated native callable for GetNamePlateWorldPosition.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_name_plate_world_position_7addb16d03<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    vector: *mut crate::native::common::math::Vector3
  ) -> Result<*mut crate::native::common::math::Vector3, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7addb16d031a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::math::Vector3
      ) -> *mut crate::native::common::math::Vector3 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, vector) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetObjStrId
  /// Generated native callable for GetObjStrId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_obj_str_id_9179d54df5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9179d54df536>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetPosition
  /// Generated native callable for GetPosition.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_position_96d78e30c5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::common::math::Vector3, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_96d78e30c514>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::common::math::Vector3 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetRadius
  /// Generated native callable for GetRadius.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_radius_a43c28590b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    adjust_by_transformation: u8
  ) -> Result<f32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a43c28590bc6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> f32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, adjust_by_transformation) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: GetSex
  /// Generated native callable for GetSex.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_sex_45d4d5df0a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_45d4d5df0afb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: IntersectsRay
  /// Generated native callable for IntersectsRay.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn intersects_ray_cec4b996dc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    ray: *mut crate::native::client::graphics::Ray,
    out_hit_position: *mut crate::native::common::math::Vector3,
    out_model_checked: *mut u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cec4b996dcb4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::Ray,
        *mut crate::native::common::math::Vector3,
        *mut u8
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          ray,
          out_hit_position,
          out_model_checked
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: IsCharacter
  /// Generated native callable for IsCharacter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_character_4cb4b3a54f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4cb4b3a54f94>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: IsDead
  /// Generated native callable for IsDead.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_dead_608efeba16<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_608efeba16eb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::GameObject {
  /// source-name: IsNotMounted
  /// Generated native callable for IsNotMounted.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_not_mounted_ecb8de7def<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ecb8de7def12>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}