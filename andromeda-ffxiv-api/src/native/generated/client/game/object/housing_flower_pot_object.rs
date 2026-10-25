// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HousingFlowerPotObject {
  pub __storage: [u8; 464]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject"]
  pub const HOUSING_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: HousingObject"]
  pub unsafe fn housing_object(&self) -> crate::native::client::game::object::HousingObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOUSING_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: HousingObject"]
  pub unsafe fn set_housing_object(&mut self, value: crate::native::client::game::object::HousingObject) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOUSING_OBJECT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::object::housing_flower_pot_object_members::HousingFlowerPotObjectVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::object::housing_flower_pot_object_members::HousingFlowerPotObjectVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.BaseId"]
  pub const BASE_HOUSING_OBJECT_BASE_ID_OFFSET: usize = 132;
  #[doc = "source-name: HousingObject.BaseId"]
  pub unsafe fn base_housing_object_base_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.BattleNpcSubKind"]
  pub const BASE_HOUSING_OBJECT_BATTLE_NPC_SUB_KIND_OFFSET: usize = 145;
  #[doc = "source-name: HousingObject.BattleNpcSubKind"]
  pub unsafe fn base_housing_object_battle_npc_sub_kind_ptr(
    &self
  ) -> *const crate::native::client::game::object::BattleNpcSubKind {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_BATTLE_NPC_SUB_KIND_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.CameraOffset"]
  pub const BASE_HOUSING_OBJECT_CAMERA_OFFSET_OFFSET: usize = 304;
  #[doc = "source-name: HousingObject.CameraOffset"]
  pub unsafe fn base_housing_object_camera_offset_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_CAMERA_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.CameraOffsetTarget"]
  pub const BASE_HOUSING_OBJECT_CAMERA_OFFSET_TARGET_OFFSET: usize = 384;
  #[doc = "source-name: HousingObject.CameraOffsetTarget"]
  pub unsafe fn base_housing_object_camera_offset_target_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_CAMERA_OFFSET_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.CurrentDistance"]
  pub const BASE_HOUSING_OBJECT_CURRENT_DISTANCE_OFFSET: usize = 148;
  #[doc = "source-name: HousingObject.CurrentDistance"]
  pub unsafe fn base_housing_object_current_distance_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_CURRENT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.CurrentTargetStatus"]
  pub const BASE_HOUSING_OBJECT_CURRENT_TARGET_STATUS_OFFSET: usize = 147;
  #[doc = "source-name: HousingObject.CurrentTargetStatus"]
  pub unsafe fn base_housing_object_current_target_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_CURRENT_TARGET_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.DefaultPosition"]
  pub const BASE_HOUSING_OBJECT_DEFAULT_POSITION_OFFSET: usize = 16;
  #[doc = "source-name: HousingObject.DefaultPosition"]
  pub unsafe fn base_housing_object_default_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_DEFAULT_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.DefaultRotation"]
  pub const BASE_HOUSING_OBJECT_DEFAULT_ROTATION_OFFSET: usize = 32;
  #[doc = "source-name: HousingObject.DefaultRotation"]
  pub unsafe fn base_housing_object_default_rotation_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_DEFAULT_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.DrawObject"]
  pub const BASE_HOUSING_OBJECT_DRAW_OBJECT_OFFSET: usize = 256;
  #[doc = "source-name: HousingObject.DrawObject"]
  pub unsafe fn base_housing_object_draw_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::DrawObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_DRAW_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.DrawOffset"]
  pub const BASE_HOUSING_OBJECT_DRAW_OFFSET_OFFSET: usize = 224;
  #[doc = "source-name: HousingObject.DrawOffset"]
  pub unsafe fn base_housing_object_draw_offset_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_DRAW_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.EntityId"]
  pub const BASE_HOUSING_OBJECT_ENTITY_ID_OFFSET: usize = 120;
  #[doc = "source-name: HousingObject.EntityId"]
  pub unsafe fn base_housing_object_entity_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_ENTITY_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.EventHandler"]
  pub const BASE_HOUSING_OBJECT_EVENT_HANDLER_OFFSET: usize = 352;
  #[doc = "source-name: HousingObject.EventHandler"]
  pub unsafe fn base_housing_object_event_handler_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventHandler {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_EVENT_HANDLER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.EventId"]
  pub const BASE_HOUSING_OBJECT_EVENT_ID_OFFSET: usize = 244;
  #[doc = "source-name: HousingObject.EventId"]
  pub unsafe fn base_housing_object_event_id_ptr(&self) -> *const crate::native::client::game::event::EventId {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_EVENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.EventState"]
  pub const BASE_HOUSING_OBJECT_EVENT_STATE_OFFSET: usize = 112;
  #[doc = "source-name: HousingObject.EventState"]
  pub unsafe fn base_housing_object_event_state_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_EVENT_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.FateId"]
  pub const BASE_HOUSING_OBJECT_FATE_ID_OFFSET: usize = 248;
  #[doc = "source-name: HousingObject.FateId"]
  pub unsafe fn base_housing_object_fate_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_FATE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.GameObject"]
  pub const BASE_HOUSING_OBJECT_GAME_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: HousingObject.GameObject"]
  pub unsafe fn base_housing_object_game_object_ptr(&self) -> *const crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.GimmickId"]
  pub const BASE_HOUSING_OBJECT_GIMMICK_ID_OFFSET: usize = 128;
  #[doc = "source-name: HousingObject.GimmickId"]
  pub unsafe fn base_housing_object_gimmick_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_GIMMICK_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.Height"]
  pub const BASE_HOUSING_OBJECT_HEIGHT_OFFSET: usize = 200;
  #[doc = "source-name: HousingObject.Height"]
  pub unsafe fn base_housing_object_height_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_HEIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.HitboxRadius"]
  pub const BASE_HOUSING_OBJECT_HITBOX_RADIUS_OFFSET: usize = 208;
  #[doc = "source-name: HousingObject.HitboxRadius"]
  pub unsafe fn base_housing_object_hitbox_radius_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_HITBOX_RADIUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.HousingEventListener"]
  pub const BASE_HOUSING_OBJECT_HOUSING_EVENT_LISTENER_OFFSET: usize = 416;
  #[doc = "source-name: HousingObject.HousingEventListener"]
  pub unsafe fn base_housing_object_housing_event_listener_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::housing::HousingEventListener {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_HOUSING_EVENT_LISTENER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.HousingFurnitureIndex"]
  pub const BASE_HOUSING_OBJECT_HOUSING_FURNITURE_INDEX_OFFSET: usize = 430;
  #[doc = "source-name: HousingObject.HousingFurnitureIndex"]
  pub unsafe fn base_housing_object_housing_furniture_index_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_HOUSING_FURNITURE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.HousingObjectId"]
  pub const BASE_HOUSING_OBJECT_HOUSING_OBJECT_ID_OFFSET: usize = 424;
  #[doc = "source-name: HousingObject.HousingObjectId"]
  pub unsafe fn base_housing_object_housing_object_id_ptr(
    &self
  ) -> *const crate::native::client::game::object::HousingObjectId {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_HOUSING_OBJECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.LayoutId"]
  pub const BASE_HOUSING_OBJECT_LAYOUT_ID_OFFSET: usize = 124;
  #[doc = "source-name: HousingObject.LayoutId"]
  pub unsafe fn base_housing_object_layout_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_LAYOUT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.LuaActor"]
  pub const BASE_HOUSING_OBJECT_LUA_ACTOR_OFFSET: usize = 344;
  #[doc = "source-name: HousingObject.LuaActor"]
  pub unsafe fn base_housing_object_lua_actor_ptr(&self) -> *const *mut crate::native::client::game::event::LuaActor {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_LUA_ACTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.NamePlateIconId"]
  pub const BASE_HOUSING_OBJECT_NAME_PLATE_ICON_ID_OFFSET: usize = 272;
  #[doc = "source-name: HousingObject.NamePlateIconId"]
  pub unsafe fn base_housing_object_name_plate_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_NAME_PLATE_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.NameplateOffset"]
  pub const BASE_HOUSING_OBJECT_NAMEPLATE_OFFSET_OFFSET: usize = 288;
  #[doc = "source-name: HousingObject.NameplateOffset"]
  pub unsafe fn base_housing_object_nameplate_offset_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_NAMEPLATE_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.NameplateOffsetScaleMultiplier"]
  pub const BASE_HOUSING_OBJECT_NAMEPLATE_OFFSET_SCALE_MULTIPLIER_OFFSET: usize = 364;
  #[doc = "source-name: HousingObject.NameplateOffsetScaleMultiplier"]
  pub unsafe fn base_housing_object_nameplate_offset_scale_multiplier_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_NAMEPLATE_OFFSET_SCALE_MULTIPLIER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.NameplateOffsetTarget"]
  pub const BASE_HOUSING_OBJECT_NAMEPLATE_OFFSET_TARGET_OFFSET: usize = 368;
  #[doc = "source-name: HousingObject.NameplateOffsetTarget"]
  pub unsafe fn base_housing_object_nameplate_offset_target_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_NAMEPLATE_OFFSET_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.NextDistance"]
  pub const BASE_HOUSING_OBJECT_NEXT_DISTANCE_OFFSET: usize = 150;
  #[doc = "source-name: HousingObject.NextDistance"]
  pub unsafe fn base_housing_object_next_distance_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_NEXT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.NextTargetStatus"]
  pub const BASE_HOUSING_OBJECT_NEXT_TARGET_STATUS_OFFSET: usize = 149;
  #[doc = "source-name: HousingObject.NextTargetStatus"]
  pub unsafe fn base_housing_object_next_target_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_NEXT_TARGET_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.ObjectIndex"]
  pub const BASE_HOUSING_OBJECT_OBJECT_INDEX_OFFSET: usize = 140;
  #[doc = "source-name: HousingObject.ObjectIndex"]
  pub unsafe fn base_housing_object_object_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_OBJECT_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.ObjectKind"]
  pub const BASE_HOUSING_OBJECT_OBJECT_KIND_OFFSET: usize = 144;
  #[doc = "source-name: HousingObject.ObjectKind"]
  pub unsafe fn base_housing_object_object_kind_ptr(&self) -> *const crate::native::client::game::object::ObjectKind {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_OBJECT_KIND_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.OwnerId"]
  pub const BASE_HOUSING_OBJECT_OWNER_ID_OFFSET: usize = 136;
  #[doc = "source-name: HousingObject.OwnerId"]
  pub unsafe fn base_housing_object_owner_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_OWNER_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.Position"]
  pub const BASE_HOUSING_OBJECT_POSITION_OFFSET: usize = 176;
  #[doc = "source-name: HousingObject.Position"]
  pub unsafe fn base_housing_object_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.RenderFlags"]
  pub const BASE_HOUSING_OBJECT_RENDER_FLAGS_OFFSET: usize = 280;
  #[doc = "source-name: HousingObject.RenderFlags"]
  pub unsafe fn base_housing_object_render_flags_ptr(
    &self
  ) -> *const crate::native::client::game::object::VisibilityFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_RENDER_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.Rotation"]
  pub const BASE_HOUSING_OBJECT_ROTATION_OFFSET: usize = 192;
  #[doc = "source-name: HousingObject.Rotation"]
  pub unsafe fn base_housing_object_rotation_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.Scale"]
  pub const BASE_HOUSING_OBJECT_SCALE_OFFSET: usize = 196;
  #[doc = "source-name: HousingObject.Scale"]
  pub unsafe fn base_housing_object_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.Sex"]
  pub const BASE_HOUSING_OBJECT_SEX_OFFSET: usize = 146;
  #[doc = "source-name: HousingObject.Sex"]
  pub unsafe fn base_housing_object_sex_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_SEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.SharedGroupLayoutInstance"]
  pub const BASE_HOUSING_OBJECT_SHARED_GROUP_LAYOUT_INSTANCE_OFFSET: usize = 264;
  #[doc = "source-name: HousingObject.SharedGroupLayoutInstance"]
  pub unsafe fn base_housing_object_shared_group_layout_instance_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_SHARED_GROUP_LAYOUT_INSTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.SubKind"]
  pub const BASE_HOUSING_OBJECT_SUB_KIND_OFFSET: usize = 145;
  #[doc = "source-name: HousingObject.SubKind"]
  pub unsafe fn base_housing_object_sub_kind_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_SUB_KIND_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.TargetStatus"]
  pub const BASE_HOUSING_OBJECT_TARGET_STATUS_OFFSET: usize = 149;
  #[doc = "source-name: HousingObject.TargetStatus"]
  pub unsafe fn base_housing_object_target_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_TARGET_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.TargetableStatus"]
  pub const BASE_HOUSING_OBJECT_TARGETABLE_STATUS_OFFSET: usize = 154;
  #[doc = "source-name: HousingObject.TargetableStatus"]
  pub unsafe fn base_housing_object_targetable_status_ptr(
    &self
  ) -> *const crate::native::client::game::object::ObjectTargetableFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_TARGETABLE_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.UpdateFlags"]
  pub const BASE_HOUSING_OBJECT_UPDATE_FLAGS_OFFSET: usize = 155;
  #[doc = "source-name: HousingObject.UpdateFlags"]
  pub unsafe fn base_housing_object_update_flags_ptr(
    &self
  ) -> *const crate::native::client::game::object::ObjectUpdateFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_UPDATE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.VfxScale"]
  pub const BASE_HOUSING_OBJECT_VFX_SCALE_OFFSET: usize = 204;
  #[doc = "source-name: HousingObject.VfxScale"]
  pub unsafe fn base_housing_object_vfx_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_VFX_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.VirtualTable"]
  pub const BASE_HOUSING_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: HousingObject.VirtualTable"]
  pub unsafe fn base_housing_object_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::housing_object_members::HousingObjectVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.Visibility"]
  pub const BASE_HOUSING_OBJECT_VISIBILITY_OFFSET: usize = 151;
  #[doc = "source-name: HousingObject.Visibility"]
  pub unsafe fn base_housing_object_visibility_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_VISIBILITY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.YalmDistanceFromPlayerX"]
  pub const BASE_HOUSING_OBJECT_YALM_DISTANCE_FROM_PLAYER_X_OFFSET: usize = 148;
  #[doc = "source-name: HousingObject.YalmDistanceFromPlayerX"]
  pub unsafe fn base_housing_object_yalm_distance_from_player_x_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_YALM_DISTANCE_FROM_PLAYER_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingFlowerPotObject {
  #[doc = "source-name: HousingObject.YalmDistanceFromPlayerZ"]
  pub const BASE_HOUSING_OBJECT_YALM_DISTANCE_FROM_PLAYER_Z_OFFSET: usize = 150;
  #[doc = "source-name: HousingObject.YalmDistanceFromPlayerZ"]
  pub unsafe fn base_housing_object_yalm_distance_from_player_z_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_OBJECT_YALM_DISTANCE_FROM_PLAYER_Z_OFFSET)
      .cast()
  }
}
