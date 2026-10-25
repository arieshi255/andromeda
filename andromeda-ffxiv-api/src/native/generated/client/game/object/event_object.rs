// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventObject {
  pub __storage: [u8; 448]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObject {
  #[doc = "source-name: Arg"]
  pub const ARG_OFFSET: usize = 436;
  #[doc = "source-name: Arg"]
  pub unsafe fn arg(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARG_OFFSET).cast())
  }
  #[doc = "source-name: Arg"]
  pub unsafe fn set_arg(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ARG_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObject {
  #[doc = "source-name: EObjRowPtr"]
  pub const E_OBJ_ROW_PTR_OFFSET: usize = 416;
  #[doc = "source-name: EObjRowPtr"]
  pub unsafe fn e_obj_row_ptr(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::E_OBJ_ROW_PTR_OFFSET).cast())
  }
  #[doc = "source-name: EObjRowPtr"]
  pub unsafe fn set_e_obj_row_ptr(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::E_OBJ_ROW_PTR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObject {
  #[doc = "source-name: ExportedSGRowPtr"]
  pub const EXPORTED_SG_ROW_PTR_OFFSET: usize = 424;
  #[doc = "source-name: ExportedSGRowPtr"]
  pub unsafe fn exported_sg_row_ptr(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXPORTED_SG_ROW_PTR_OFFSET).cast())
  }
  #[doc = "source-name: ExportedSGRowPtr"]
  pub unsafe fn set_exported_sg_row_ptr(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXPORTED_SG_ROW_PTR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObject {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 440;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObject {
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
impl EventObject {
  #[doc = "source-name: SharedTimelineState"]
  pub const SHARED_TIMELINE_STATE_OFFSET: usize = 434;
  #[doc = "source-name: SharedTimelineState"]
  pub unsafe fn shared_timeline_state(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHARED_TIMELINE_STATE_OFFSET).cast())
  }
  #[doc = "source-name: SharedTimelineState"]
  pub unsafe fn set_shared_timeline_state(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHARED_TIMELINE_STATE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObject {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::object::event_object_members::EventObjectVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::object::event_object_members::EventObjectVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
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
impl EventObject {
  #[doc = "source-name: GameObject._name"]
  pub const BASE_GAME_OBJECT__NAME_OFFSET: usize = 48;
  #[doc = "source-name: GameObject._name"]
  pub unsafe fn base_game_object__name_ptr(&self) -> *const [u8; 64] {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT__NAME_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::EventObject {
  /// source-name: GetEventHandlers
  /// Generated native callable for GetEventHandlers.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_event_handlers_bfd21ffe61<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bfd21ffe6134>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut *mut crate::native::client::game::event::EventHandler
      ) -> i32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, out_handlers) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::EventObject {
  /// source-name: PlayAnimation
  /// Generated native callable for PlayAnimation.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn play_animation_4c85281431<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    shared_timeline_state: u32,
    bitmask: u32,
    unknown: u64
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4c85281431fe>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32, u64) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, shared_timeline_state, bitmask, unknown) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::EventObject {
  /// source-name: SetSharedTimelineState
  /// Generated native callable for SetSharedTimelineState.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_shared_timeline_state_dfa7e4189a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    shared_timeline_state: u16,
    check_if_layout_ready: u8,
    unused: u64
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dfa7e4189ad5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, u8, u64) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          shared_timeline_state,
          check_if_layout_ready,
          unused
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::object::EventObject {
  /// source-name: UpdateTimelinesByBitmask
  /// Generated native callable for UpdateTimelinesByBitmask.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_timelines_by_bitmask_14a362f316<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    shared_timeline_state: u16,
    bitmask: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_14a362f316b3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, shared_timeline_state, bitmask) });
    }
  }
}