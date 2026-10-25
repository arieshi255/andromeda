// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Companion {
  pub __storage: [u8; 9328]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Behavior"]
  pub const BEHAVIOR_OFFSET: usize = 9108;
  #[doc = "source-name: Behavior"]
  pub unsafe fn behavior(&self) -> crate::native::client::game::character::CompanionMove {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEHAVIOR_OFFSET).cast())
  }
  #[doc = "source-name: Behavior"]
  pub unsafe fn set_behavior(&mut self, value: crate::native::client::game::character::CompanionMove) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BEHAVIOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: BehaviorSpecial"]
  pub const BEHAVIOR_SPECIAL_OFFSET: usize = 9306;
  #[doc = "source-name: BehaviorSpecial"]
  pub unsafe fn behavior_special(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEHAVIOR_SPECIAL_OFFSET).cast())
  }
  #[doc = "source-name: BehaviorSpecial"]
  pub unsafe fn set_behavior_special(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BEHAVIOR_SPECIAL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: BehaviorState"]
  pub const BEHAVIOR_STATE_OFFSET: usize = 9304;
  #[doc = "source-name: BehaviorState"]
  pub unsafe fn behavior_state(&self) -> crate::native::client::game::character::CompanionBehaviorState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEHAVIOR_STATE_OFFSET).cast())
  }
  #[doc = "source-name: BehaviorState"]
  pub unsafe fn set_behavior_state(&mut self, value: crate::native::client::game::character::CompanionBehaviorState) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BEHAVIOR_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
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
impl Companion {
  #[doc = "source-name: CompanionModel"]
  pub const COMPANION_MODEL_OFFSET: usize = 9076;
  #[doc = "source-name: CompanionModel"]
  pub unsafe fn companion_model(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPANION_MODEL_OFFSET).cast())
  }
  #[doc = "source-name: CompanionModel"]
  pub unsafe fn set_companion_model(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPANION_MODEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: CompanionScale"]
  pub const COMPANION_SCALE_OFFSET: usize = 9080;
  #[doc = "source-name: CompanionScale"]
  pub unsafe fn companion_scale(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPANION_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: CompanionScale"]
  pub unsafe fn set_companion_scale(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPANION_SCALE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: CompanionType"]
  pub const COMPANION_TYPE_OFFSET: usize = 9072;
  #[doc = "source-name: CompanionType"]
  pub unsafe fn companion_type(&self) -> crate::native::client::game::character::CompanionType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPANION_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: CompanionType"]
  pub unsafe fn set_companion_type(&mut self, value: crate::native::client::game::character::CompanionType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPANION_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: CompanionUnknown10"]
  pub const COMPANION_UNKNOWN10_OFFSET: usize = 9110;
  #[doc = "source-name: CompanionUnknown10"]
  pub unsafe fn companion_unknown10(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPANION_UNKNOWN10_OFFSET).cast())
  }
  #[doc = "source-name: CompanionUnknown10"]
  pub unsafe fn set_companion_unknown10(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPANION_UNKNOWN10_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: CompanionUnknown11"]
  pub const COMPANION_UNKNOWN11_OFFSET: usize = 9111;
  #[doc = "source-name: CompanionUnknown11"]
  pub unsafe fn companion_unknown11(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPANION_UNKNOWN11_OFFSET).cast())
  }
  #[doc = "source-name: CompanionUnknown11"]
  pub unsafe fn set_companion_unknown11(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPANION_UNKNOWN11_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: EmoteOwnerObjectIndex"]
  pub const EMOTE_OWNER_OBJECT_INDEX_OFFSET: usize = 9300;
  #[doc = "source-name: EmoteOwnerObjectIndex"]
  pub unsafe fn emote_owner_object_index(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EMOTE_OWNER_OBJECT_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: EmoteOwnerObjectIndex"]
  pub unsafe fn set_emote_owner_object_index(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EMOTE_OWNER_OBJECT_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Enemy"]
  pub const ENEMY_OFFSET: usize = 9122;
  #[doc = "source-name: Enemy"]
  pub unsafe fn enemy(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENEMY_OFFSET).cast())
  }
  #[doc = "source-name: Enemy"]
  pub unsafe fn set_enemy(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENEMY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: FollowMountId"]
  pub const FOLLOW_MOUNT_ID_OFFSET: usize = 9078;
  #[doc = "source-name: FollowMountId"]
  pub unsafe fn follow_mount_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOLLOW_MOUNT_ID_OFFSET).cast())
  }
  #[doc = "source-name: FollowMountId"]
  pub unsafe fn set_follow_mount_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FOLLOW_MOUNT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: FollowMountUnknown0"]
  pub const FOLLOW_MOUNT_UNKNOWN0_OFFSET: usize = 9088;
  #[doc = "source-name: FollowMountUnknown0"]
  pub unsafe fn follow_mount_unknown0(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOLLOW_MOUNT_UNKNOWN0_OFFSET).cast())
  }
  #[doc = "source-name: FollowMountUnknown0"]
  pub unsafe fn set_follow_mount_unknown0(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOLLOW_MOUNT_UNKNOWN0_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: FollowMountUnknown1"]
  pub const FOLLOW_MOUNT_UNKNOWN1_OFFSET: usize = 9092;
  #[doc = "source-name: FollowMountUnknown1"]
  pub unsafe fn follow_mount_unknown1(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOLLOW_MOUNT_UNKNOWN1_OFFSET).cast())
  }
  #[doc = "source-name: FollowMountUnknown1"]
  pub unsafe fn set_follow_mount_unknown1(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOLLOW_MOUNT_UNKNOWN1_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: FollowMountUnknown12"]
  pub const FOLLOW_MOUNT_UNKNOWN12_OFFSET: usize = 9083;
  #[doc = "source-name: FollowMountUnknown12"]
  pub unsafe fn follow_mount_unknown12(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOLLOW_MOUNT_UNKNOWN12_OFFSET).cast())
  }
  #[doc = "source-name: FollowMountUnknown12"]
  pub unsafe fn set_follow_mount_unknown12(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOLLOW_MOUNT_UNKNOWN12_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: FollowMountUnknown13"]
  pub const FOLLOW_MOUNT_UNKNOWN13_OFFSET: usize = 9084;
  #[doc = "source-name: FollowMountUnknown13"]
  pub unsafe fn follow_mount_unknown13(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOLLOW_MOUNT_UNKNOWN13_OFFSET).cast())
  }
  #[doc = "source-name: FollowMountUnknown13"]
  pub unsafe fn set_follow_mount_unknown13(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOLLOW_MOUNT_UNKNOWN13_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: FollowMountUnknown14"]
  pub const FOLLOW_MOUNT_UNKNOWN14_OFFSET: usize = 9085;
  #[doc = "source-name: FollowMountUnknown14"]
  pub unsafe fn follow_mount_unknown14(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOLLOW_MOUNT_UNKNOWN14_OFFSET).cast())
  }
  #[doc = "source-name: FollowMountUnknown14"]
  pub unsafe fn set_follow_mount_unknown14(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOLLOW_MOUNT_UNKNOWN14_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: FollowMountUnknown2"]
  pub const FOLLOW_MOUNT_UNKNOWN2_OFFSET: usize = 9096;
  #[doc = "source-name: FollowMountUnknown2"]
  pub unsafe fn follow_mount_unknown2(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOLLOW_MOUNT_UNKNOWN2_OFFSET).cast())
  }
  #[doc = "source-name: FollowMountUnknown2"]
  pub unsafe fn set_follow_mount_unknown2(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOLLOW_MOUNT_UNKNOWN2_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: FollowMountUnknown3"]
  pub const FOLLOW_MOUNT_UNKNOWN3_OFFSET: usize = 9100;
  #[doc = "source-name: FollowMountUnknown3"]
  pub unsafe fn follow_mount_unknown3(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOLLOW_MOUNT_UNKNOWN3_OFFSET).cast())
  }
  #[doc = "source-name: FollowMountUnknown3"]
  pub unsafe fn set_follow_mount_unknown3(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOLLOW_MOUNT_UNKNOWN3_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: FollowMountUnknown4"]
  pub const FOLLOW_MOUNT_UNKNOWN4_OFFSET: usize = 9104;
  #[doc = "source-name: FollowMountUnknown4"]
  pub unsafe fn follow_mount_unknown4(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOLLOW_MOUNT_UNKNOWN4_OFFSET).cast())
  }
  #[doc = "source-name: FollowMountUnknown4"]
  pub unsafe fn set_follow_mount_unknown4(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOLLOW_MOUNT_UNKNOWN4_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: InactiveBattle"]
  pub const INACTIVE_BATTLE_OFFSET: usize = 9086;
  #[doc = "source-name: InactiveBattle"]
  pub unsafe fn inactive_battle(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INACTIVE_BATTLE_OFFSET).cast())
  }
  #[doc = "source-name: InactiveBattle"]
  pub unsafe fn set_inactive_battle(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INACTIVE_BATTLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: InactiveWandering"]
  pub const INACTIVE_WANDERING_OFFSET: usize = 9087;
  #[doc = "source-name: InactiveWandering"]
  pub unsafe fn inactive_wandering(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INACTIVE_WANDERING_OFFSET).cast())
  }
  #[doc = "source-name: InactiveWandering"]
  pub unsafe fn set_inactive_wandering(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INACTIVE_WANDERING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: IsBattle"]
  pub const IS_BATTLE_OFFSET: usize = 9124;
  #[doc = "source-name: IsBattle"]
  pub unsafe fn is_battle(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_BATTLE_OFFSET).cast())
  }
  #[doc = "source-name: IsBattle"]
  pub unsafe fn set_is_battle(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_BATTLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: IsCompanionUnknown5"]
  pub const IS_COMPANION_UNKNOWN5_OFFSET: usize = 9116;
  #[doc = "source-name: IsCompanionUnknown5"]
  pub unsafe fn is_companion_unknown5(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_COMPANION_UNKNOWN5_OFFSET).cast())
  }
  #[doc = "source-name: IsCompanionUnknown5"]
  pub unsafe fn set_is_companion_unknown5(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_COMPANION_UNKNOWN5_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: IsCompanionUnknown6"]
  pub const IS_COMPANION_UNKNOWN6_OFFSET: usize = 9117;
  #[doc = "source-name: IsCompanionUnknown6"]
  pub unsafe fn is_companion_unknown6(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_COMPANION_UNKNOWN6_OFFSET).cast())
  }
  #[doc = "source-name: IsCompanionUnknown6"]
  pub unsafe fn set_is_companion_unknown6(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_COMPANION_UNKNOWN6_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: IsCompanionUnknown7"]
  pub const IS_COMPANION_UNKNOWN7_OFFSET: usize = 9118;
  #[doc = "source-name: IsCompanionUnknown7"]
  pub unsafe fn is_companion_unknown7(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_COMPANION_UNKNOWN7_OFFSET).cast())
  }
  #[doc = "source-name: IsCompanionUnknown7"]
  pub unsafe fn set_is_companion_unknown7(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_COMPANION_UNKNOWN7_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: IsCompanionUnknown8"]
  pub const IS_COMPANION_UNKNOWN8_OFFSET: usize = 9119;
  #[doc = "source-name: IsCompanionUnknown8"]
  pub unsafe fn is_companion_unknown8(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_COMPANION_UNKNOWN8_OFFSET).cast())
  }
  #[doc = "source-name: IsCompanionUnknown8"]
  pub unsafe fn set_is_companion_unknown8(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_COMPANION_UNKNOWN8_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: IsCompanionUnknown9"]
  pub const IS_COMPANION_UNKNOWN9_OFFSET: usize = 9120;
  #[doc = "source-name: IsCompanionUnknown9"]
  pub unsafe fn is_companion_unknown9(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_COMPANION_UNKNOWN9_OFFSET).cast())
  }
  #[doc = "source-name: IsCompanionUnknown9"]
  pub unsafe fn set_is_companion_unknown9(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_COMPANION_UNKNOWN9_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: IsEmoteFromOwner"]
  pub const IS_EMOTE_FROM_OWNER_OFFSET: usize = 9310;
  #[doc = "source-name: IsEmoteFromOwner"]
  pub unsafe fn is_emote_from_owner(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_EMOTE_FROM_OWNER_OFFSET).cast())
  }
  #[doc = "source-name: IsEmoteFromOwner"]
  pub unsafe fn set_is_emote_from_owner(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_EMOTE_FROM_OWNER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: MoveCooldown"]
  pub const MOVE_COOLDOWN_OFFSET: usize = 9284;
  #[doc = "source-name: MoveCooldown"]
  pub unsafe fn move_cooldown(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOVE_COOLDOWN_OFFSET).cast())
  }
  #[doc = "source-name: MoveCooldown"]
  pub unsafe fn set_move_cooldown(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOVE_COOLDOWN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: MoveDestination"]
  pub const MOVE_DESTINATION_OFFSET: usize = 9168;
  #[doc = "source-name: MoveDestination"]
  pub unsafe fn move_destination(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOVE_DESTINATION_OFFSET).cast())
  }
  #[doc = "source-name: MoveDestination"]
  pub unsafe fn set_move_destination(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOVE_DESTINATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Owner"]
  pub const OWNER_OFFSET: usize = 9216;
  #[doc = "source-name: Owner"]
  pub unsafe fn owner(&self) -> *mut crate::native::client::game::character::BattleChara {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_OFFSET).cast())
  }
  #[doc = "source-name: Owner"]
  pub unsafe fn set_owner(&mut self, value: *mut crate::native::client::game::character::BattleChara) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OWNER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: PlacePosition"]
  pub const PLACE_POSITION_OFFSET: usize = 9200;
  #[doc = "source-name: PlacePosition"]
  pub unsafe fn place_position(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLACE_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: PlacePosition"]
  pub unsafe fn set_place_position(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PLACE_POSITION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Priority"]
  pub const PRIORITY_OFFSET: usize = 9114;
  #[doc = "source-name: Priority"]
  pub unsafe fn priority(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PRIORITY_OFFSET).cast())
  }
  #[doc = "source-name: Priority"]
  pub unsafe fn set_priority(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PRIORITY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: SpawnState"]
  pub const SPAWN_STATE_OFFSET: usize = 9303;
  #[doc = "source-name: SpawnState"]
  pub unsafe fn spawn_state(&self) -> crate::native::client::game::character::CompanionSpawnState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPAWN_STATE_OFFSET).cast())
  }
  #[doc = "source-name: SpawnState"]
  pub unsafe fn set_spawn_state(&mut self, value: crate::native::client::game::character::CompanionSpawnState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SPAWN_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Special"]
  pub const SPECIAL_OFFSET: usize = 9109;
  #[doc = "source-name: Special"]
  pub unsafe fn special(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPECIAL_OFFSET).cast())
  }
  #[doc = "source-name: Special"]
  pub unsafe fn set_special(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SPECIAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk23E0"]
  pub const UNK23E0_OFFSET: usize = 9184;
  #[doc = "source-name: Unk23E0"]
  pub unsafe fn unk23e0(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK23E0_OFFSET).cast())
  }
  #[doc = "source-name: Unk23E0"]
  pub unsafe fn set_unk23e0(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK23E0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2418"]
  pub const UNK2418_OFFSET: usize = 9240;
  #[doc = "source-name: Unk2418"]
  pub unsafe fn unk2418(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2418_OFFSET).cast())
  }
  #[doc = "source-name: Unk2418"]
  pub unsafe fn set_unk2418(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2418_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk241C"]
  pub const UNK241C_OFFSET: usize = 9244;
  #[doc = "source-name: Unk241C"]
  pub unsafe fn unk241c(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK241C_OFFSET).cast())
  }
  #[doc = "source-name: Unk241C"]
  pub unsafe fn set_unk241c(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK241C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2420"]
  pub const UNK2420_OFFSET: usize = 9248;
  #[doc = "source-name: Unk2420"]
  pub unsafe fn unk2420(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2420_OFFSET).cast())
  }
  #[doc = "source-name: Unk2420"]
  pub unsafe fn set_unk2420(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2420_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2424"]
  pub const UNK2424_OFFSET: usize = 9252;
  #[doc = "source-name: Unk2424"]
  pub unsafe fn unk2424(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2424_OFFSET).cast())
  }
  #[doc = "source-name: Unk2424"]
  pub unsafe fn set_unk2424(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2424_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2428"]
  pub const UNK2428_OFFSET: usize = 9256;
  #[doc = "source-name: Unk2428"]
  pub unsafe fn unk2428(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2428_OFFSET).cast())
  }
  #[doc = "source-name: Unk2428"]
  pub unsafe fn set_unk2428(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2428_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk242C"]
  pub const UNK242C_OFFSET: usize = 9260;
  #[doc = "source-name: Unk242C"]
  pub unsafe fn unk242c(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK242C_OFFSET).cast())
  }
  #[doc = "source-name: Unk242C"]
  pub unsafe fn set_unk242c(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK242C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2430"]
  pub const UNK2430_OFFSET: usize = 9264;
  #[doc = "source-name: Unk2430"]
  pub unsafe fn unk2430(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2430_OFFSET).cast())
  }
  #[doc = "source-name: Unk2430"]
  pub unsafe fn set_unk2430(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2430_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2434"]
  pub const UNK2434_OFFSET: usize = 9268;
  #[doc = "source-name: Unk2434"]
  pub unsafe fn unk2434(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2434_OFFSET).cast())
  }
  #[doc = "source-name: Unk2434"]
  pub unsafe fn set_unk2434(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2434_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2438"]
  pub const UNK2438_OFFSET: usize = 9272;
  #[doc = "source-name: Unk2438"]
  pub unsafe fn unk2438(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2438_OFFSET).cast())
  }
  #[doc = "source-name: Unk2438"]
  pub unsafe fn set_unk2438(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2438_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2440"]
  pub const UNK2440_OFFSET: usize = 9280;
  #[doc = "source-name: Unk2440"]
  pub unsafe fn unk2440(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2440_OFFSET).cast())
  }
  #[doc = "source-name: Unk2440"]
  pub unsafe fn set_unk2440(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2440_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2448"]
  pub const UNK2448_OFFSET: usize = 9288;
  #[doc = "source-name: Unk2448"]
  pub unsafe fn unk2448(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2448_OFFSET).cast())
  }
  #[doc = "source-name: Unk2448"]
  pub unsafe fn set_unk2448(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2448_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk244C"]
  pub const UNK244C_OFFSET: usize = 9292;
  #[doc = "source-name: Unk244C"]
  pub unsafe fn unk244c(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK244C_OFFSET).cast())
  }
  #[doc = "source-name: Unk244C"]
  pub unsafe fn set_unk244c(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK244C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2450"]
  pub const UNK2450_OFFSET: usize = 9296;
  #[doc = "source-name: Unk2450"]
  pub unsafe fn unk2450(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2450_OFFSET).cast())
  }
  #[doc = "source-name: Unk2450"]
  pub unsafe fn set_unk2450(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2450_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2452"]
  pub const UNK2452_OFFSET: usize = 9298;
  #[doc = "source-name: Unk2452"]
  pub unsafe fn unk2452(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2452_OFFSET).cast())
  }
  #[doc = "source-name: Unk2452"]
  pub unsafe fn set_unk2452(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2452_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2456"]
  pub const UNK2456_OFFSET: usize = 9302;
  #[doc = "source-name: Unk2456"]
  pub unsafe fn unk2456(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2456_OFFSET).cast())
  }
  #[doc = "source-name: Unk2456"]
  pub unsafe fn set_unk2456(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2456_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2459"]
  pub const UNK2459_OFFSET: usize = 9305;
  #[doc = "source-name: Unk2459"]
  pub unsafe fn unk2459(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2459_OFFSET).cast())
  }
  #[doc = "source-name: Unk2459"]
  pub unsafe fn set_unk2459(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2459_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk245B"]
  pub const UNK245B_OFFSET: usize = 9307;
  #[doc = "source-name: Unk245B"]
  pub unsafe fn unk245b(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK245B_OFFSET).cast())
  }
  #[doc = "source-name: Unk245B"]
  pub unsafe fn set_unk245b(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK245B_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk245C"]
  pub const UNK245C_OFFSET: usize = 9308;
  #[doc = "source-name: Unk245C"]
  pub unsafe fn unk245c(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK245C_OFFSET).cast())
  }
  #[doc = "source-name: Unk245C"]
  pub unsafe fn set_unk245c(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK245C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk245D"]
  pub const UNK245D_OFFSET: usize = 9309;
  #[doc = "source-name: Unk245D"]
  pub unsafe fn unk245d(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK245D_OFFSET).cast())
  }
  #[doc = "source-name: Unk245D"]
  pub unsafe fn set_unk245d(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK245D_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk245F"]
  pub const UNK245F_OFFSET: usize = 9311;
  #[doc = "source-name: Unk245F"]
  pub unsafe fn unk245f(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK245F_OFFSET).cast())
  }
  #[doc = "source-name: Unk245F"]
  pub unsafe fn set_unk245f(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK245F_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2460"]
  pub const UNK2460_OFFSET: usize = 9312;
  #[doc = "source-name: Unk2460"]
  pub unsafe fn unk2460(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2460_OFFSET).cast())
  }
  #[doc = "source-name: Unk2460"]
  pub unsafe fn set_unk2460(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2460_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2461"]
  pub const UNK2461_OFFSET: usize = 9313;
  #[doc = "source-name: Unk2461"]
  pub unsafe fn unk2461(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2461_OFFSET).cast())
  }
  #[doc = "source-name: Unk2461"]
  pub unsafe fn set_unk2461(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2461_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2462"]
  pub const UNK2462_OFFSET: usize = 9314;
  #[doc = "source-name: Unk2462"]
  pub unsafe fn unk2462(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2462_OFFSET).cast())
  }
  #[doc = "source-name: Unk2462"]
  pub unsafe fn set_unk2462(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2462_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: Unk2463"]
  pub const UNK2463_OFFSET: usize = 9315;
  #[doc = "source-name: Unk2463"]
  pub unsafe fn unk2463(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2463_OFFSET).cast())
  }
  #[doc = "source-name: Unk2463"]
  pub unsafe fn set_unk2463(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2463_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: VfxListListenner"]
  pub const VFX_LIST_LISTENNER_OFFSET: usize = 9128;
  #[doc = "source-name: VfxListListenner"]
  pub unsafe fn vfx_list_listenner(&self) -> crate::native::client::game::character::companion_members::VfxList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VFX_LIST_LISTENNER_OFFSET).cast())
  }
  #[doc = "source-name: VfxListListenner"]
  pub unsafe fn set_vfx_list_listenner(
    &mut self,
    value: crate::native::client::game::character::companion_members::VfxList
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VFX_LIST_LISTENNER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::character::companion_members::CompanionVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::character::companion_members::CompanionVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: WanderingWait"]
  pub const WANDERING_WAIT_OFFSET: usize = 9112;
  #[doc = "source-name: WanderingWait"]
  pub unsafe fn wandering_wait(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WANDERING_WAIT_OFFSET).cast())
  }
  #[doc = "source-name: WanderingWait"]
  pub unsafe fn set_wandering_wait(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WANDERING_WAIT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
  #[doc = "source-name: _inactiveIdle"]
  pub const _INACTIVE_IDLE_OFFSET: usize = 9081;
  #[doc = "source-name: _inactiveIdle"]
  pub unsafe fn _inactive_idle(&self) -> [u8; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_INACTIVE_IDLE_OFFSET).cast())
  }
  #[doc = "source-name: _inactiveIdle"]
  pub unsafe fn set__inactive_idle(&mut self, value: [u8; 2]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_INACTIVE_IDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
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
impl Companion {
  #[doc = "source-name: Character.ObjectType"]
  pub const BASE_CHARACTER_OBJECT_TYPE_OFFSET: usize = 9032;
  #[doc = "source-name: Character.ObjectType"]
  pub unsafe fn base_character_object_type_ptr(&self) -> *const crate::native::client::game::object::ObjectType {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_OBJECT_TYPE_OFFSET)
      .cast()
  }
}
