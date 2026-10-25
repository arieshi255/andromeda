// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HousingCombinedObject {
  pub __storage: [u8; 480]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject"]
  pub const HOUSING_EVENT_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: HousingEventObject"]
  pub unsafe fn housing_event_object(&self) -> crate::native::client::game::object::HousingEventObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOUSING_EVENT_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: HousingEventObject"]
  pub unsafe fn set_housing_event_object(&mut self, value: crate::native::client::game::object::HousingEventObject) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HOUSING_EVENT_OBJECT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::object::housing_combined_object_members::HousingCombinedObjectVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::object::housing_combined_object_members::HousingCombinedObjectVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.BaseId"]
  pub const BASE_HOUSING_EVENT_OBJECT_BASE_ID_OFFSET: usize = 132;
  #[doc = "source-name: HousingEventObject.BaseId"]
  pub unsafe fn base_housing_event_object_base_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.BattleNpcSubKind"]
  pub const BASE_HOUSING_EVENT_OBJECT_BATTLE_NPC_SUB_KIND_OFFSET: usize = 145;
  #[doc = "source-name: HousingEventObject.BattleNpcSubKind"]
  pub unsafe fn base_housing_event_object_battle_npc_sub_kind_ptr(
    &self
  ) -> *const crate::native::client::game::object::BattleNpcSubKind {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_BATTLE_NPC_SUB_KIND_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.CameraOffset"]
  pub const BASE_HOUSING_EVENT_OBJECT_CAMERA_OFFSET_OFFSET: usize = 304;
  #[doc = "source-name: HousingEventObject.CameraOffset"]
  pub unsafe fn base_housing_event_object_camera_offset_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_CAMERA_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.CameraOffsetTarget"]
  pub const BASE_HOUSING_EVENT_OBJECT_CAMERA_OFFSET_TARGET_OFFSET: usize = 384;
  #[doc = "source-name: HousingEventObject.CameraOffsetTarget"]
  pub unsafe fn base_housing_event_object_camera_offset_target_ptr(
    &self
  ) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_CAMERA_OFFSET_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.CurrentDistance"]
  pub const BASE_HOUSING_EVENT_OBJECT_CURRENT_DISTANCE_OFFSET: usize = 148;
  #[doc = "source-name: HousingEventObject.CurrentDistance"]
  pub unsafe fn base_housing_event_object_current_distance_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_CURRENT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.CurrentTargetStatus"]
  pub const BASE_HOUSING_EVENT_OBJECT_CURRENT_TARGET_STATUS_OFFSET: usize = 147;
  #[doc = "source-name: HousingEventObject.CurrentTargetStatus"]
  pub unsafe fn base_housing_event_object_current_target_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_CURRENT_TARGET_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.DefaultPosition"]
  pub const BASE_HOUSING_EVENT_OBJECT_DEFAULT_POSITION_OFFSET: usize = 16;
  #[doc = "source-name: HousingEventObject.DefaultPosition"]
  pub unsafe fn base_housing_event_object_default_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_DEFAULT_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.DefaultRotation"]
  pub const BASE_HOUSING_EVENT_OBJECT_DEFAULT_ROTATION_OFFSET: usize = 32;
  #[doc = "source-name: HousingEventObject.DefaultRotation"]
  pub unsafe fn base_housing_event_object_default_rotation_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_DEFAULT_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.DrawObject"]
  pub const BASE_HOUSING_EVENT_OBJECT_DRAW_OBJECT_OFFSET: usize = 256;
  #[doc = "source-name: HousingEventObject.DrawObject"]
  pub unsafe fn base_housing_event_object_draw_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::DrawObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_DRAW_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.DrawOffset"]
  pub const BASE_HOUSING_EVENT_OBJECT_DRAW_OFFSET_OFFSET: usize = 224;
  #[doc = "source-name: HousingEventObject.DrawOffset"]
  pub unsafe fn base_housing_event_object_draw_offset_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_DRAW_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.EntityId"]
  pub const BASE_HOUSING_EVENT_OBJECT_ENTITY_ID_OFFSET: usize = 120;
  #[doc = "source-name: HousingEventObject.EntityId"]
  pub unsafe fn base_housing_event_object_entity_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_ENTITY_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.EventHandler"]
  pub const BASE_HOUSING_EVENT_OBJECT_EVENT_HANDLER_OFFSET: usize = 352;
  #[doc = "source-name: HousingEventObject.EventHandler"]
  pub unsafe fn base_housing_event_object_event_handler_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventHandler {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_EVENT_HANDLER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.EventId"]
  pub const BASE_HOUSING_EVENT_OBJECT_EVENT_ID_OFFSET: usize = 244;
  #[doc = "source-name: HousingEventObject.EventId"]
  pub unsafe fn base_housing_event_object_event_id_ptr(&self) -> *const crate::native::client::game::event::EventId {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_EVENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.EventState"]
  pub const BASE_HOUSING_EVENT_OBJECT_EVENT_STATE_OFFSET: usize = 112;
  #[doc = "source-name: HousingEventObject.EventState"]
  pub unsafe fn base_housing_event_object_event_state_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_EVENT_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.FateId"]
  pub const BASE_HOUSING_EVENT_OBJECT_FATE_ID_OFFSET: usize = 248;
  #[doc = "source-name: HousingEventObject.FateId"]
  pub unsafe fn base_housing_event_object_fate_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_FATE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.GimmickId"]
  pub const BASE_HOUSING_EVENT_OBJECT_GIMMICK_ID_OFFSET: usize = 128;
  #[doc = "source-name: HousingEventObject.GimmickId"]
  pub unsafe fn base_housing_event_object_gimmick_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_GIMMICK_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.Height"]
  pub const BASE_HOUSING_EVENT_OBJECT_HEIGHT_OFFSET: usize = 200;
  #[doc = "source-name: HousingEventObject.Height"]
  pub unsafe fn base_housing_event_object_height_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_HEIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.HitboxRadius"]
  pub const BASE_HOUSING_EVENT_OBJECT_HITBOX_RADIUS_OFFSET: usize = 208;
  #[doc = "source-name: HousingEventObject.HitboxRadius"]
  pub unsafe fn base_housing_event_object_hitbox_radius_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_HITBOX_RADIUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.HousingFurnitureIndex"]
  pub const BASE_HOUSING_EVENT_OBJECT_HOUSING_FURNITURE_INDEX_OFFSET: usize = 430;
  #[doc = "source-name: HousingEventObject.HousingFurnitureIndex"]
  pub unsafe fn base_housing_event_object_housing_furniture_index_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_HOUSING_FURNITURE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.HousingObject"]
  pub const BASE_HOUSING_EVENT_OBJECT_HOUSING_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: HousingEventObject.HousingObject"]
  pub unsafe fn base_housing_event_object_housing_object_ptr(
    &self
  ) -> *const crate::native::client::game::object::HousingObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_HOUSING_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.HousingObjectId"]
  pub const BASE_HOUSING_EVENT_OBJECT_HOUSING_OBJECT_ID_OFFSET: usize = 424;
  #[doc = "source-name: HousingEventObject.HousingObjectId"]
  pub unsafe fn base_housing_event_object_housing_object_id_ptr(
    &self
  ) -> *const crate::native::client::game::object::HousingObjectId {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_HOUSING_OBJECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.LayoutId"]
  pub const BASE_HOUSING_EVENT_OBJECT_LAYOUT_ID_OFFSET: usize = 124;
  #[doc = "source-name: HousingEventObject.LayoutId"]
  pub unsafe fn base_housing_event_object_layout_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_LAYOUT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.LuaActor"]
  pub const BASE_HOUSING_EVENT_OBJECT_LUA_ACTOR_OFFSET: usize = 344;
  #[doc = "source-name: HousingEventObject.LuaActor"]
  pub unsafe fn base_housing_event_object_lua_actor_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::LuaActor {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_LUA_ACTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.NamePlateIconId"]
  pub const BASE_HOUSING_EVENT_OBJECT_NAME_PLATE_ICON_ID_OFFSET: usize = 272;
  #[doc = "source-name: HousingEventObject.NamePlateIconId"]
  pub unsafe fn base_housing_event_object_name_plate_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_NAME_PLATE_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.NameplateOffset"]
  pub const BASE_HOUSING_EVENT_OBJECT_NAMEPLATE_OFFSET_OFFSET: usize = 288;
  #[doc = "source-name: HousingEventObject.NameplateOffset"]
  pub unsafe fn base_housing_event_object_nameplate_offset_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_NAMEPLATE_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.NameplateOffsetScaleMultiplier"]
  pub const BASE_HOUSING_EVENT_OBJECT_NAMEPLATE_OFFSET_SCALE_MULTIPLIER_OFFSET: usize = 364;
  #[doc = "source-name: HousingEventObject.NameplateOffsetScaleMultiplier"]
  pub unsafe fn base_housing_event_object_nameplate_offset_scale_multiplier_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_NAMEPLATE_OFFSET_SCALE_MULTIPLIER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.NameplateOffsetTarget"]
  pub const BASE_HOUSING_EVENT_OBJECT_NAMEPLATE_OFFSET_TARGET_OFFSET: usize = 368;
  #[doc = "source-name: HousingEventObject.NameplateOffsetTarget"]
  pub unsafe fn base_housing_event_object_nameplate_offset_target_ptr(
    &self
  ) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_NAMEPLATE_OFFSET_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.NextDistance"]
  pub const BASE_HOUSING_EVENT_OBJECT_NEXT_DISTANCE_OFFSET: usize = 150;
  #[doc = "source-name: HousingEventObject.NextDistance"]
  pub unsafe fn base_housing_event_object_next_distance_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_NEXT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.NextTargetStatus"]
  pub const BASE_HOUSING_EVENT_OBJECT_NEXT_TARGET_STATUS_OFFSET: usize = 149;
  #[doc = "source-name: HousingEventObject.NextTargetStatus"]
  pub unsafe fn base_housing_event_object_next_target_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_NEXT_TARGET_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.ObjectIndex"]
  pub const BASE_HOUSING_EVENT_OBJECT_OBJECT_INDEX_OFFSET: usize = 140;
  #[doc = "source-name: HousingEventObject.ObjectIndex"]
  pub unsafe fn base_housing_event_object_object_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_OBJECT_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.ObjectKind"]
  pub const BASE_HOUSING_EVENT_OBJECT_OBJECT_KIND_OFFSET: usize = 144;
  #[doc = "source-name: HousingEventObject.ObjectKind"]
  pub unsafe fn base_housing_event_object_object_kind_ptr(
    &self
  ) -> *const crate::native::client::game::object::ObjectKind {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_OBJECT_KIND_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.OwnerId"]
  pub const BASE_HOUSING_EVENT_OBJECT_OWNER_ID_OFFSET: usize = 136;
  #[doc = "source-name: HousingEventObject.OwnerId"]
  pub unsafe fn base_housing_event_object_owner_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_OWNER_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.Position"]
  pub const BASE_HOUSING_EVENT_OBJECT_POSITION_OFFSET: usize = 176;
  #[doc = "source-name: HousingEventObject.Position"]
  pub unsafe fn base_housing_event_object_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.RenderFlags"]
  pub const BASE_HOUSING_EVENT_OBJECT_RENDER_FLAGS_OFFSET: usize = 280;
  #[doc = "source-name: HousingEventObject.RenderFlags"]
  pub unsafe fn base_housing_event_object_render_flags_ptr(
    &self
  ) -> *const crate::native::client::game::object::VisibilityFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_RENDER_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.Rotation"]
  pub const BASE_HOUSING_EVENT_OBJECT_ROTATION_OFFSET: usize = 192;
  #[doc = "source-name: HousingEventObject.Rotation"]
  pub unsafe fn base_housing_event_object_rotation_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.Scale"]
  pub const BASE_HOUSING_EVENT_OBJECT_SCALE_OFFSET: usize = 196;
  #[doc = "source-name: HousingEventObject.Scale"]
  pub unsafe fn base_housing_event_object_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.Sex"]
  pub const BASE_HOUSING_EVENT_OBJECT_SEX_OFFSET: usize = 146;
  #[doc = "source-name: HousingEventObject.Sex"]
  pub unsafe fn base_housing_event_object_sex_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_SEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.SharedGroupLayoutInstance"]
  pub const BASE_HOUSING_EVENT_OBJECT_SHARED_GROUP_LAYOUT_INSTANCE_OFFSET: usize = 264;
  #[doc = "source-name: HousingEventObject.SharedGroupLayoutInstance"]
  pub unsafe fn base_housing_event_object_shared_group_layout_instance_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_SHARED_GROUP_LAYOUT_INSTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.SubKind"]
  pub const BASE_HOUSING_EVENT_OBJECT_SUB_KIND_OFFSET: usize = 145;
  #[doc = "source-name: HousingEventObject.SubKind"]
  pub unsafe fn base_housing_event_object_sub_kind_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_SUB_KIND_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.TargetStatus"]
  pub const BASE_HOUSING_EVENT_OBJECT_TARGET_STATUS_OFFSET: usize = 149;
  #[doc = "source-name: HousingEventObject.TargetStatus"]
  pub unsafe fn base_housing_event_object_target_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_TARGET_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.TargetableStatus"]
  pub const BASE_HOUSING_EVENT_OBJECT_TARGETABLE_STATUS_OFFSET: usize = 154;
  #[doc = "source-name: HousingEventObject.TargetableStatus"]
  pub unsafe fn base_housing_event_object_targetable_status_ptr(
    &self
  ) -> *const crate::native::client::game::object::ObjectTargetableFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_TARGETABLE_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.UpdateFlags"]
  pub const BASE_HOUSING_EVENT_OBJECT_UPDATE_FLAGS_OFFSET: usize = 155;
  #[doc = "source-name: HousingEventObject.UpdateFlags"]
  pub unsafe fn base_housing_event_object_update_flags_ptr(
    &self
  ) -> *const crate::native::client::game::object::ObjectUpdateFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_UPDATE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.VfxScale"]
  pub const BASE_HOUSING_EVENT_OBJECT_VFX_SCALE_OFFSET: usize = 204;
  #[doc = "source-name: HousingEventObject.VfxScale"]
  pub unsafe fn base_housing_event_object_vfx_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_VFX_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.VirtualTable"]
  pub const BASE_HOUSING_EVENT_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: HousingEventObject.VirtualTable"]
  pub unsafe fn base_housing_event_object_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::housing_event_object_members::HousingEventObjectVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.Visibility"]
  pub const BASE_HOUSING_EVENT_OBJECT_VISIBILITY_OFFSET: usize = 151;
  #[doc = "source-name: HousingEventObject.Visibility"]
  pub unsafe fn base_housing_event_object_visibility_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_VISIBILITY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.YalmDistanceFromPlayerX"]
  pub const BASE_HOUSING_EVENT_OBJECT_YALM_DISTANCE_FROM_PLAYER_X_OFFSET: usize = 148;
  #[doc = "source-name: HousingEventObject.YalmDistanceFromPlayerX"]
  pub unsafe fn base_housing_event_object_yalm_distance_from_player_x_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_YALM_DISTANCE_FROM_PLAYER_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingCombinedObject {
  #[doc = "source-name: HousingEventObject.YalmDistanceFromPlayerZ"]
  pub const BASE_HOUSING_EVENT_OBJECT_YALM_DISTANCE_FROM_PLAYER_Z_OFFSET: usize = 150;
  #[doc = "source-name: HousingEventObject.YalmDistanceFromPlayerZ"]
  pub unsafe fn base_housing_event_object_yalm_distance_from_player_z_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_EVENT_OBJECT_YALM_DISTANCE_FROM_PLAYER_Z_OFFSET)
      .cast()
  }
}
