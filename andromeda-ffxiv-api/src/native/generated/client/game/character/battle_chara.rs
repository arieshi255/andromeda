// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BattleChara {
  pub __storage: [u8; 14352]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: ActionEffectHandler"]
  pub const ACTION_EFFECT_HANDLER_OFFSET: usize = 10496;
  #[doc = "source-name: ActionEffectHandler"]
  pub unsafe fn action_effect_handler(&self) -> crate::native::client::game::character::ActionEffectHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_EFFECT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: ActionEffectHandler"]
  pub unsafe fn set_action_effect_handler(
    &mut self,
    value: crate::native::client::game::character::ActionEffectHandler
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ACTION_EFFECT_HANDLER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: CastInfo"]
  pub const CAST_INFO_OFFSET: usize = 10128;
  #[doc = "source-name: CastInfo"]
  pub unsafe fn cast_info(&self) -> crate::native::client::game::character::CastInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_INFO_OFFSET).cast())
  }
  #[doc = "source-name: CastInfo"]
  pub unsafe fn set_cast_info(&mut self, value: crate::native::client::game::character::CastInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAST_INFO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character"]
  pub const CHARACTER_OFFSET: usize = 0;
  #[doc = "source-name: Character"]
  pub unsafe fn character(&self) -> crate::native::client::game::character::Character {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_OFFSET).cast())
  }
  #[doc = "source-name: Character"]
  pub unsafe fn set_character(&mut self, value: crate::native::client::game::character::Character) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHARACTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: ForayInfo"]
  pub const FORAY_INFO_OFFSET: usize = 14336;
  #[doc = "source-name: ForayInfo"]
  pub unsafe fn foray_info(&self) -> crate::native::client::game::character::ForayInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FORAY_INFO_OFFSET).cast())
  }
  #[doc = "source-name: ForayInfo"]
  pub unsafe fn set_foray_info(&mut self, value: crate::native::client::game::character::ForayInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FORAY_INFO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: ScreenLogManager"]
  pub const SCREEN_LOG_MANAGER_OFFSET: usize = 9072;
  #[doc = "source-name: ScreenLogManager"]
  pub unsafe fn screen_log_manager(
    &self
  ) -> crate::native::std::StdDeque__ffxivclientstructs_ffxiv_client_ui_misc_screenlogentry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_LOG_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: ScreenLogManager"]
  pub unsafe fn set_screen_log_manager(
    &mut self,
    value: crate::native::std::StdDeque__ffxivclientstructs_ffxiv_client_ui_misc_screenlogentry
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCREEN_LOG_MANAGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: StatusManager"]
  pub const STATUS_MANAGER_OFFSET: usize = 9136;
  #[doc = "source-name: StatusManager"]
  pub unsafe fn status_manager(&self) -> crate::native::client::game::StatusManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATUS_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: StatusManager"]
  pub unsafe fn set_status_manager(&mut self, value: crate::native::client::game::StatusManager) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STATUS_MANAGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::character::battle_chara_members::BattleCharaVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::character::battle_chara_members::BattleCharaVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.AccountId"]
  pub const BASE_CHARACTER_ACCOUNT_ID_OFFSET: usize = 9040;
  #[doc = "source-name: Character.AccountId"]
  pub unsafe fn base_character_account_id_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_ACCOUNT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.ActorControlFlags"]
  pub const BASE_CHARACTER_ACTOR_CONTROL_FLAGS_OFFSET: usize = 7400;
  #[doc = "source-name: Character.ActorControlFlags"]
  pub unsafe fn base_character_actor_control_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_ACTOR_CONTROL_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Alpha"]
  pub const BASE_CHARACTER_ALPHA_OFFSET: usize = 8936;
  #[doc = "source-name: Character.Alpha"]
  pub unsafe fn base_character_alpha_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_ALPHA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Balloon"]
  pub const BASE_CHARACTER_BALLOON_OFFSET: usize = 8672;
  #[doc = "source-name: Character.Balloon"]
  pub unsafe fn base_character_balloon_ptr(&self) -> *const crate::native::client::game::Balloon {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BALLOON_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.BaseId"]
  pub const BASE_CHARACTER_BASE_ID_OFFSET: usize = 132;
  #[doc = "source-name: Character.BaseId"]
  pub unsafe fn base_character_base_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Battalion"]
  pub const BASE_CHARACTER_BATTALION_OFFSET: usize = 465;
  #[doc = "source-name: Character.Battalion"]
  pub unsafe fn base_character_battalion_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BATTALION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.BattleNpcSubKind"]
  pub const BASE_CHARACTER_BATTLE_NPC_SUB_KIND_OFFSET: usize = 145;
  #[doc = "source-name: Character.BattleNpcSubKind"]
  pub unsafe fn base_character_battle_npc_sub_kind_ptr(
    &self
  ) -> *const crate::native::client::game::object::BattleNpcSubKind {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BATTLE_NPC_SUB_KIND_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CameraOffset"]
  pub const BASE_CHARACTER_CAMERA_OFFSET_OFFSET: usize = 304;
  #[doc = "source-name: Character.CameraOffset"]
  pub unsafe fn base_character_camera_offset_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_CAMERA_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CameraOffsetTarget"]
  pub const BASE_CHARACTER_CAMERA_OFFSET_TARGET_OFFSET: usize = 384;
  #[doc = "source-name: Character.CameraOffsetTarget"]
  pub unsafe fn base_character_camera_offset_target_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_CAMERA_OFFSET_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CastRotation"]
  pub const BASE_CHARACTER_CAST_ROTATION_OFFSET: usize = 8988;
  #[doc = "source-name: Character.CastRotation"]
  pub unsafe fn base_character_cast_rotation_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_CAST_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CharacterData"]
  pub const BASE_CHARACTER_CHARACTER_DATA_OFFSET: usize = 416;
  #[doc = "source-name: Character.CharacterData"]
  pub unsafe fn base_character_character_data_ptr(
    &self
  ) -> *const crate::native::client::game::character::CharacterData {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_CHARACTER_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CharacterSetup"]
  pub const BASE_CHARACTER_CHARACTER_SETUP_OFFSET: usize = 6928;
  #[doc = "source-name: Character.CharacterSetup"]
  pub unsafe fn base_character_character_setup_ptr(
    &self
  ) -> *const crate::native::client::game::character::CharacterSetupContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_CHARACTER_SETUP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.ChildObject"]
  pub const BASE_CHARACTER_CHILD_OBJECT_OFFSET: usize = 8952;
  #[doc = "source-name: Character.ChildObject"]
  pub unsafe fn base_character_child_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::character::Character {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_CHILD_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.ClassJob"]
  pub const BASE_CHARACTER_CLASS_JOB_OFFSET: usize = 458;
  #[doc = "source-name: Character.ClassJob"]
  pub unsafe fn base_character_class_job_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_CLASS_JOB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CombatTagType"]
  pub const BASE_CHARACTER_COMBAT_TAG_TYPE_OFFSET: usize = 469;
  #[doc = "source-name: Character.CombatTagType"]
  pub unsafe fn base_character_combat_tag_type_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_COMBAT_TAG_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CombatTaggerId"]
  pub const BASE_CHARACTER_COMBAT_TAGGER_ID_OFFSET: usize = 472;
  #[doc = "source-name: Character.CombatTaggerId"]
  pub unsafe fn base_character_combat_tagger_id_ptr(&self) -> *const crate::native::client::game::object::GameObjectId {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_COMBAT_TAGGER_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CompanionData"]
  pub const BASE_CHARACTER_COMPANION_DATA_OFFSET: usize = 1752;
  #[doc = "source-name: Character.CompanionData"]
  pub unsafe fn base_character_companion_data_ptr(
    &self
  ) -> *const crate::native::client::game::character::CompanionContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_COMPANION_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CompanionObject"]
  pub const BASE_CHARACTER_COMPANION_OBJECT_OFFSET: usize = 8952;
  #[doc = "source-name: Character.CompanionObject"]
  pub unsafe fn base_character_companion_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::character::Companion {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_COMPANION_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CompanionOwnerId"]
  pub const BASE_CHARACTER_COMPANION_OWNER_ID_OFFSET: usize = 9028;
  #[doc = "source-name: Character.CompanionOwnerId"]
  pub unsafe fn base_character_companion_owner_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_COMPANION_OWNER_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.ContentId"]
  pub const BASE_CHARACTER_CONTENT_ID_OFFSET: usize = 9048;
  #[doc = "source-name: Character.ContentId"]
  pub unsafe fn base_character_content_id_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_CONTENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CraftingPoints"]
  pub const BASE_CHARACTER_CRAFTING_POINTS_OFFSET: usize = 448;
  #[doc = "source-name: Character.CraftingPoints"]
  pub unsafe fn base_character_crafting_points_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_CRAFTING_POINTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CurrentDistance"]
  pub const BASE_CHARACTER_CURRENT_DISTANCE_OFFSET: usize = 148;
  #[doc = "source-name: Character.CurrentDistance"]
  pub unsafe fn base_character_current_distance_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_CURRENT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CurrentTargetStatus"]
  pub const BASE_CHARACTER_CURRENT_TARGET_STATUS_OFFSET: usize = 147;
  #[doc = "source-name: Character.CurrentTargetStatus"]
  pub unsafe fn base_character_current_target_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_CURRENT_TARGET_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.CurrentWorld"]
  pub const BASE_CHARACTER_CURRENT_WORLD_OFFSET: usize = 9056;
  #[doc = "source-name: Character.CurrentWorld"]
  pub unsafe fn base_character_current_world_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_CURRENT_WORLD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.DefaultPosition"]
  pub const BASE_CHARACTER_DEFAULT_POSITION_OFFSET: usize = 16;
  #[doc = "source-name: Character.DefaultPosition"]
  pub unsafe fn base_character_default_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DEFAULT_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.DefaultRotation"]
  pub const BASE_CHARACTER_DEFAULT_ROTATION_OFFSET: usize = 32;
  #[doc = "source-name: Character.DefaultRotation"]
  pub unsafe fn base_character_default_rotation_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DEFAULT_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.DrawData"]
  pub const BASE_CHARACTER_DRAW_DATA_OFFSET: usize = 1784;
  #[doc = "source-name: Character.DrawData"]
  pub unsafe fn base_character_draw_data_ptr(
    &self
  ) -> *const crate::native::client::game::character::DrawDataContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DRAW_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.DrawObject"]
  pub const BASE_CHARACTER_DRAW_OBJECT_OFFSET: usize = 256;
  #[doc = "source-name: Character.DrawObject"]
  pub unsafe fn base_character_draw_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::DrawObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DRAW_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.DrawOffset"]
  pub const BASE_CHARACTER_DRAW_OFFSET_OFFSET: usize = 224;
  #[doc = "source-name: Character.DrawOffset"]
  pub unsafe fn base_character_draw_offset_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DRAW_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Effects"]
  pub const BASE_CHARACTER_EFFECTS_OFFSET: usize = 6800;
  #[doc = "source-name: Character.Effects"]
  pub unsafe fn base_character_effects_ptr(&self) -> *const crate::native::client::game::character::EffectContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_EFFECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.EmoteController"]
  pub const BASE_CHARACTER_EMOTE_CONTROLLER_OFFSET: usize = 1584;
  #[doc = "source-name: Character.EmoteController"]
  pub unsafe fn base_character_emote_controller_ptr(
    &self
  ) -> *const crate::native::client::game::control::EmoteController {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_EMOTE_CONTROLLER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.EntityId"]
  pub const BASE_CHARACTER_ENTITY_ID_OFFSET: usize = 120;
  #[doc = "source-name: Character.EntityId"]
  pub unsafe fn base_character_entity_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_ENTITY_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.EventHandler"]
  pub const BASE_CHARACTER_EVENT_HANDLER_OFFSET: usize = 352;
  #[doc = "source-name: Character.EventHandler"]
  pub unsafe fn base_character_event_handler_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventHandler {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_EVENT_HANDLER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.EventHandlerNameId"]
  pub const BASE_CHARACTER_EVENT_HANDLER_NAME_ID_OFFSET: usize = 9020;
  #[doc = "source-name: Character.EventHandlerNameId"]
  pub unsafe fn base_character_event_handler_name_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_EVENT_HANDLER_NAME_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.EventId"]
  pub const BASE_CHARACTER_EVENT_ID_OFFSET: usize = 244;
  #[doc = "source-name: Character.EventId"]
  pub unsafe fn base_character_event_id_ptr(&self) -> *const crate::native::client::game::event::EventId {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_EVENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.EventNpcInstanceId"]
  pub const BASE_CHARACTER_EVENT_NPC_INSTANCE_ID_OFFSET: usize = 7104;
  #[doc = "source-name: Character.EventNpcInstanceId"]
  pub unsafe fn base_character_event_npc_instance_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_EVENT_NPC_INSTANCE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.EventState"]
  pub const BASE_CHARACTER_EVENT_STATE_OFFSET: usize = 112;
  #[doc = "source-name: Character.EventState"]
  pub unsafe fn base_character_event_state_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_EVENT_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.FateId"]
  pub const BASE_CHARACTER_FATE_ID_OFFSET: usize = 248;
  #[doc = "source-name: Character.FateId"]
  pub unsafe fn base_character_fate_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_FATE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Flags"]
  pub const BASE_CHARACTER_FLAGS_OFFSET: usize = 468;
  #[doc = "source-name: Character.Flags"]
  pub unsafe fn base_character_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Flags628"]
  pub const BASE_CHARACTER_FLAGS628_OFFSET: usize = 1576;
  #[doc = "source-name: Character.Flags628"]
  pub unsafe fn base_character_flags628_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_FLAGS628_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.GMRank"]
  pub const BASE_CHARACTER_GM_RANK_OFFSET: usize = 9062;
  #[doc = "source-name: Character.GMRank"]
  pub unsafe fn base_character_gm_rank_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_GM_RANK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.GameObject"]
  pub const BASE_CHARACTER_GAME_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: Character.GameObject"]
  pub unsafe fn base_character_game_object_ptr(&self) -> *const crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.GatheringPoints"]
  pub const BASE_CHARACTER_GATHERING_POINTS_OFFSET: usize = 444;
  #[doc = "source-name: Character.GatheringPoints"]
  pub unsafe fn base_character_gathering_points_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_GATHERING_POINTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.GimmickId"]
  pub const BASE_CHARACTER_GIMMICK_ID_OFFSET: usize = 128;
  #[doc = "source-name: Character.GimmickId"]
  pub unsafe fn base_character_gimmick_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_GIMMICK_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Health"]
  pub const BASE_CHARACTER_HEALTH_OFFSET: usize = 428;
  #[doc = "source-name: Character.Health"]
  pub unsafe fn base_character_health_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_HEALTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Height"]
  pub const BASE_CHARACTER_HEIGHT_OFFSET: usize = 200;
  #[doc = "source-name: Character.Height"]
  pub unsafe fn base_character_height_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_HEIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.HitboxRadius"]
  pub const BASE_CHARACTER_HITBOX_RADIUS_OFFSET: usize = 208;
  #[doc = "source-name: Character.HitboxRadius"]
  pub unsafe fn base_character_hitbox_radius_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_HITBOX_RADIUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.HomeWorld"]
  pub const BASE_CHARACTER_HOME_WORLD_OFFSET: usize = 9058;
  #[doc = "source-name: Character.HomeWorld"]
  pub unsafe fn base_character_home_world_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_HOME_WORLD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Icon"]
  pub const BASE_CHARACTER_ICON_OFFSET: usize = 460;
  #[doc = "source-name: Character.Icon"]
  pub unsafe fn base_character_icon_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_ICON_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.LayoutId"]
  pub const BASE_CHARACTER_LAYOUT_ID_OFFSET: usize = 124;
  #[doc = "source-name: Character.LayoutId"]
  pub unsafe fn base_character_layout_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Level"]
  pub const BASE_CHARACTER_LEVEL_OFFSET: usize = 459;
  #[doc = "source-name: Character.Level"]
  pub unsafe fn base_character_level_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LEVEL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.LifeSkillContainer"]
  pub const BASE_CHARACTER_LIFE_SKILL_CONTAINER_OFFSET: usize = 6496;
  #[doc = "source-name: Character.LifeSkillContainer"]
  pub unsafe fn base_character_life_skill_container_ptr(
    &self
  ) -> *const crate::native::client::game::character::LifeSkillContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LIFE_SKILL_CONTAINER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.LookAt"]
  pub const BASE_CHARACTER_LOOK_AT_OFFSET: usize = 3456;
  #[doc = "source-name: Character.LookAt"]
  pub unsafe fn base_character_look_at_ptr(&self) -> *const crate::native::client::game::character::LookAtContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LOOK_AT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.LuaActor"]
  pub const BASE_CHARACTER_LUA_ACTOR_OFFSET: usize = 344;
  #[doc = "source-name: Character.LuaActor"]
  pub unsafe fn base_character_lua_actor_ptr(&self) -> *const *mut crate::native::client::game::event::LuaActor {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LUA_ACTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Mana"]
  pub const BASE_CHARACTER_MANA_OFFSET: usize = 436;
  #[doc = "source-name: Character.Mana"]
  pub unsafe fn base_character_mana_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MANA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Map"]
  pub const BASE_CHARACTER_MAP_OFFSET: usize = 463;
  #[doc = "source-name: Character.Map"]
  pub unsafe fn base_character_map_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MAP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.MaxCraftingPoints"]
  pub const BASE_CHARACTER_MAX_CRAFTING_POINTS_OFFSET: usize = 450;
  #[doc = "source-name: Character.MaxCraftingPoints"]
  pub unsafe fn base_character_max_crafting_points_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MAX_CRAFTING_POINTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.MaxGatheringPoints"]
  pub const BASE_CHARACTER_MAX_GATHERING_POINTS_OFFSET: usize = 446;
  #[doc = "source-name: Character.MaxGatheringPoints"]
  pub unsafe fn base_character_max_gathering_points_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MAX_GATHERING_POINTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.MaxHealth"]
  pub const BASE_CHARACTER_MAX_HEALTH_OFFSET: usize = 432;
  #[doc = "source-name: Character.MaxHealth"]
  pub unsafe fn base_character_max_health_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MAX_HEALTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.MaxMana"]
  pub const BASE_CHARACTER_MAX_MANA_OFFSET: usize = 440;
  #[doc = "source-name: Character.MaxMana"]
  pub unsafe fn base_character_max_mana_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MAX_MANA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Mode"]
  pub const BASE_CHARACTER_MODE_OFFSET: usize = 9060;
  #[doc = "source-name: Character.Mode"]
  pub unsafe fn base_character_mode_ptr(&self) -> *const crate::native::client::game::character::CharacterModes {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.ModeParam"]
  pub const BASE_CHARACTER_MODE_PARAM_OFFSET: usize = 9061;
  #[doc = "source-name: Character.ModeParam"]
  pub unsafe fn base_character_mode_param_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MODE_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.ModelContainer"]
  pub const BASE_CHARACTER_MODEL_CONTAINER_OFFSET: usize = 6952;
  #[doc = "source-name: Character.ModelContainer"]
  pub unsafe fn base_character_model_container_ptr(
    &self
  ) -> *const crate::native::client::game::character::ModelContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MODEL_CONTAINER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.ModelScale"]
  pub const BASE_CHARACTER_MODEL_SCALE_OFFSET: usize = 424;
  #[doc = "source-name: Character.ModelScale"]
  pub unsafe fn base_character_model_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MODEL_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Mount"]
  pub const BASE_CHARACTER_MOUNT_OFFSET: usize = 1648;
  #[doc = "source-name: Character.Mount"]
  pub unsafe fn base_character_mount_ptr(&self) -> *const crate::native::client::game::character::MountContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MOUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.MoveController"]
  pub const BASE_CHARACTER_MOVE_CONTROLLER_OFFSET: usize = 496;
  #[doc = "source-name: Character.MoveController"]
  pub unsafe fn base_character_move_controller_ptr(
    &self
  ) -> *const crate::native::client::game::control::move_control::MoveController {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MOVE_CONTROLLER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.MovementState"]
  pub const BASE_CHARACTER_MOVEMENT_STATE_OFFSET: usize = 1536;
  #[doc = "source-name: Character.MovementState"]
  pub unsafe fn base_character_movement_state_ptr(
    &self
  ) -> *const crate::native::client::game::character::MovementStateOptions {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_MOVEMENT_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.NameId"]
  pub const BASE_CHARACTER_NAME_ID_OFFSET: usize = 9016;
  #[doc = "source-name: Character.NameId"]
  pub unsafe fn base_character_name_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_NAME_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.NamePlateIconId"]
  pub const BASE_CHARACTER_NAME_PLATE_ICON_ID_OFFSET: usize = 272;
  #[doc = "source-name: Character.NamePlateIconId"]
  pub unsafe fn base_character_name_plate_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_NAME_PLATE_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.NameplateOffset"]
  pub const BASE_CHARACTER_NAMEPLATE_OFFSET_OFFSET: usize = 288;
  #[doc = "source-name: Character.NameplateOffset"]
  pub unsafe fn base_character_nameplate_offset_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_NAMEPLATE_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.NameplateOffsetScaleMultiplier"]
  pub const BASE_CHARACTER_NAMEPLATE_OFFSET_SCALE_MULTIPLIER_OFFSET: usize = 364;
  #[doc = "source-name: Character.NameplateOffsetScaleMultiplier"]
  pub unsafe fn base_character_nameplate_offset_scale_multiplier_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_NAMEPLATE_OFFSET_SCALE_MULTIPLIER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.NameplateOffsetTarget"]
  pub const BASE_CHARACTER_NAMEPLATE_OFFSET_TARGET_OFFSET: usize = 368;
  #[doc = "source-name: Character.NameplateOffsetTarget"]
  pub unsafe fn base_character_nameplate_offset_target_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_NAMEPLATE_OFFSET_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.NextDistance"]
  pub const BASE_CHARACTER_NEXT_DISTANCE_OFFSET: usize = 150;
  #[doc = "source-name: Character.NextDistance"]
  pub unsafe fn base_character_next_distance_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_NEXT_DISTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.NextTargetStatus"]
  pub const BASE_CHARACTER_NEXT_TARGET_STATUS_OFFSET: usize = 149;
  #[doc = "source-name: Character.NextTargetStatus"]
  pub unsafe fn base_character_next_target_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_NEXT_TARGET_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.ObjectIndex"]
  pub const BASE_CHARACTER_OBJECT_INDEX_OFFSET: usize = 140;
  #[doc = "source-name: Character.ObjectIndex"]
  pub unsafe fn base_character_object_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_OBJECT_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.ObjectKind"]
  pub const BASE_CHARACTER_OBJECT_KIND_OFFSET: usize = 144;
  #[doc = "source-name: Character.ObjectKind"]
  pub unsafe fn base_character_object_kind_ptr(&self) -> *const crate::native::client::game::object::ObjectKind {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_OBJECT_KIND_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.ObjectType"]
  pub const BASE_CHARACTER_OBJECT_TYPE_OFFSET: usize = 9032;
  #[doc = "source-name: Character.ObjectType"]
  pub unsafe fn base_character_object_type_ptr(&self) -> *const crate::native::client::game::object::ObjectType {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_OBJECT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.OnlineStatus"]
  pub const BASE_CHARACTER_ONLINE_STATUS_OFFSET: usize = 464;
  #[doc = "source-name: Character.OnlineStatus"]
  pub unsafe fn base_character_online_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_ONLINE_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.OrnamentData"]
  pub const BASE_CHARACTER_ORNAMENT_DATA_OFFSET: usize = 2400;
  #[doc = "source-name: Character.OrnamentData"]
  pub unsafe fn base_character_ornament_data_ptr(
    &self
  ) -> *const crate::native::client::game::character::OrnamentContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_ORNAMENT_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.OwnerId"]
  pub const BASE_CHARACTER_OWNER_ID_OFFSET: usize = 136;
  #[doc = "source-name: Character.OwnerId"]
  pub unsafe fn base_character_owner_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_OWNER_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Position"]
  pub const BASE_CHARACTER_POSITION_OFFSET: usize = 176;
  #[doc = "source-name: Character.Position"]
  pub unsafe fn base_character_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.ReaperShroud"]
  pub const BASE_CHARACTER_REAPER_SHROUD_OFFSET: usize = 2520;
  #[doc = "source-name: Character.ReaperShroud"]
  pub unsafe fn base_character_reaper_shroud_ptr(
    &self
  ) -> *const crate::native::client::game::character::ReaperShroudContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_REAPER_SHROUD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.RelationFlags"]
  pub const BASE_CHARACTER_RELATION_FLAGS_OFFSET: usize = 7394;
  #[doc = "source-name: Character.RelationFlags"]
  pub unsafe fn base_character_relation_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_RELATION_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.RenderFlags"]
  pub const BASE_CHARACTER_RENDER_FLAGS_OFFSET: usize = 280;
  #[doc = "source-name: Character.RenderFlags"]
  pub unsafe fn base_character_render_flags_ptr(&self) -> *const crate::native::client::game::object::VisibilityFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_RENDER_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.RepresentationContainer"]
  pub const BASE_CHARACTER_REPRESENTATION_CONTAINER_OFFSET: usize = 7040;
  #[doc = "source-name: Character.RepresentationContainer"]
  pub unsafe fn base_character_representation_container_ptr(
    &self
  ) -> *const crate::native::client::game::character::RepresentationContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_REPRESENTATION_CONTAINER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Rotation"]
  pub const BASE_CHARACTER_ROTATION_OFFSET: usize = 192;
  #[doc = "source-name: Character.Rotation"]
  pub unsafe fn base_character_rotation_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.SEPack"]
  pub const BASE_CHARACTER_SE_PACK_OFFSET: usize = 461;
  #[doc = "source-name: Character.SEPack"]
  pub unsafe fn base_character_se_pack_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_SE_PACK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Scale"]
  pub const BASE_CHARACTER_SCALE_OFFSET: usize = 196;
  #[doc = "source-name: Character.Scale"]
  pub unsafe fn base_character_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Sex"]
  pub const BASE_CHARACTER_SEX_OFFSET: usize = 146;
  #[doc = "source-name: Character.Sex"]
  pub unsafe fn base_character_sex_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_SEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.SharedGroupLayoutInstance"]
  pub const BASE_CHARACTER_SHARED_GROUP_LAYOUT_INSTANCE_OFFSET: usize = 264;
  #[doc = "source-name: Character.SharedGroupLayoutInstance"]
  pub unsafe fn base_character_shared_group_layout_instance_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_SHARED_GROUP_LAYOUT_INSTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.ShieldValue"]
  pub const BASE_CHARACTER_SHIELD_VALUE_OFFSET: usize = 462;
  #[doc = "source-name: Character.ShieldValue"]
  pub unsafe fn base_character_shield_value_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_SHIELD_VALUE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.SoftTargetId"]
  pub const BASE_CHARACTER_SOFT_TARGET_ID_OFFSET: usize = 8976;
  #[doc = "source-name: Character.SoftTargetId"]
  pub unsafe fn base_character_soft_target_id_ptr(&self) -> *const crate::native::client::game::object::GameObjectId {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_SOFT_TARGET_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.SoundFlags"]
  pub const BASE_CHARACTER_SOUND_FLAGS_OFFSET: usize = 9067;
  #[doc = "source-name: Character.SoundFlags"]
  pub unsafe fn base_character_sound_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_SOUND_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.SoundVolumeCategory"]
  pub const BASE_CHARACTER_SOUND_VOLUME_CATEGORY_OFFSET: usize = 9065;
  #[doc = "source-name: Character.SoundVolumeCategory"]
  pub unsafe fn base_character_sound_volume_category_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_SOUND_VOLUME_CATEGORY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.SoundVolumeCategoryOverride"]
  pub const BASE_CHARACTER_SOUND_VOLUME_CATEGORY_OVERRIDE_OFFSET: usize = 9066;
  #[doc = "source-name: Character.SoundVolumeCategoryOverride"]
  pub unsafe fn base_character_sound_volume_category_override_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_SOUND_VOLUME_CATEGORY_OVERRIDE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.StatusLoopVfxId"]
  pub const BASE_CHARACTER_STATUS_LOOP_VFX_ID_OFFSET: usize = 456;
  #[doc = "source-name: Character.StatusLoopVfxId"]
  pub unsafe fn base_character_status_loop_vfx_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_STATUS_LOOP_VFX_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.SubKind"]
  pub const BASE_CHARACTER_SUB_KIND_OFFSET: usize = 145;
  #[doc = "source-name: Character.SubKind"]
  pub unsafe fn base_character_sub_kind_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_SUB_KIND_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.TargetId"]
  pub const BASE_CHARACTER_TARGET_ID_OFFSET: usize = 8968;
  #[doc = "source-name: Character.TargetId"]
  pub unsafe fn base_character_target_id_ptr(&self) -> *const crate::native::client::game::object::GameObjectId {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_TARGET_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.TargetStatus"]
  pub const BASE_CHARACTER_TARGET_STATUS_OFFSET: usize = 149;
  #[doc = "source-name: Character.TargetStatus"]
  pub unsafe fn base_character_target_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_TARGET_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.TargetStatusContainer"]
  pub const BASE_CHARACTER_TARGET_STATUS_CONTAINER_OFFSET: usize = 6776;
  #[doc = "source-name: Character.TargetStatusContainer"]
  pub unsafe fn base_character_target_status_container_ptr(
    &self
  ) -> *const crate::native::client::game::character::TargetStatusContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_TARGET_STATUS_CONTAINER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.TargetableStatus"]
  pub const BASE_CHARACTER_TARGETABLE_STATUS_OFFSET: usize = 154;
  #[doc = "source-name: Character.TargetableStatus"]
  pub unsafe fn base_character_targetable_status_ptr(
    &self
  ) -> *const crate::native::client::game::object::ObjectTargetableFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_TARGETABLE_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Timeline"]
  pub const BASE_CHARACTER_TIMELINE_OFFSET: usize = 2608;
  #[doc = "source-name: Character.Timeline"]
  pub unsafe fn base_character_timeline_ptr(&self) -> *const crate::native::client::game::character::TimelineContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_TIMELINE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.TitleId"]
  pub const BASE_CHARACTER_TITLE_ID_OFFSET: usize = 454;
  #[doc = "source-name: Character.TitleId"]
  pub unsafe fn base_character_title_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_TITLE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Transformation"]
  pub const BASE_CHARACTER_TRANSFORMATION_OFFSET: usize = 2520;
  #[doc = "source-name: Character.Transformation"]
  pub unsafe fn base_character_transformation_ptr(
    &self
  ) -> *const crate::native::client::game::character::TransformationContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_TRANSFORMATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.TransformationId"]
  pub const BASE_CHARACTER_TRANSFORMATION_ID_OFFSET: usize = 452;
  #[doc = "source-name: Character.TransformationId"]
  pub unsafe fn base_character_transformation_id_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_TRANSFORMATION_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.TransformationNameId"]
  pub const BASE_CHARACTER_TRANSFORMATION_NAME_ID_OFFSET: usize = 9024;
  #[doc = "source-name: Character.TransformationNameId"]
  pub unsafe fn base_character_transformation_name_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_TRANSFORMATION_NAME_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.UpdateFlags"]
  pub const BASE_CHARACTER_UPDATE_FLAGS_OFFSET: usize = 155;
  #[doc = "source-name: Character.UpdateFlags"]
  pub unsafe fn base_character_update_flags_ptr(
    &self
  ) -> *const crate::native::client::game::object::ObjectUpdateFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_UPDATE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Vfx"]
  pub const BASE_CHARACTER_VFX_OFFSET: usize = 6536;
  #[doc = "source-name: Character.Vfx"]
  pub unsafe fn base_character_vfx_ptr(&self) -> *const crate::native::client::game::character::VfxContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_VFX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.VfxScale"]
  pub const BASE_CHARACTER_VFX_SCALE_OFFSET: usize = 204;
  #[doc = "source-name: Character.VfxScale"]
  pub unsafe fn base_character_vfx_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_VFX_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.VirtualTable"]
  pub const BASE_CHARACTER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Character.VirtualTable"]
  pub unsafe fn base_character_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::character::character_members::CharacterVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.Visibility"]
  pub const BASE_CHARACTER_VISIBILITY_OFFSET: usize = 151;
  #[doc = "source-name: Character.Visibility"]
  pub unsafe fn base_character_visibility_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_VISIBILITY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.WeaponFlags"]
  pub const BASE_CHARACTER_WEAPON_FLAGS_OFFSET: usize = 6528;
  #[doc = "source-name: Character.WeaponFlags"]
  pub unsafe fn base_character_weapon_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_WEAPON_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.YalmDistanceFromPlayerX"]
  pub const BASE_CHARACTER_YALM_DISTANCE_FROM_PLAYER_X_OFFSET: usize = 148;
  #[doc = "source-name: Character.YalmDistanceFromPlayerX"]
  pub unsafe fn base_character_yalm_distance_from_player_x_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_YALM_DISTANCE_FROM_PLAYER_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.YalmDistanceFromPlayerZ"]
  pub const BASE_CHARACTER_YALM_DISTANCE_FROM_PLAYER_Z_OFFSET: usize = 150;
  #[doc = "source-name: Character.YalmDistanceFromPlayerZ"]
  pub unsafe fn base_character_yalm_distance_from_player_z_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_YALM_DISTANCE_FROM_PLAYER_Z_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character.YellBalloon"]
  pub const BASE_CHARACTER_YELL_BALLOON_OFFSET: usize = 8800;
  #[doc = "source-name: Character.YellBalloon"]
  pub unsafe fn base_character_yell_balloon_ptr(&self) -> *const crate::native::client::game::NpcYellBalloon {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_YELL_BALLOON_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  #[doc = "source-name: Character._freeCompanyTag"]
  pub const BASE_CHARACTER__FREE_COMPANY_TAG_OFFSET: usize = 8960;
  #[doc = "source-name: Character._freeCompanyTag"]
  pub unsafe fn base_character__free_company_tag_ptr(&self) -> *const [u8; 7] {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER__FREE_COMPANY_TAG_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::BattleChara {
  /// source-name: RidePillion
  /// Generated native callable for RidePillion.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ride_pillion_662ba1f4bd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    seat_index: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_662ba1f4bd6d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, seat_index) });
    }
  }
}