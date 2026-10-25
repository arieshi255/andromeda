// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Treasure {
  pub __storage: [u8; 528]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: ClaimTime"]
  pub const CLAIM_TIME_OFFSET: usize = 428;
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
impl Treasure {
  #[doc = "source-name: CofferKind"]
  pub const COFFER_KIND_OFFSET: usize = 512;
  #[doc = "source-name: CofferKind"]
  pub unsafe fn coffer_kind(&self) -> crate::native::client::game::object::treasure_members::TreasureKind {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COFFER_KIND_OFFSET).cast())
  }
  #[doc = "source-name: CofferKind"]
  pub unsafe fn set_coffer_kind(&mut self, value: crate::native::client::game::object::treasure_members::TreasureKind) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COFFER_KIND_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: CountdownStartTime"]
  pub const COUNTDOWN_START_TIME_OFFSET: usize = 424;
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
impl Treasure {
  #[doc = "source-name: CountdownTime"]
  pub const COUNTDOWN_TIME_OFFSET: usize = 420;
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
impl Treasure {
  #[doc = "source-name: ExportedSGRowId"]
  pub const EXPORTED_SG_ROW_ID_OFFSET: usize = 516;
  #[doc = "source-name: ExportedSGRowId"]
  pub unsafe fn exported_sg_row_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXPORTED_SG_ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: ExportedSGRowId"]
  pub unsafe fn set_exported_sg_row_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXPORTED_SG_ROW_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 508;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> crate::native::client::game::object::treasure_members::TreasureFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: crate::native::client::game::object::treasure_members::TreasureFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject"]
  pub const GAME_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: GameObject"]
  pub unsafe fn game_object(&self) -> crate::native::client::game::object::GameObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GAME_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: GameObject"]
  pub unsafe fn set_game_object(&mut self, value: crate::native::client::game::object::GameObject) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GAME_OBJECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: ItemCount"]
  pub const ITEM_COUNT_OFFSET: usize = 496;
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
impl Treasure {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 416;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> crate::native::client::game::object::treasure_members::TreasureState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: crate::native::client::game::object::treasure_members::TreasureState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: TreasureOpenTime"]
  pub const TREASURE_OPEN_TIME_OFFSET: usize = 504;
  #[doc = "source-name: TreasureOpenTime"]
  pub unsafe fn treasure_open_time(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TREASURE_OPEN_TIME_OFFSET).cast())
  }
  #[doc = "source-name: TreasureOpenTime"]
  pub unsafe fn set_treasure_open_time(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TREASURE_OPEN_TIME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: Unk1F4"]
  pub const UNK1F4_OFFSET: usize = 500;
  #[doc = "source-name: Unk1F4"]
  pub unsafe fn unk1f4(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1F4_OFFSET).cast())
  }
  #[doc = "source-name: Unk1F4"]
  pub unsafe fn set_unk1f4(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1F4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: Unk1FE"]
  pub const UNK1FE_OFFSET: usize = 510;
  #[doc = "source-name: Unk1FE"]
  pub unsafe fn unk1fe(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1FE_OFFSET).cast())
  }
  #[doc = "source-name: Unk1FE"]
  pub unsafe fn set_unk1fe(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1FE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::object::treasure_members::TreasureVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::object::treasure_members::TreasureVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: _lootableItemIds"]
  pub const _LOOTABLE_ITEM_IDS_OFFSET: usize = 432;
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
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.BaseId"]
  pub const BASE_GAME_OBJECT_BASE_ID_OFFSET: usize = 132;
  #[doc = "source-name: GameObject.BaseId"]
  pub unsafe fn base_game_object_base_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.BattleNpcSubKind"]
  pub const BASE_GAME_OBJECT_BATTLE_NPC_SUB_KIND_OFFSET: usize = 145;
  #[doc = "source-name: GameObject.BattleNpcSubKind"]
  pub unsafe fn base_game_object_battle_npc_sub_kind_ptr(
    &self
  ) -> *const crate::native::client::game::object::BattleNpcSubKind {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_BATTLE_NPC_SUB_KIND_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.CameraOffset"]
  pub const BASE_GAME_OBJECT_CAMERA_OFFSET_OFFSET: usize = 304;
  #[doc = "source-name: GameObject.CameraOffset"]
  pub unsafe fn base_game_object_camera_offset_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_CAMERA_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.CameraOffsetTarget"]
  pub const BASE_GAME_OBJECT_CAMERA_OFFSET_TARGET_OFFSET: usize = 384;
  #[doc = "source-name: GameObject.CameraOffsetTarget"]
  pub unsafe fn base_game_object_camera_offset_target_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_CAMERA_OFFSET_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.CurrentDistance"]
  pub const BASE_GAME_OBJECT_CURRENT_DISTANCE_OFFSET: usize = 148;
  #[doc = "source-name: GameObject.CurrentDistance"]
  pub unsafe fn base_game_object_current_distance_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_CURRENT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.CurrentTargetStatus"]
  pub const BASE_GAME_OBJECT_CURRENT_TARGET_STATUS_OFFSET: usize = 147;
  #[doc = "source-name: GameObject.CurrentTargetStatus"]
  pub unsafe fn base_game_object_current_target_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_CURRENT_TARGET_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.DefaultPosition"]
  pub const BASE_GAME_OBJECT_DEFAULT_POSITION_OFFSET: usize = 16;
  #[doc = "source-name: GameObject.DefaultPosition"]
  pub unsafe fn base_game_object_default_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_DEFAULT_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.DefaultRotation"]
  pub const BASE_GAME_OBJECT_DEFAULT_ROTATION_OFFSET: usize = 32;
  #[doc = "source-name: GameObject.DefaultRotation"]
  pub unsafe fn base_game_object_default_rotation_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_DEFAULT_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.DrawObject"]
  pub const BASE_GAME_OBJECT_DRAW_OBJECT_OFFSET: usize = 256;
  #[doc = "source-name: GameObject.DrawObject"]
  pub unsafe fn base_game_object_draw_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::DrawObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_DRAW_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.DrawOffset"]
  pub const BASE_GAME_OBJECT_DRAW_OFFSET_OFFSET: usize = 224;
  #[doc = "source-name: GameObject.DrawOffset"]
  pub unsafe fn base_game_object_draw_offset_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_DRAW_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.EntityId"]
  pub const BASE_GAME_OBJECT_ENTITY_ID_OFFSET: usize = 120;
  #[doc = "source-name: GameObject.EntityId"]
  pub unsafe fn base_game_object_entity_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_ENTITY_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.EventHandler"]
  pub const BASE_GAME_OBJECT_EVENT_HANDLER_OFFSET: usize = 352;
  #[doc = "source-name: GameObject.EventHandler"]
  pub unsafe fn base_game_object_event_handler_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventHandler {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_EVENT_HANDLER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.EventId"]
  pub const BASE_GAME_OBJECT_EVENT_ID_OFFSET: usize = 244;
  #[doc = "source-name: GameObject.EventId"]
  pub unsafe fn base_game_object_event_id_ptr(&self) -> *const crate::native::client::game::event::EventId {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_EVENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.EventState"]
  pub const BASE_GAME_OBJECT_EVENT_STATE_OFFSET: usize = 112;
  #[doc = "source-name: GameObject.EventState"]
  pub unsafe fn base_game_object_event_state_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_EVENT_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.FateId"]
  pub const BASE_GAME_OBJECT_FATE_ID_OFFSET: usize = 248;
  #[doc = "source-name: GameObject.FateId"]
  pub unsafe fn base_game_object_fate_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_FATE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.GimmickId"]
  pub const BASE_GAME_OBJECT_GIMMICK_ID_OFFSET: usize = 128;
  #[doc = "source-name: GameObject.GimmickId"]
  pub unsafe fn base_game_object_gimmick_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_GIMMICK_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.Height"]
  pub const BASE_GAME_OBJECT_HEIGHT_OFFSET: usize = 200;
  #[doc = "source-name: GameObject.Height"]
  pub unsafe fn base_game_object_height_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_HEIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.HitboxRadius"]
  pub const BASE_GAME_OBJECT_HITBOX_RADIUS_OFFSET: usize = 208;
  #[doc = "source-name: GameObject.HitboxRadius"]
  pub unsafe fn base_game_object_hitbox_radius_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_HITBOX_RADIUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.LayoutId"]
  pub const BASE_GAME_OBJECT_LAYOUT_ID_OFFSET: usize = 124;
  #[doc = "source-name: GameObject.LayoutId"]
  pub unsafe fn base_game_object_layout_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.LuaActor"]
  pub const BASE_GAME_OBJECT_LUA_ACTOR_OFFSET: usize = 344;
  #[doc = "source-name: GameObject.LuaActor"]
  pub unsafe fn base_game_object_lua_actor_ptr(&self) -> *const *mut crate::native::client::game::event::LuaActor {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LUA_ACTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.NamePlateIconId"]
  pub const BASE_GAME_OBJECT_NAME_PLATE_ICON_ID_OFFSET: usize = 272;
  #[doc = "source-name: GameObject.NamePlateIconId"]
  pub unsafe fn base_game_object_name_plate_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_NAME_PLATE_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.NameplateOffset"]
  pub const BASE_GAME_OBJECT_NAMEPLATE_OFFSET_OFFSET: usize = 288;
  #[doc = "source-name: GameObject.NameplateOffset"]
  pub unsafe fn base_game_object_nameplate_offset_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_NAMEPLATE_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.NameplateOffsetScaleMultiplier"]
  pub const BASE_GAME_OBJECT_NAMEPLATE_OFFSET_SCALE_MULTIPLIER_OFFSET: usize = 364;
  #[doc = "source-name: GameObject.NameplateOffsetScaleMultiplier"]
  pub unsafe fn base_game_object_nameplate_offset_scale_multiplier_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_NAMEPLATE_OFFSET_SCALE_MULTIPLIER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.NameplateOffsetTarget"]
  pub const BASE_GAME_OBJECT_NAMEPLATE_OFFSET_TARGET_OFFSET: usize = 368;
  #[doc = "source-name: GameObject.NameplateOffsetTarget"]
  pub unsafe fn base_game_object_nameplate_offset_target_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_NAMEPLATE_OFFSET_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.NextDistance"]
  pub const BASE_GAME_OBJECT_NEXT_DISTANCE_OFFSET: usize = 150;
  #[doc = "source-name: GameObject.NextDistance"]
  pub unsafe fn base_game_object_next_distance_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_NEXT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.NextTargetStatus"]
  pub const BASE_GAME_OBJECT_NEXT_TARGET_STATUS_OFFSET: usize = 149;
  #[doc = "source-name: GameObject.NextTargetStatus"]
  pub unsafe fn base_game_object_next_target_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_NEXT_TARGET_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.ObjectIndex"]
  pub const BASE_GAME_OBJECT_OBJECT_INDEX_OFFSET: usize = 140;
  #[doc = "source-name: GameObject.ObjectIndex"]
  pub unsafe fn base_game_object_object_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_OBJECT_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.ObjectKind"]
  pub const BASE_GAME_OBJECT_OBJECT_KIND_OFFSET: usize = 144;
  #[doc = "source-name: GameObject.ObjectKind"]
  pub unsafe fn base_game_object_object_kind_ptr(&self) -> *const crate::native::client::game::object::ObjectKind {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_OBJECT_KIND_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.OwnerId"]
  pub const BASE_GAME_OBJECT_OWNER_ID_OFFSET: usize = 136;
  #[doc = "source-name: GameObject.OwnerId"]
  pub unsafe fn base_game_object_owner_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_OWNER_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.Position"]
  pub const BASE_GAME_OBJECT_POSITION_OFFSET: usize = 176;
  #[doc = "source-name: GameObject.Position"]
  pub unsafe fn base_game_object_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.RenderFlags"]
  pub const BASE_GAME_OBJECT_RENDER_FLAGS_OFFSET: usize = 280;
  #[doc = "source-name: GameObject.RenderFlags"]
  pub unsafe fn base_game_object_render_flags_ptr(
    &self
  ) -> *const crate::native::client::game::object::VisibilityFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_RENDER_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.Rotation"]
  pub const BASE_GAME_OBJECT_ROTATION_OFFSET: usize = 192;
  #[doc = "source-name: GameObject.Rotation"]
  pub unsafe fn base_game_object_rotation_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.Scale"]
  pub const BASE_GAME_OBJECT_SCALE_OFFSET: usize = 196;
  #[doc = "source-name: GameObject.Scale"]
  pub unsafe fn base_game_object_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.Sex"]
  pub const BASE_GAME_OBJECT_SEX_OFFSET: usize = 146;
  #[doc = "source-name: GameObject.Sex"]
  pub unsafe fn base_game_object_sex_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_SEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.SharedGroupLayoutInstance"]
  pub const BASE_GAME_OBJECT_SHARED_GROUP_LAYOUT_INSTANCE_OFFSET: usize = 264;
  #[doc = "source-name: GameObject.SharedGroupLayoutInstance"]
  pub unsafe fn base_game_object_shared_group_layout_instance_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_SHARED_GROUP_LAYOUT_INSTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.SubKind"]
  pub const BASE_GAME_OBJECT_SUB_KIND_OFFSET: usize = 145;
  #[doc = "source-name: GameObject.SubKind"]
  pub unsafe fn base_game_object_sub_kind_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_SUB_KIND_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.TargetStatus"]
  pub const BASE_GAME_OBJECT_TARGET_STATUS_OFFSET: usize = 149;
  #[doc = "source-name: GameObject.TargetStatus"]
  pub unsafe fn base_game_object_target_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_TARGET_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.TargetableStatus"]
  pub const BASE_GAME_OBJECT_TARGETABLE_STATUS_OFFSET: usize = 154;
  #[doc = "source-name: GameObject.TargetableStatus"]
  pub unsafe fn base_game_object_targetable_status_ptr(
    &self
  ) -> *const crate::native::client::game::object::ObjectTargetableFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_TARGETABLE_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.UpdateFlags"]
  pub const BASE_GAME_OBJECT_UPDATE_FLAGS_OFFSET: usize = 155;
  #[doc = "source-name: GameObject.UpdateFlags"]
  pub unsafe fn base_game_object_update_flags_ptr(
    &self
  ) -> *const crate::native::client::game::object::ObjectUpdateFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_UPDATE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.VfxScale"]
  pub const BASE_GAME_OBJECT_VFX_SCALE_OFFSET: usize = 204;
  #[doc = "source-name: GameObject.VfxScale"]
  pub unsafe fn base_game_object_vfx_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_VFX_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.VirtualTable"]
  pub const BASE_GAME_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: GameObject.VirtualTable"]
  pub unsafe fn base_game_object_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::game_object_members::GameObjectVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.Visibility"]
  pub const BASE_GAME_OBJECT_VISIBILITY_OFFSET: usize = 151;
  #[doc = "source-name: GameObject.Visibility"]
  pub unsafe fn base_game_object_visibility_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_VISIBILITY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.YalmDistanceFromPlayerX"]
  pub const BASE_GAME_OBJECT_YALM_DISTANCE_FROM_PLAYER_X_OFFSET: usize = 148;
  #[doc = "source-name: GameObject.YalmDistanceFromPlayerX"]
  pub unsafe fn base_game_object_yalm_distance_from_player_x_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_YALM_DISTANCE_FROM_PLAYER_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject.YalmDistanceFromPlayerZ"]
  pub const BASE_GAME_OBJECT_YALM_DISTANCE_FROM_PLAYER_Z_OFFSET: usize = 150;
  #[doc = "source-name: GameObject.YalmDistanceFromPlayerZ"]
  pub unsafe fn base_game_object_yalm_distance_from_player_z_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_YALM_DISTANCE_FROM_PLAYER_Z_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Treasure {
  #[doc = "source-name: GameObject._name"]
  pub const BASE_GAME_OBJECT__NAME_OFFSET: usize = 48;
  #[doc = "source-name: GameObject._name"]
  pub unsafe fn base_game_object__name_ptr(&self) -> *const [u8; 64] {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT__NAME_OFFSET)
      .cast()
  }
}
