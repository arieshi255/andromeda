// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Character {
  pub __storage: [u8; 9072]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: AccountId"]
  pub const ACCOUNT_ID_OFFSET: usize = 9040;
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
impl Character {
  #[doc = "source-name: ActorControlFlags"]
  pub const ACTOR_CONTROL_FLAGS_OFFSET: usize = 7400;
  #[doc = "source-name: ActorControlFlags"]
  pub unsafe fn actor_control_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTOR_CONTROL_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: ActorControlFlags"]
  pub unsafe fn set_actor_control_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTOR_CONTROL_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: Alpha"]
  pub const ALPHA_OFFSET: usize = 8936;
  #[doc = "source-name: Alpha"]
  pub unsafe fn alpha(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ALPHA_OFFSET).cast())
  }
  #[doc = "source-name: Alpha"]
  pub unsafe fn set_alpha(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ALPHA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: Balloon"]
  pub const BALLOON_OFFSET: usize = 8672;
  #[doc = "source-name: Balloon"]
  pub unsafe fn balloon(&self) -> crate::native::client::game::Balloon {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BALLOON_OFFSET).cast())
  }
  #[doc = "source-name: Balloon"]
  pub unsafe fn set_balloon(&mut self, value: crate::native::client::game::Balloon) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BALLOON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CastRotation"]
  pub const CAST_ROTATION_OFFSET: usize = 8988;
  #[doc = "source-name: CastRotation"]
  pub unsafe fn cast_rotation(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: CastRotation"]
  pub unsafe fn set_cast_rotation(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAST_ROTATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData"]
  pub const CHARACTER_DATA_OFFSET: usize = 416;
  #[doc = "source-name: CharacterData"]
  pub unsafe fn character_data(&self) -> crate::native::client::game::character::CharacterData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_DATA_OFFSET).cast())
  }
  #[doc = "source-name: CharacterData"]
  pub unsafe fn set_character_data(&mut self, value: crate::native::client::game::character::CharacterData) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHARACTER_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterSetup"]
  pub const CHARACTER_SETUP_OFFSET: usize = 6928;
  #[doc = "source-name: CharacterSetup"]
  pub unsafe fn character_setup(&self) -> crate::native::client::game::character::CharacterSetupContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_SETUP_OFFSET).cast())
  }
  #[doc = "source-name: CharacterSetup"]
  pub unsafe fn set_character_setup(&mut self, value: crate::native::client::game::character::CharacterSetupContainer) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHARACTER_SETUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: ChildObject"]
  pub const CHILD_OBJECT_OFFSET: usize = 8952;
  #[doc = "source-name: ChildObject"]
  pub unsafe fn child_object(&self) -> *mut crate::native::client::game::character::Character {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHILD_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: ChildObject"]
  pub unsafe fn set_child_object(&mut self, value: *mut crate::native::client::game::character::Character) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHILD_OBJECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CompanionData"]
  pub const COMPANION_DATA_OFFSET: usize = 1752;
  #[doc = "source-name: CompanionData"]
  pub unsafe fn companion_data(&self) -> crate::native::client::game::character::CompanionContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPANION_DATA_OFFSET).cast())
  }
  #[doc = "source-name: CompanionData"]
  pub unsafe fn set_companion_data(&mut self, value: crate::native::client::game::character::CompanionContainer) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPANION_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CompanionObject"]
  pub const COMPANION_OBJECT_OFFSET: usize = 8952;
  #[doc = "source-name: CompanionObject"]
  pub unsafe fn companion_object(&self) -> *mut crate::native::client::game::character::Companion {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPANION_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: CompanionObject"]
  pub unsafe fn set_companion_object(&mut self, value: *mut crate::native::client::game::character::Companion) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPANION_OBJECT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CompanionOwnerId"]
  pub const COMPANION_OWNER_ID_OFFSET: usize = 9028;
  #[doc = "source-name: CompanionOwnerId"]
  pub unsafe fn companion_owner_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPANION_OWNER_ID_OFFSET).cast())
  }
  #[doc = "source-name: CompanionOwnerId"]
  pub unsafe fn set_companion_owner_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPANION_OWNER_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: ContentId"]
  pub const CONTENT_ID_OFFSET: usize = 9048;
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
impl Character {
  #[doc = "source-name: CurrentWorld"]
  pub const CURRENT_WORLD_OFFSET: usize = 9056;
  #[doc = "source-name: CurrentWorld"]
  pub unsafe fn current_world(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_WORLD_OFFSET).cast())
  }
  #[doc = "source-name: CurrentWorld"]
  pub unsafe fn set_current_world(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_WORLD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: DrawData"]
  pub const DRAW_DATA_OFFSET: usize = 1784;
  #[doc = "source-name: DrawData"]
  pub unsafe fn draw_data(&self) -> crate::native::client::game::character::DrawDataContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAW_DATA_OFFSET).cast())
  }
  #[doc = "source-name: DrawData"]
  pub unsafe fn set_draw_data(&mut self, value: crate::native::client::game::character::DrawDataContainer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAW_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: Effects"]
  pub const EFFECTS_OFFSET: usize = 6800;
  #[doc = "source-name: Effects"]
  pub unsafe fn effects(&self) -> crate::native::client::game::character::EffectContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EFFECTS_OFFSET).cast())
  }
  #[doc = "source-name: Effects"]
  pub unsafe fn set_effects(&mut self, value: crate::native::client::game::character::EffectContainer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EFFECTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: EmoteController"]
  pub const EMOTE_CONTROLLER_OFFSET: usize = 1584;
  #[doc = "source-name: EmoteController"]
  pub unsafe fn emote_controller(&self) -> crate::native::client::game::control::EmoteController {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EMOTE_CONTROLLER_OFFSET).cast())
  }
  #[doc = "source-name: EmoteController"]
  pub unsafe fn set_emote_controller(&mut self, value: crate::native::client::game::control::EmoteController) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EMOTE_CONTROLLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: EventHandlerNameId"]
  pub const EVENT_HANDLER_NAME_ID_OFFSET: usize = 9020;
  #[doc = "source-name: EventHandlerNameId"]
  pub unsafe fn event_handler_name_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_HANDLER_NAME_ID_OFFSET).cast())
  }
  #[doc = "source-name: EventHandlerNameId"]
  pub unsafe fn set_event_handler_name_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EVENT_HANDLER_NAME_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: EventNpcInstanceId"]
  pub const EVENT_NPC_INSTANCE_ID_OFFSET: usize = 7104;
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
impl Character {
  #[doc = "source-name: Flags628"]
  pub const FLAGS628_OFFSET: usize = 1576;
  #[doc = "source-name: Flags628"]
  pub unsafe fn flags628(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS628_OFFSET).cast())
  }
  #[doc = "source-name: Flags628"]
  pub unsafe fn set_flags628(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS628_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: GMRank"]
  pub const GM_RANK_OFFSET: usize = 9062;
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
impl Character {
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
impl Character {
  #[doc = "source-name: HomeWorld"]
  pub const HOME_WORLD_OFFSET: usize = 9058;
  #[doc = "source-name: HomeWorld"]
  pub unsafe fn home_world(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOME_WORLD_OFFSET).cast())
  }
  #[doc = "source-name: HomeWorld"]
  pub unsafe fn set_home_world(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HOME_WORLD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: LifeSkillContainer"]
  pub const LIFE_SKILL_CONTAINER_OFFSET: usize = 6496;
  #[doc = "source-name: LifeSkillContainer"]
  pub unsafe fn life_skill_container(&self) -> crate::native::client::game::character::LifeSkillContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIFE_SKILL_CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: LifeSkillContainer"]
  pub unsafe fn set_life_skill_container(&mut self, value: crate::native::client::game::character::LifeSkillContainer) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LIFE_SKILL_CONTAINER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: LookAt"]
  pub const LOOK_AT_OFFSET: usize = 3456;
  #[doc = "source-name: LookAt"]
  pub unsafe fn look_at(&self) -> crate::native::client::game::character::LookAtContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOOK_AT_OFFSET).cast())
  }
  #[doc = "source-name: LookAt"]
  pub unsafe fn set_look_at(&mut self, value: crate::native::client::game::character::LookAtContainer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOOK_AT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: Mode"]
  pub const MODE_OFFSET: usize = 9060;
  #[doc = "source-name: Mode"]
  pub unsafe fn mode(&self) -> crate::native::client::game::character::CharacterModes {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODE_OFFSET).cast())
  }
  #[doc = "source-name: Mode"]
  pub unsafe fn set_mode(&mut self, value: crate::native::client::game::character::CharacterModes) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: ModeParam"]
  pub const MODE_PARAM_OFFSET: usize = 9061;
  #[doc = "source-name: ModeParam"]
  pub unsafe fn mode_param(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODE_PARAM_OFFSET).cast())
  }
  #[doc = "source-name: ModeParam"]
  pub unsafe fn set_mode_param(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MODE_PARAM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: ModelContainer"]
  pub const MODEL_CONTAINER_OFFSET: usize = 6952;
  #[doc = "source-name: ModelContainer"]
  pub unsafe fn model_container(&self) -> crate::native::client::game::character::ModelContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: ModelContainer"]
  pub unsafe fn set_model_container(&mut self, value: crate::native::client::game::character::ModelContainer) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MODEL_CONTAINER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: Mount"]
  pub const MOUNT_OFFSET: usize = 1648;
  #[doc = "source-name: Mount"]
  pub unsafe fn mount(&self) -> crate::native::client::game::character::MountContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNT_OFFSET).cast())
  }
  #[doc = "source-name: Mount"]
  pub unsafe fn set_mount(&mut self, value: crate::native::client::game::character::MountContainer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MOUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: MoveController"]
  pub const MOVE_CONTROLLER_OFFSET: usize = 496;
  #[doc = "source-name: MoveController"]
  pub unsafe fn move_controller(&self) -> crate::native::client::game::control::move_control::MoveController {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOVE_CONTROLLER_OFFSET).cast())
  }
  #[doc = "source-name: MoveController"]
  pub unsafe fn set_move_controller(
    &mut self,
    value: crate::native::client::game::control::move_control::MoveController
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOVE_CONTROLLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: MovementState"]
  pub const MOVEMENT_STATE_OFFSET: usize = 1536;
  #[doc = "source-name: MovementState"]
  pub unsafe fn movement_state(&self) -> crate::native::client::game::character::MovementStateOptions {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOVEMENT_STATE_OFFSET).cast())
  }
  #[doc = "source-name: MovementState"]
  pub unsafe fn set_movement_state(&mut self, value: crate::native::client::game::character::MovementStateOptions) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOVEMENT_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: NameId"]
  pub const NAME_ID_OFFSET: usize = 9016;
  #[doc = "source-name: NameId"]
  pub unsafe fn name_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_ID_OFFSET).cast())
  }
  #[doc = "source-name: NameId"]
  pub unsafe fn set_name_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NAME_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: ObjectType"]
  pub const OBJECT_TYPE_OFFSET: usize = 9032;
  #[doc = "source-name: ObjectType"]
  pub unsafe fn object_type(&self) -> crate::native::client::game::object::ObjectType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: ObjectType"]
  pub unsafe fn set_object_type(&mut self, value: crate::native::client::game::object::ObjectType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: OrnamentData"]
  pub const ORNAMENT_DATA_OFFSET: usize = 2400;
  #[doc = "source-name: OrnamentData"]
  pub unsafe fn ornament_data(&self) -> crate::native::client::game::character::OrnamentContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORNAMENT_DATA_OFFSET).cast())
  }
  #[doc = "source-name: OrnamentData"]
  pub unsafe fn set_ornament_data(&mut self, value: crate::native::client::game::character::OrnamentContainer) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ORNAMENT_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: ReaperShroud"]
  pub const REAPER_SHROUD_OFFSET: usize = 2520;
  #[doc = "source-name: ReaperShroud"]
  pub unsafe fn reaper_shroud(&self) -> crate::native::client::game::character::ReaperShroudContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REAPER_SHROUD_OFFSET).cast())
  }
  #[doc = "source-name: ReaperShroud"]
  pub unsafe fn set_reaper_shroud(&mut self, value: crate::native::client::game::character::ReaperShroudContainer) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REAPER_SHROUD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: RelationFlags"]
  pub const RELATION_FLAGS_OFFSET: usize = 7394;
  #[doc = "source-name: RelationFlags"]
  pub unsafe fn relation_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RELATION_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: RelationFlags"]
  pub unsafe fn set_relation_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RELATION_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: RepresentationContainer"]
  pub const REPRESENTATION_CONTAINER_OFFSET: usize = 7040;
  #[doc = "source-name: RepresentationContainer"]
  pub unsafe fn representation_container(&self) -> crate::native::client::game::character::RepresentationContainer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REPRESENTATION_CONTAINER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RepresentationContainer"]
  pub unsafe fn set_representation_container(
    &mut self,
    value: crate::native::client::game::character::RepresentationContainer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REPRESENTATION_CONTAINER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: SoftTargetId"]
  pub const SOFT_TARGET_ID_OFFSET: usize = 8976;
  #[doc = "source-name: SoftTargetId"]
  pub unsafe fn soft_target_id(&self) -> crate::native::client::game::object::GameObjectId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOFT_TARGET_ID_OFFSET).cast())
  }
  #[doc = "source-name: SoftTargetId"]
  pub unsafe fn set_soft_target_id(&mut self, value: crate::native::client::game::object::GameObjectId) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SOFT_TARGET_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: SoundFlags"]
  pub const SOUND_FLAGS_OFFSET: usize = 9067;
  #[doc = "source-name: SoundFlags"]
  pub unsafe fn sound_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOUND_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: SoundFlags"]
  pub unsafe fn set_sound_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SOUND_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: SoundVolumeCategory"]
  pub const SOUND_VOLUME_CATEGORY_OFFSET: usize = 9065;
  #[doc = "source-name: SoundVolumeCategory"]
  pub unsafe fn sound_volume_category(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOUND_VOLUME_CATEGORY_OFFSET).cast())
  }
  #[doc = "source-name: SoundVolumeCategory"]
  pub unsafe fn set_sound_volume_category(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SOUND_VOLUME_CATEGORY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: SoundVolumeCategoryOverride"]
  pub const SOUND_VOLUME_CATEGORY_OVERRIDE_OFFSET: usize = 9066;
  #[doc = "source-name: SoundVolumeCategoryOverride"]
  pub unsafe fn sound_volume_category_override(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SOUND_VOLUME_CATEGORY_OVERRIDE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SoundVolumeCategoryOverride"]
  pub unsafe fn set_sound_volume_category_override(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SOUND_VOLUME_CATEGORY_OVERRIDE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: TargetId"]
  pub const TARGET_ID_OFFSET: usize = 8968;
  #[doc = "source-name: TargetId"]
  pub unsafe fn target_id(&self) -> crate::native::client::game::object::GameObjectId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_ID_OFFSET).cast())
  }
  #[doc = "source-name: TargetId"]
  pub unsafe fn set_target_id(&mut self, value: crate::native::client::game::object::GameObjectId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TARGET_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: TargetStatusContainer"]
  pub const TARGET_STATUS_CONTAINER_OFFSET: usize = 6776;
  #[doc = "source-name: TargetStatusContainer"]
  pub unsafe fn target_status_container(&self) -> crate::native::client::game::character::TargetStatusContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_STATUS_CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: TargetStatusContainer"]
  pub unsafe fn set_target_status_container(
    &mut self,
    value: crate::native::client::game::character::TargetStatusContainer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_STATUS_CONTAINER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: Timeline"]
  pub const TIMELINE_OFFSET: usize = 2608;
  #[doc = "source-name: Timeline"]
  pub unsafe fn timeline(&self) -> crate::native::client::game::character::TimelineContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIMELINE_OFFSET).cast())
  }
  #[doc = "source-name: Timeline"]
  pub unsafe fn set_timeline(&mut self, value: crate::native::client::game::character::TimelineContainer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TIMELINE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: Transformation"]
  pub const TRANSFORMATION_OFFSET: usize = 2520;
  #[doc = "source-name: Transformation"]
  pub unsafe fn transformation(&self) -> crate::native::client::game::character::TransformationContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSFORMATION_OFFSET).cast())
  }
  #[doc = "source-name: Transformation"]
  pub unsafe fn set_transformation(&mut self, value: crate::native::client::game::character::TransformationContainer) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TRANSFORMATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: TransformationNameId"]
  pub const TRANSFORMATION_NAME_ID_OFFSET: usize = 9024;
  #[doc = "source-name: TransformationNameId"]
  pub unsafe fn transformation_name_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSFORMATION_NAME_ID_OFFSET).cast())
  }
  #[doc = "source-name: TransformationNameId"]
  pub unsafe fn set_transformation_name_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TRANSFORMATION_NAME_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: Vfx"]
  pub const VFX_OFFSET: usize = 6536;
  #[doc = "source-name: Vfx"]
  pub unsafe fn vfx(&self) -> crate::native::client::game::character::VfxContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VFX_OFFSET).cast())
  }
  #[doc = "source-name: Vfx"]
  pub unsafe fn set_vfx(&mut self, value: crate::native::client::game::character::VfxContainer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VFX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::character::character_members::CharacterVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::character::character_members::CharacterVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: WeaponFlags"]
  pub const WEAPON_FLAGS_OFFSET: usize = 6528;
  #[doc = "source-name: WeaponFlags"]
  pub unsafe fn weapon_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEAPON_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: WeaponFlags"]
  pub unsafe fn set_weapon_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WEAPON_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: YellBalloon"]
  pub const YELL_BALLOON_OFFSET: usize = 8800;
  #[doc = "source-name: YellBalloon"]
  pub unsafe fn yell_balloon(&self) -> crate::native::client::game::NpcYellBalloon {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::YELL_BALLOON_OFFSET).cast())
  }
  #[doc = "source-name: YellBalloon"]
  pub unsafe fn set_yell_balloon(&mut self, value: crate::native::client::game::NpcYellBalloon) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::YELL_BALLOON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: _freeCompanyTag"]
  pub const _FREE_COMPANY_TAG_OFFSET: usize = 8960;
  #[doc = "source-name: _freeCompanyTag"]
  pub unsafe fn _free_company_tag(&self) -> [u8; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FREE_COMPANY_TAG_OFFSET).cast())
  }
  #[doc = "source-name: _freeCompanyTag"]
  pub unsafe fn set__free_company_tag(&mut self, value: [u8; 7]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_FREE_COMPANY_TAG_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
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
impl Character {
  #[doc = "source-name: CharacterData.Battalion"]
  pub const BASE_CHARACTER_DATA_BATTALION_OFFSET: usize = 465;
  #[doc = "source-name: CharacterData.Battalion"]
  pub unsafe fn base_character_data_battalion_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_BATTALION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.ClassJob"]
  pub const BASE_CHARACTER_DATA_CLASS_JOB_OFFSET: usize = 458;
  #[doc = "source-name: CharacterData.ClassJob"]
  pub unsafe fn base_character_data_class_job_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_CLASS_JOB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.CombatTagType"]
  pub const BASE_CHARACTER_DATA_COMBAT_TAG_TYPE_OFFSET: usize = 469;
  #[doc = "source-name: CharacterData.CombatTagType"]
  pub unsafe fn base_character_data_combat_tag_type_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_COMBAT_TAG_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.CombatTaggerId"]
  pub const BASE_CHARACTER_DATA_COMBAT_TAGGER_ID_OFFSET: usize = 472;
  #[doc = "source-name: CharacterData.CombatTaggerId"]
  pub unsafe fn base_character_data_combat_tagger_id_ptr(
    &self
  ) -> *const crate::native::client::game::object::GameObjectId {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_COMBAT_TAGGER_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.CraftingPoints"]
  pub const BASE_CHARACTER_DATA_CRAFTING_POINTS_OFFSET: usize = 448;
  #[doc = "source-name: CharacterData.CraftingPoints"]
  pub unsafe fn base_character_data_crafting_points_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_CRAFTING_POINTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.Flags"]
  pub const BASE_CHARACTER_DATA_FLAGS_OFFSET: usize = 468;
  #[doc = "source-name: CharacterData.Flags"]
  pub unsafe fn base_character_data_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.GatheringPoints"]
  pub const BASE_CHARACTER_DATA_GATHERING_POINTS_OFFSET: usize = 444;
  #[doc = "source-name: CharacterData.GatheringPoints"]
  pub unsafe fn base_character_data_gathering_points_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_GATHERING_POINTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.Health"]
  pub const BASE_CHARACTER_DATA_HEALTH_OFFSET: usize = 428;
  #[doc = "source-name: CharacterData.Health"]
  pub unsafe fn base_character_data_health_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_HEALTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.Icon"]
  pub const BASE_CHARACTER_DATA_ICON_OFFSET: usize = 460;
  #[doc = "source-name: CharacterData.Icon"]
  pub unsafe fn base_character_data_icon_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_ICON_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.Level"]
  pub const BASE_CHARACTER_DATA_LEVEL_OFFSET: usize = 459;
  #[doc = "source-name: CharacterData.Level"]
  pub unsafe fn base_character_data_level_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_LEVEL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.Mana"]
  pub const BASE_CHARACTER_DATA_MANA_OFFSET: usize = 436;
  #[doc = "source-name: CharacterData.Mana"]
  pub unsafe fn base_character_data_mana_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_MANA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.Map"]
  pub const BASE_CHARACTER_DATA_MAP_OFFSET: usize = 463;
  #[doc = "source-name: CharacterData.Map"]
  pub unsafe fn base_character_data_map_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_MAP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.MaxCraftingPoints"]
  pub const BASE_CHARACTER_DATA_MAX_CRAFTING_POINTS_OFFSET: usize = 450;
  #[doc = "source-name: CharacterData.MaxCraftingPoints"]
  pub unsafe fn base_character_data_max_crafting_points_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_MAX_CRAFTING_POINTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.MaxGatheringPoints"]
  pub const BASE_CHARACTER_DATA_MAX_GATHERING_POINTS_OFFSET: usize = 446;
  #[doc = "source-name: CharacterData.MaxGatheringPoints"]
  pub unsafe fn base_character_data_max_gathering_points_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_MAX_GATHERING_POINTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.MaxHealth"]
  pub const BASE_CHARACTER_DATA_MAX_HEALTH_OFFSET: usize = 432;
  #[doc = "source-name: CharacterData.MaxHealth"]
  pub unsafe fn base_character_data_max_health_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_MAX_HEALTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.MaxMana"]
  pub const BASE_CHARACTER_DATA_MAX_MANA_OFFSET: usize = 440;
  #[doc = "source-name: CharacterData.MaxMana"]
  pub unsafe fn base_character_data_max_mana_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_MAX_MANA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.ModelScale"]
  pub const BASE_CHARACTER_DATA_MODEL_SCALE_OFFSET: usize = 424;
  #[doc = "source-name: CharacterData.ModelScale"]
  pub unsafe fn base_character_data_model_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_MODEL_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.OnlineStatus"]
  pub const BASE_CHARACTER_DATA_ONLINE_STATUS_OFFSET: usize = 464;
  #[doc = "source-name: CharacterData.OnlineStatus"]
  pub unsafe fn base_character_data_online_status_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_ONLINE_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.SEPack"]
  pub const BASE_CHARACTER_DATA_SE_PACK_OFFSET: usize = 461;
  #[doc = "source-name: CharacterData.SEPack"]
  pub unsafe fn base_character_data_se_pack_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_SE_PACK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.ShieldValue"]
  pub const BASE_CHARACTER_DATA_SHIELD_VALUE_OFFSET: usize = 462;
  #[doc = "source-name: CharacterData.ShieldValue"]
  pub unsafe fn base_character_data_shield_value_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_SHIELD_VALUE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.StatusLoopVfxId"]
  pub const BASE_CHARACTER_DATA_STATUS_LOOP_VFX_ID_OFFSET: usize = 456;
  #[doc = "source-name: CharacterData.StatusLoopVfxId"]
  pub unsafe fn base_character_data_status_loop_vfx_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_STATUS_LOOP_VFX_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.TitleId"]
  pub const BASE_CHARACTER_DATA_TITLE_ID_OFFSET: usize = 454;
  #[doc = "source-name: CharacterData.TitleId"]
  pub unsafe fn base_character_data_title_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_TITLE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.TransformationId"]
  pub const BASE_CHARACTER_DATA_TRANSFORMATION_ID_OFFSET: usize = 452;
  #[doc = "source-name: CharacterData.TransformationId"]
  pub unsafe fn base_character_data_transformation_id_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_TRANSFORMATION_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.Unk32"]
  pub const BASE_CHARACTER_DATA_UNK32_OFFSET: usize = 466;
  #[doc = "source-name: CharacterData.Unk32"]
  pub unsafe fn base_character_data_unk32_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_UNK32_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.Unk33"]
  pub const BASE_CHARACTER_DATA_UNK33_OFFSET: usize = 467;
  #[doc = "source-name: CharacterData.Unk33"]
  pub unsafe fn base_character_data_unk33_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_UNK33_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Character {
  #[doc = "source-name: CharacterData.VirtualTable"]
  pub const BASE_CHARACTER_DATA_VIRTUAL_TABLE_OFFSET: usize = 416;
  #[doc = "source-name: CharacterData.VirtualTable"]
  pub unsafe fn base_character_data_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::character::character_data_members::CharacterDataVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_DATA_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CharacterModes(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: AnimLock"]
  pub const ANIM_LOCK: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: Carrying"]
  pub const CARRYING: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: Crafting"]
  pub const CRAFTING: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: Dead"]
  pub const DEAD: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: EmoteLoop"]
  pub const EMOTE_LOOP: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: Gathering"]
  pub const GATHERING: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: InPositionLoop"]
  pub const IN_POSITION_LOOP: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: Lovm"]
  pub const LOVM: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: MateriaAttach"]
  pub const MATERIA_ATTACH: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: Mounted"]
  pub const MOUNTED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: Performance"]
  pub const PERFORMANCE: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: RaceChocobo"]
  pub const RACE_CHOCOBO: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: RidingPillion"]
  pub const RIDING_PILLION: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  #[doc = "source-name: TripleTriad"]
  pub const TRIPLE_TRIAD: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterModes {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct ForayInfo {
  #[doc = "source-name: Level"]
  pub level: u8,
  #[doc = "source-name: Element"]
  pub element: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MovementStateOptions(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MovementStateOptions {
  #[doc = "source-name: Diving"]
  pub const DIVING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MovementStateOptions {
  #[doc = "source-name: Flying"]
  pub const FLYING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MovementStateOptions {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MovementStateOptions {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::Character {
  /// source-name: GetActionEffectHandler
  /// Generated native callable for GetActionEffectHandler.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_action_effect_handler_2050a71a12<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::character::ActionEffectHandler, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2050a71a1296>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::game::character::ActionEffectHandler = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::Character {
  /// source-name: GetCastInfo2
  /// Generated native callable for GetCastInfo2.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_cast_info2_7fb331a061<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::character::CastInfo, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7fb331a06148>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::client::game::character::CastInfo =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::Character {
  /// source-name: GetCastInfo
  /// Generated native callable for GetCastInfo.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_cast_info_223a2652f0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::character::CastInfo, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_223a2652f056>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::client::game::character::CastInfo =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::Character {
  /// source-name: GetForayInfo2
  /// Generated native callable for GetForayInfo2.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_foray_info2_6d033ec086<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::character::ForayInfo, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6d033ec0865c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::client::game::character::ForayInfo =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::Character {
  /// source-name: GetForayInfo
  /// Generated native callable for GetForayInfo.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_foray_info_f0f1cb2877<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::character::ForayInfo, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f0f1cb287737>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::client::game::character::ForayInfo =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}