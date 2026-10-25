// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Conditions {
  pub __storage: [u8; 116]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: AnimLock"]
  pub const ANIM_LOCK_OFFSET: usize = 8;
  #[doc = "source-name: AnimLock"]
  pub unsafe fn anim_lock(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANIM_LOCK_OFFSET).cast())
  }
  #[doc = "source-name: AnimLock"]
  pub unsafe fn set_anim_lock(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ANIM_LOCK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: BeingMoved"]
  pub const BEING_MOVED_OFFSET: usize = 70;
  #[doc = "source-name: BeingMoved"]
  pub unsafe fn being_moved(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEING_MOVED_OFFSET).cast())
  }
  #[doc = "source-name: BeingMoved"]
  pub unsafe fn set_being_moved(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BEING_MOVED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: BetweenAreas"]
  pub const BETWEEN_AREAS_OFFSET: usize = 45;
  #[doc = "source-name: BetweenAreas"]
  pub unsafe fn between_areas(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BETWEEN_AREAS_OFFSET).cast())
  }
  #[doc = "source-name: BetweenAreas"]
  pub unsafe fn set_between_areas(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BETWEEN_AREAS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: BetweenAreas51"]
  pub const BETWEEN_AREAS51_OFFSET: usize = 51;
  #[doc = "source-name: BetweenAreas51"]
  pub unsafe fn between_areas51(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BETWEEN_AREAS51_OFFSET).cast())
  }
  #[doc = "source-name: BetweenAreas51"]
  pub unsafe fn set_between_areas51(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BETWEEN_AREAS51_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: BoundByDuty"]
  pub const BOUND_BY_DUTY_OFFSET: usize = 34;
  #[doc = "source-name: BoundByDuty"]
  pub unsafe fn bound_by_duty(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOUND_BY_DUTY_OFFSET).cast())
  }
  #[doc = "source-name: BoundByDuty"]
  pub unsafe fn set_bound_by_duty(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BOUND_BY_DUTY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: BoundByDuty56"]
  pub const BOUND_BY_DUTY56_OFFSET: usize = 56;
  #[doc = "source-name: BoundByDuty56"]
  pub unsafe fn bound_by_duty56(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOUND_BY_DUTY56_OFFSET).cast())
  }
  #[doc = "source-name: BoundByDuty56"]
  pub unsafe fn set_bound_by_duty56(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BOUND_BY_DUTY56_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: BoundByDuty95"]
  pub const BOUND_BY_DUTY95_OFFSET: usize = 95;
  #[doc = "source-name: BoundByDuty95"]
  pub unsafe fn bound_by_duty95(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOUND_BY_DUTY95_OFFSET).cast())
  }
  #[doc = "source-name: BoundByDuty95"]
  pub unsafe fn set_bound_by_duty95(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BOUND_BY_DUTY95_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Carrying"]
  pub const CARRYING_OFFSET: usize = 9;
  #[doc = "source-name: Carrying"]
  pub unsafe fn carrying(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CARRYING_OFFSET).cast())
  }
  #[doc = "source-name: Carrying"]
  pub unsafe fn set_carrying(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CARRYING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: CarryingItem"]
  pub const CARRYING_ITEM_OFFSET: usize = 65;
  #[doc = "source-name: CarryingItem"]
  pub unsafe fn carrying_item(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CARRYING_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: CarryingItem"]
  pub unsafe fn set_carrying_item(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CARRYING_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Casting"]
  pub const CASTING_OFFSET: usize = 27;
  #[doc = "source-name: Casting"]
  pub unsafe fn casting(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CASTING_OFFSET).cast())
  }
  #[doc = "source-name: Casting"]
  pub unsafe fn set_casting(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CASTING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Casting87"]
  pub const CASTING87_OFFSET: usize = 87;
  #[doc = "source-name: Casting87"]
  pub unsafe fn casting87(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CASTING87_OFFSET).cast())
  }
  #[doc = "source-name: Casting87"]
  pub unsafe fn set_casting87(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CASTING87_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: ChocoboRacing"]
  pub const CHOCOBO_RACING_OFFSET: usize = 12;
  #[doc = "source-name: ChocoboRacing"]
  pub unsafe fn chocobo_racing(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHOCOBO_RACING_OFFSET).cast())
  }
  #[doc = "source-name: ChocoboRacing"]
  pub unsafe fn set_chocobo_racing(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHOCOBO_RACING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: ConditionLocation"]
  pub const CONDITION_LOCATION_OFFSET: usize = 54;
  #[doc = "source-name: ConditionLocation"]
  pub unsafe fn condition_location(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONDITION_LOCATION_OFFSET).cast())
  }
  #[doc = "source-name: ConditionLocation"]
  pub unsafe fn set_condition_location(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONDITION_LOCATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Crafting"]
  pub const CRAFTING_OFFSET: usize = 5;
  #[doc = "source-name: Crafting"]
  pub unsafe fn crafting(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CRAFTING_OFFSET).cast())
  }
  #[doc = "source-name: Crafting"]
  pub unsafe fn set_crafting(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CRAFTING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: CreatingCharacter"]
  pub const CREATING_CHARACTER_OFFSET: usize = 60;
  #[doc = "source-name: CreatingCharacter"]
  pub unsafe fn creating_character(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CREATING_CHARACTER_OFFSET).cast())
  }
  #[doc = "source-name: CreatingCharacter"]
  pub unsafe fn set_creating_character(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CREATING_CHARACTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Dead"]
  pub const DEAD_OFFSET: usize = 2;
  #[doc = "source-name: Dead"]
  pub unsafe fn dead(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEAD_OFFSET).cast())
  }
  #[doc = "source-name: Dead"]
  pub unsafe fn set_dead(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DEAD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Disguised"]
  pub const DISGUISED_OFFSET: usize = 97;
  #[doc = "source-name: Disguised"]
  pub unsafe fn disguised(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISGUISED_OFFSET).cast())
  }
  #[doc = "source-name: Disguised"]
  pub unsafe fn set_disguised(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DISGUISED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Diving"]
  pub const DIVING_OFFSET: usize = 81;
  #[doc = "source-name: Diving"]
  pub unsafe fn diving(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIVING_OFFSET).cast())
  }
  #[doc = "source-name: Diving"]
  pub unsafe fn set_diving(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DIVING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: DutyRecorderPlayback"]
  pub const DUTY_RECORDER_PLAYBACK_OFFSET: usize = 86;
  #[doc = "source-name: DutyRecorderPlayback"]
  pub unsafe fn duty_recorder_playback(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DUTY_RECORDER_PLAYBACK_OFFSET).cast())
  }
  #[doc = "source-name: DutyRecorderPlayback"]
  pub unsafe fn set_duty_recorder_playback(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DUTY_RECORDER_PLAYBACK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: EditingPortrait"]
  pub const EDITING_PORTRAIT_OFFSET: usize = 100;
  #[doc = "source-name: EditingPortrait"]
  pub unsafe fn editing_portrait(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EDITING_PORTRAIT_OFFSET).cast())
  }
  #[doc = "source-name: EditingPortrait"]
  pub unsafe fn set_editing_portrait(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EDITING_PORTRAIT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: EditingStrategyBoard"]
  pub const EDITING_STRATEGY_BOARD_OFFSET: usize = 104;
  #[doc = "source-name: EditingStrategyBoard"]
  pub unsafe fn editing_strategy_board(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EDITING_STRATEGY_BOARD_OFFSET).cast())
  }
  #[doc = "source-name: EditingStrategyBoard"]
  pub unsafe fn set_editing_strategy_board(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EDITING_STRATEGY_BOARD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Emoting"]
  pub const EMOTING_OFFSET: usize = 3;
  #[doc = "source-name: Emoting"]
  pub unsafe fn emoting(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EMOTING_OFFSET).cast())
  }
  #[doc = "source-name: Emoting"]
  pub unsafe fn set_emoting(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EMOTING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: ExecutingCraftingAction"]
  pub const EXECUTING_CRAFTING_ACTION_OFFSET: usize = 40;
  #[doc = "source-name: ExecutingCraftingAction"]
  pub unsafe fn executing_crafting_action(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EXECUTING_CRAFTING_ACTION_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ExecutingCraftingAction"]
  pub unsafe fn set_executing_crafting_action(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXECUTING_CRAFTING_ACTION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: ExecutingGatheringAction"]
  pub const EXECUTING_GATHERING_ACTION_OFFSET: usize = 42;
  #[doc = "source-name: ExecutingGatheringAction"]
  pub unsafe fn executing_gathering_action(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EXECUTING_GATHERING_ACTION_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ExecutingGatheringAction"]
  pub unsafe fn set_executing_gathering_action(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXECUTING_GATHERING_ACTION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Fishing"]
  pub const FISHING_OFFSET: usize = 43;
  #[doc = "source-name: Fishing"]
  pub unsafe fn fishing(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FISHING_OFFSET).cast())
  }
  #[doc = "source-name: Fishing"]
  pub unsafe fn set_fishing(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FISHING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Gathering"]
  pub const GATHERING_OFFSET: usize = 6;
  #[doc = "source-name: Gathering"]
  pub unsafe fn gathering(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GATHERING_OFFSET).cast())
  }
  #[doc = "source-name: Gathering"]
  pub unsafe fn set_gathering(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GATHERING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: InCombat"]
  pub const IN_COMBAT_OFFSET: usize = 26;
  #[doc = "source-name: InCombat"]
  pub unsafe fn in_combat(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IN_COMBAT_OFFSET).cast())
  }
  #[doc = "source-name: InCombat"]
  pub unsafe fn set_in_combat(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IN_COMBAT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: InDeepDungeon"]
  pub const IN_DEEP_DUNGEON_OFFSET: usize = 79;
  #[doc = "source-name: InDeepDungeon"]
  pub unsafe fn in_deep_dungeon(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IN_DEEP_DUNGEON_OFFSET).cast())
  }
  #[doc = "source-name: InDeepDungeon"]
  pub unsafe fn set_in_deep_dungeon(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IN_DEEP_DUNGEON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: InDuelingArea"]
  pub const IN_DUELING_AREA_OFFSET: usize = 36;
  #[doc = "source-name: InDuelingArea"]
  pub unsafe fn in_dueling_area(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IN_DUELING_AREA_OFFSET).cast())
  }
  #[doc = "source-name: InDuelingArea"]
  pub unsafe fn set_in_dueling_area(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IN_DUELING_AREA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: InDutyQueue"]
  pub const IN_DUTY_QUEUE_OFFSET: usize = 91;
  #[doc = "source-name: InDutyQueue"]
  pub unsafe fn in_duty_queue(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IN_DUTY_QUEUE_OFFSET).cast())
  }
  #[doc = "source-name: InDutyQueue"]
  pub unsafe fn set_in_duty_queue(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IN_DUTY_QUEUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: InFlight"]
  pub const IN_FLIGHT_OFFSET: usize = 77;
  #[doc = "source-name: InFlight"]
  pub unsafe fn in_flight(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IN_FLIGHT_OFFSET).cast())
  }
  #[doc = "source-name: InFlight"]
  pub unsafe fn set_in_flight(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IN_FLIGHT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: InThatPosition"]
  pub const IN_THAT_POSITION_OFFSET: usize = 11;
  #[doc = "source-name: InThatPosition"]
  pub unsafe fn in_that_position(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IN_THAT_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: InThatPosition"]
  pub unsafe fn set_in_that_position(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IN_THAT_POSITION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: InThisState89"]
  pub const IN_THIS_STATE89_OFFSET: usize = 89;
  #[doc = "source-name: InThisState89"]
  pub unsafe fn in_this_state89(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IN_THIS_STATE89_OFFSET).cast())
  }
  #[doc = "source-name: InThisState89"]
  pub unsafe fn set_in_this_state89(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IN_THIS_STATE89_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Jumping"]
  pub const JUMPING_OFFSET: usize = 48;
  #[doc = "source-name: Jumping"]
  pub unsafe fn jumping(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JUMPING_OFFSET).cast())
  }
  #[doc = "source-name: Jumping"]
  pub unsafe fn set_jumping(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JUMPING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Jumping61"]
  pub const JUMPING61_OFFSET: usize = 61;
  #[doc = "source-name: Jumping61"]
  pub unsafe fn jumping61(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JUMPING61_OFFSET).cast())
  }
  #[doc = "source-name: Jumping61"]
  pub unsafe fn set_jumping61(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JUMPING61_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: LoggingOut"]
  pub const LOGGING_OUT_OFFSET: usize = 53;
  #[doc = "source-name: LoggingOut"]
  pub unsafe fn logging_out(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOGGING_OUT_OFFSET).cast())
  }
  #[doc = "source-name: LoggingOut"]
  pub unsafe fn set_logging_out(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOGGING_OUT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: MeldingMateria"]
  pub const MELDING_MATERIA_OFFSET: usize = 7;
  #[doc = "source-name: MeldingMateria"]
  pub unsafe fn melding_materia(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MELDING_MATERIA_OFFSET).cast())
  }
  #[doc = "source-name: MeldingMateria"]
  pub unsafe fn set_melding_materia(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MELDING_MATERIA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: MountImmobile"]
  pub const MOUNT_IMMOBILE_OFFSET: usize = 88;
  #[doc = "source-name: MountImmobile"]
  pub unsafe fn mount_immobile(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNT_IMMOBILE_OFFSET).cast())
  }
  #[doc = "source-name: MountImmobile"]
  pub unsafe fn set_mount_immobile(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOUNT_IMMOBILE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: MountOrOrnamentTransition"]
  pub const MOUNT_OR_ORNAMENT_TRANSITION_OFFSET: usize = 57;
  #[doc = "source-name: MountOrOrnamentTransition"]
  pub unsafe fn mount_or_ornament_transition(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MOUNT_OR_ORNAMENT_TRANSITION_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MountOrOrnamentTransition"]
  pub unsafe fn set_mount_or_ornament_transition(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_OR_ORNAMENT_TRANSITION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: MountOrOrnamentTransitionResetTimer"]
  pub const MOUNT_OR_ORNAMENT_TRANSITION_RESET_TIMER_OFFSET: usize = 112;
  #[doc = "source-name: MountOrOrnamentTransitionResetTimer"]
  pub unsafe fn mount_or_ornament_transition_reset_timer(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MOUNT_OR_ORNAMENT_TRANSITION_RESET_TIMER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MountOrOrnamentTransitionResetTimer"]
  pub unsafe fn set_mount_or_ornament_transition_reset_timer(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_OR_ORNAMENT_TRANSITION_RESET_TIMER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Mounted"]
  pub const MOUNTED_OFFSET: usize = 4;
  #[doc = "source-name: Mounted"]
  pub unsafe fn mounted(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNTED_OFFSET).cast())
  }
  #[doc = "source-name: Mounted"]
  pub unsafe fn set_mounted(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MOUNTED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Mounting"]
  pub const MOUNTING_OFFSET: usize = 64;
  #[doc = "source-name: Mounting"]
  pub unsafe fn mounting(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNTING_OFFSET).cast())
  }
  #[doc = "source-name: Mounting"]
  pub unsafe fn set_mounting(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MOUNTING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Mounting71"]
  pub const MOUNTING71_OFFSET: usize = 71;
  #[doc = "source-name: Mounting71"]
  pub unsafe fn mounting71(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNTING71_OFFSET).cast())
  }
  #[doc = "source-name: Mounting71"]
  pub unsafe fn set_mounting71(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MOUNTING71_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: None"]
  pub const NONE_OFFSET: usize = 0;
  #[doc = "source-name: None"]
  pub unsafe fn none(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NONE_OFFSET).cast())
  }
  #[doc = "source-name: None"]
  pub unsafe fn set_none(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NONE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Normal"]
  pub const NORMAL_OFFSET: usize = 1;
  #[doc = "source-name: Normal"]
  pub unsafe fn normal(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NORMAL_OFFSET).cast())
  }
  #[doc = "source-name: Normal"]
  pub unsafe fn set_normal(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NORMAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Occupied"]
  pub const OCCUPIED_OFFSET: usize = 25;
  #[doc = "source-name: Occupied"]
  pub unsafe fn occupied(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OCCUPIED_OFFSET).cast())
  }
  #[doc = "source-name: Occupied"]
  pub unsafe fn set_occupied(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OCCUPIED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Occupied30"]
  pub const OCCUPIED30_OFFSET: usize = 30;
  #[doc = "source-name: Occupied30"]
  pub unsafe fn occupied30(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OCCUPIED30_OFFSET).cast())
  }
  #[doc = "source-name: Occupied30"]
  pub unsafe fn set_occupied30(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OCCUPIED30_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Occupied33"]
  pub const OCCUPIED33_OFFSET: usize = 33;
  #[doc = "source-name: Occupied33"]
  pub unsafe fn occupied33(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OCCUPIED33_OFFSET).cast())
  }
  #[doc = "source-name: Occupied33"]
  pub unsafe fn set_occupied33(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OCCUPIED33_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Occupied38"]
  pub const OCCUPIED38_OFFSET: usize = 38;
  #[doc = "source-name: Occupied38"]
  pub unsafe fn occupied38(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OCCUPIED38_OFFSET).cast())
  }
  #[doc = "source-name: Occupied38"]
  pub unsafe fn set_occupied38(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OCCUPIED38_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Occupied39"]
  pub const OCCUPIED39_OFFSET: usize = 39;
  #[doc = "source-name: Occupied39"]
  pub unsafe fn occupied39(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OCCUPIED39_OFFSET).cast())
  }
  #[doc = "source-name: Occupied39"]
  pub unsafe fn set_occupied39(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OCCUPIED39_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: OccupiedInCutSceneEvent"]
  pub const OCCUPIED_IN_CUT_SCENE_EVENT_OFFSET: usize = 35;
  #[doc = "source-name: OccupiedInCutSceneEvent"]
  pub unsafe fn occupied_in_cut_scene_event(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::OCCUPIED_IN_CUT_SCENE_EVENT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: OccupiedInCutSceneEvent"]
  pub unsafe fn set_occupied_in_cut_scene_event(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::OCCUPIED_IN_CUT_SCENE_EVENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: OccupiedInEvent"]
  pub const OCCUPIED_IN_EVENT_OFFSET: usize = 31;
  #[doc = "source-name: OccupiedInEvent"]
  pub unsafe fn occupied_in_event(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OCCUPIED_IN_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: OccupiedInEvent"]
  pub unsafe fn set_occupied_in_event(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OCCUPIED_IN_EVENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: OccupiedInQuestEvent"]
  pub const OCCUPIED_IN_QUEST_EVENT_OFFSET: usize = 32;
  #[doc = "source-name: OccupiedInQuestEvent"]
  pub unsafe fn occupied_in_quest_event(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OCCUPIED_IN_QUEST_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: OccupiedInQuestEvent"]
  pub unsafe fn set_occupied_in_quest_event(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::OCCUPIED_IN_QUEST_EVENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: OccupiedSummoningBell"]
  pub const OCCUPIED_SUMMONING_BELL_OFFSET: usize = 50;
  #[doc = "source-name: OccupiedSummoningBell"]
  pub unsafe fn occupied_summoning_bell(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OCCUPIED_SUMMONING_BELL_OFFSET).cast())
  }
  #[doc = "source-name: OccupiedSummoningBell"]
  pub unsafe fn set_occupied_summoning_bell(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::OCCUPIED_SUMMONING_BELL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: OnFreeTrial"]
  pub const ON_FREE_TRIAL_OFFSET: usize = 69;
  #[doc = "source-name: OnFreeTrial"]
  pub unsafe fn on_free_trial(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ON_FREE_TRIAL_OFFSET).cast())
  }
  #[doc = "source-name: OnFreeTrial"]
  pub unsafe fn set_on_free_trial(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ON_FREE_TRIAL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: ParticipatingInCrossWorldPartyOrAlliance"]
  pub const PARTICIPATING_IN_CROSS_WORLD_PARTY_OR_ALLIANCE_OFFSET: usize = 84;
  #[doc = "source-name: ParticipatingInCrossWorldPartyOrAlliance"]
  pub unsafe fn participating_in_cross_world_party_or_alliance(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PARTICIPATING_IN_CROSS_WORLD_PARTY_OR_ALLIANCE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ParticipatingInCrossWorldPartyOrAlliance"]
  pub unsafe fn set_participating_in_cross_world_party_or_alliance(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PARTICIPATING_IN_CROSS_WORLD_PARTY_OR_ALLIANCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: ParticipatingInCustomMatch"]
  pub const PARTICIPATING_IN_CUSTOM_MATCH_OFFSET: usize = 15;
  #[doc = "source-name: ParticipatingInCustomMatch"]
  pub unsafe fn participating_in_custom_match(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PARTICIPATING_IN_CUSTOM_MATCH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ParticipatingInCustomMatch"]
  pub unsafe fn set_participating_in_custom_match(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PARTICIPATING_IN_CUSTOM_MATCH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Performing"]
  pub const PERFORMING_OFFSET: usize = 16;
  #[doc = "source-name: Performing"]
  pub unsafe fn performing(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PERFORMING_OFFSET).cast())
  }
  #[doc = "source-name: Performing"]
  pub unsafe fn set_performing(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PERFORMING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: PilotingMech"]
  pub const PILOTING_MECH_OFFSET: usize = 102;
  #[doc = "source-name: PilotingMech"]
  pub unsafe fn piloting_mech(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PILOTING_MECH_OFFSET).cast())
  }
  #[doc = "source-name: PilotingMech"]
  pub unsafe fn set_piloting_mech(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PILOTING_MECH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: PlayingLordOfVerminion"]
  pub const PLAYING_LORD_OF_VERMINION_OFFSET: usize = 14;
  #[doc = "source-name: PlayingLordOfVerminion"]
  pub unsafe fn playing_lord_of_verminion(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PLAYING_LORD_OF_VERMINION_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: PlayingLordOfVerminion"]
  pub unsafe fn set_playing_lord_of_verminion(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PLAYING_LORD_OF_VERMINION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: PlayingMiniGame"]
  pub const PLAYING_MINI_GAME_OFFSET: usize = 13;
  #[doc = "source-name: PlayingMiniGame"]
  pub unsafe fn playing_mini_game(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLAYING_MINI_GAME_OFFSET).cast())
  }
  #[doc = "source-name: PlayingMiniGame"]
  pub unsafe fn set_playing_mini_game(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PLAYING_MINI_GAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: PreparingToCraft"]
  pub const PREPARING_TO_CRAFT_OFFSET: usize = 41;
  #[doc = "source-name: PreparingToCraft"]
  pub unsafe fn preparing_to_craft(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PREPARING_TO_CRAFT_OFFSET).cast())
  }
  #[doc = "source-name: PreparingToCraft"]
  pub unsafe fn set_preparing_to_craft(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PREPARING_TO_CRAFT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: PvPDisplayActive"]
  pub const PV_P_DISPLAY_ACTIVE_OFFSET: usize = 62;
  #[doc = "source-name: PvPDisplayActive"]
  pub unsafe fn pv_p_display_active(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PV_P_DISPLAY_ACTIVE_OFFSET).cast())
  }
  #[doc = "source-name: PvPDisplayActive"]
  pub unsafe fn set_pv_p_display_active(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PV_P_DISPLAY_ACTIVE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: ReadyingVisitOtherWorld"]
  pub const READYING_VISIT_OTHER_WORLD_OFFSET: usize = 92;
  #[doc = "source-name: ReadyingVisitOtherWorld"]
  pub unsafe fn readying_visit_other_world(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::READYING_VISIT_OTHER_WORLD_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ReadyingVisitOtherWorld"]
  pub unsafe fn set_readying_visit_other_world(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::READYING_VISIT_OTHER_WORLD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: RecruitingWorldOnly"]
  pub const RECRUITING_WORLD_ONLY_OFFSET: usize = 98;
  #[doc = "source-name: RecruitingWorldOnly"]
  pub unsafe fn recruiting_world_only(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECRUITING_WORLD_ONLY_OFFSET).cast())
  }
  #[doc = "source-name: RecruitingWorldOnly"]
  pub unsafe fn set_recruiting_world_only(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RECRUITING_WORLD_ONLY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: RegisteringForRaceOrMatch"]
  pub const REGISTERING_FOR_RACE_OR_MATCH_OFFSET: usize = 74;
  #[doc = "source-name: RegisteringForRaceOrMatch"]
  pub unsafe fn registering_for_race_or_match(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REGISTERING_FOR_RACE_OR_MATCH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RegisteringForRaceOrMatch"]
  pub unsafe fn set_registering_for_race_or_match(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REGISTERING_FOR_RACE_OR_MATCH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: RegisteringForTripleTriadMatch"]
  pub const REGISTERING_FOR_TRIPLE_TRIAD_MATCH_OFFSET: usize = 82;
  #[doc = "source-name: RegisteringForTripleTriadMatch"]
  pub unsafe fn registering_for_triple_triad_match(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REGISTERING_FOR_TRIPLE_TRIAD_MATCH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RegisteringForTripleTriadMatch"]
  pub unsafe fn set_registering_for_triple_triad_match(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REGISTERING_FOR_TRIPLE_TRIAD_MATCH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: RidingPillion"]
  pub const RIDING_PILLION_OFFSET: usize = 10;
  #[doc = "source-name: RidingPillion"]
  pub unsafe fn riding_pillion(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RIDING_PILLION_OFFSET).cast())
  }
  #[doc = "source-name: RidingPillion"]
  pub unsafe fn set_riding_pillion(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RIDING_PILLION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: RolePlaying"]
  pub const ROLE_PLAYING_OFFSET: usize = 90;
  #[doc = "source-name: RolePlaying"]
  pub unsafe fn role_playing(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROLE_PLAYING_OFFSET).cast())
  }
  #[doc = "source-name: RolePlaying"]
  pub unsafe fn set_role_playing(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROLE_PLAYING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Stealthed"]
  pub const STEALTHED_OFFSET: usize = 46;
  #[doc = "source-name: Stealthed"]
  pub unsafe fn stealthed(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STEALTHED_OFFSET).cast())
  }
  #[doc = "source-name: Stealthed"]
  pub unsafe fn set_stealthed(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STEALTHED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: SufferingStatusAffliction"]
  pub const SUFFERING_STATUS_AFFLICTION_OFFSET: usize = 28;
  #[doc = "source-name: SufferingStatusAffliction"]
  pub unsafe fn suffering_status_affliction(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SUFFERING_STATUS_AFFLICTION_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SufferingStatusAffliction"]
  pub unsafe fn set_suffering_status_affliction(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SUFFERING_STATUS_AFFLICTION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: SufferingStatusAffliction2"]
  pub const SUFFERING_STATUS_AFFLICTION2_OFFSET: usize = 29;
  #[doc = "source-name: SufferingStatusAffliction2"]
  pub unsafe fn suffering_status_affliction2(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SUFFERING_STATUS_AFFLICTION2_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SufferingStatusAffliction2"]
  pub unsafe fn set_suffering_status_affliction2(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SUFFERING_STATUS_AFFLICTION2_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: SufferingStatusAffliction63"]
  pub const SUFFERING_STATUS_AFFLICTION63_OFFSET: usize = 63;
  #[doc = "source-name: SufferingStatusAffliction63"]
  pub unsafe fn suffering_status_affliction63(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SUFFERING_STATUS_AFFLICTION63_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SufferingStatusAffliction63"]
  pub unsafe fn set_suffering_status_affliction63(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SUFFERING_STATUS_AFFLICTION63_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: SufferingStatusAffliction72"]
  pub const SUFFERING_STATUS_AFFLICTION72_OFFSET: usize = 72;
  #[doc = "source-name: SufferingStatusAffliction72"]
  pub unsafe fn suffering_status_affliction72(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SUFFERING_STATUS_AFFLICTION72_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SufferingStatusAffliction72"]
  pub unsafe fn set_suffering_status_affliction72(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SUFFERING_STATUS_AFFLICTION72_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: SufferingStatusAffliction73"]
  pub const SUFFERING_STATUS_AFFLICTION73_OFFSET: usize = 73;
  #[doc = "source-name: SufferingStatusAffliction73"]
  pub unsafe fn suffering_status_affliction73(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SUFFERING_STATUS_AFFLICTION73_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SufferingStatusAffliction73"]
  pub unsafe fn set_suffering_status_affliction73(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SUFFERING_STATUS_AFFLICTION73_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Swimming"]
  pub const SWIMMING_OFFSET: usize = 80;
  #[doc = "source-name: Swimming"]
  pub unsafe fn swimming(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SWIMMING_OFFSET).cast())
  }
  #[doc = "source-name: Swimming"]
  pub unsafe fn set_swimming(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SWIMMING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: SystemError"]
  pub const SYSTEM_ERROR_OFFSET: usize = 52;
  #[doc = "source-name: SystemError"]
  pub unsafe fn system_error(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SYSTEM_ERROR_OFFSET).cast())
  }
  #[doc = "source-name: SystemError"]
  pub unsafe fn set_system_error(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SYSTEM_ERROR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: TradeOpen"]
  pub const TRADE_OPEN_OFFSET: usize = 37;
  #[doc = "source-name: TradeOpen"]
  pub unsafe fn trade_open(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRADE_OPEN_OFFSET).cast())
  }
  #[doc = "source-name: TradeOpen"]
  pub unsafe fn set_trade_open(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRADE_OPEN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Transformed"]
  pub const TRANSFORMED_OFFSET: usize = 68;
  #[doc = "source-name: Transformed"]
  pub unsafe fn transformed(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSFORMED_OFFSET).cast())
  }
  #[doc = "source-name: Transformed"]
  pub unsafe fn set_transformed(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRANSFORMED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown101"]
  pub const UNKNOWN101_OFFSET: usize = 101;
  #[doc = "source-name: Unknown101"]
  pub unsafe fn unknown101(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN101_OFFSET).cast())
  }
  #[doc = "source-name: Unknown101"]
  pub unsafe fn set_unknown101(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN101_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown103"]
  pub const UNKNOWN103_OFFSET: usize = 103;
  #[doc = "source-name: Unknown103"]
  pub unsafe fn unknown103(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN103_OFFSET).cast())
  }
  #[doc = "source-name: Unknown103"]
  pub unsafe fn set_unknown103(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN103_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown105"]
  pub const UNKNOWN105_OFFSET: usize = 105;
  #[doc = "source-name: Unknown105"]
  pub unsafe fn unknown105(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN105_OFFSET).cast())
  }
  #[doc = "source-name: Unknown105"]
  pub unsafe fn set_unknown105(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN105_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown106"]
  pub const UNKNOWN106_OFFSET: usize = 106;
  #[doc = "source-name: Unknown106"]
  pub unsafe fn unknown106(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN106_OFFSET).cast())
  }
  #[doc = "source-name: Unknown106"]
  pub unsafe fn set_unknown106(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN106_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown107"]
  pub const UNKNOWN107_OFFSET: usize = 107;
  #[doc = "source-name: Unknown107"]
  pub unsafe fn unknown107(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN107_OFFSET).cast())
  }
  #[doc = "source-name: Unknown107"]
  pub unsafe fn set_unknown107(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN107_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown108"]
  pub const UNKNOWN108_OFFSET: usize = 108;
  #[doc = "source-name: Unknown108"]
  pub unsafe fn unknown108(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN108_OFFSET).cast())
  }
  #[doc = "source-name: Unknown108"]
  pub unsafe fn set_unknown108(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN108_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown109"]
  pub const UNKNOWN109_OFFSET: usize = 109;
  #[doc = "source-name: Unknown109"]
  pub unsafe fn unknown109(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN109_OFFSET).cast())
  }
  #[doc = "source-name: Unknown109"]
  pub unsafe fn set_unknown109(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN109_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown110"]
  pub const UNKNOWN110_OFFSET: usize = 110;
  #[doc = "source-name: Unknown110"]
  pub unsafe fn unknown110(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN110_OFFSET).cast())
  }
  #[doc = "source-name: Unknown110"]
  pub unsafe fn set_unknown110(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN110_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown111"]
  pub const UNKNOWN111_OFFSET: usize = 111;
  #[doc = "source-name: Unknown111"]
  pub unsafe fn unknown111(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN111_OFFSET).cast())
  }
  #[doc = "source-name: Unknown111"]
  pub unsafe fn set_unknown111(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN111_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown17"]
  pub const UNKNOWN17_OFFSET: usize = 17;
  #[doc = "source-name: Unknown17"]
  pub unsafe fn unknown17(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN17_OFFSET).cast())
  }
  #[doc = "source-name: Unknown17"]
  pub unsafe fn set_unknown17(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN17_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown18"]
  pub const UNKNOWN18_OFFSET: usize = 18;
  #[doc = "source-name: Unknown18"]
  pub unsafe fn unknown18(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN18_OFFSET).cast())
  }
  #[doc = "source-name: Unknown18"]
  pub unsafe fn set_unknown18(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN18_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown19"]
  pub const UNKNOWN19_OFFSET: usize = 19;
  #[doc = "source-name: Unknown19"]
  pub unsafe fn unknown19(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN19_OFFSET).cast())
  }
  #[doc = "source-name: Unknown19"]
  pub unsafe fn set_unknown19(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN19_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown20"]
  pub const UNKNOWN20_OFFSET: usize = 20;
  #[doc = "source-name: Unknown20"]
  pub unsafe fn unknown20(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN20_OFFSET).cast())
  }
  #[doc = "source-name: Unknown20"]
  pub unsafe fn set_unknown20(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN20_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown21"]
  pub const UNKNOWN21_OFFSET: usize = 21;
  #[doc = "source-name: Unknown21"]
  pub unsafe fn unknown21(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN21_OFFSET).cast())
  }
  #[doc = "source-name: Unknown21"]
  pub unsafe fn set_unknown21(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN21_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown22"]
  pub const UNKNOWN22_OFFSET: usize = 22;
  #[doc = "source-name: Unknown22"]
  pub unsafe fn unknown22(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN22_OFFSET).cast())
  }
  #[doc = "source-name: Unknown22"]
  pub unsafe fn set_unknown22(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN22_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown23"]
  pub const UNKNOWN23_OFFSET: usize = 23;
  #[doc = "source-name: Unknown23"]
  pub unsafe fn unknown23(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN23_OFFSET).cast())
  }
  #[doc = "source-name: Unknown23"]
  pub unsafe fn set_unknown23(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN23_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown24"]
  pub const UNKNOWN24_OFFSET: usize = 24;
  #[doc = "source-name: Unknown24"]
  pub unsafe fn unknown24(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN24_OFFSET).cast())
  }
  #[doc = "source-name: Unknown24"]
  pub unsafe fn set_unknown24(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN24_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown44"]
  pub const UNKNOWN44_OFFSET: usize = 44;
  #[doc = "source-name: Unknown44"]
  pub unsafe fn unknown44(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN44_OFFSET).cast())
  }
  #[doc = "source-name: Unknown44"]
  pub unsafe fn set_unknown44(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN44_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown47"]
  pub const UNKNOWN47_OFFSET: usize = 47;
  #[doc = "source-name: Unknown47"]
  pub unsafe fn unknown47(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN47_OFFSET).cast())
  }
  #[doc = "source-name: Unknown47"]
  pub unsafe fn set_unknown47(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN47_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown85"]
  pub const UNKNOWN85_OFFSET: usize = 85;
  #[doc = "source-name: Unknown85"]
  pub unsafe fn unknown85(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN85_OFFSET).cast())
  }
  #[doc = "source-name: Unknown85"]
  pub unsafe fn set_unknown85(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN85_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown96"]
  pub const UNKNOWN96_OFFSET: usize = 96;
  #[doc = "source-name: Unknown96"]
  pub unsafe fn unknown96(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN96_OFFSET).cast())
  }
  #[doc = "source-name: Unknown96"]
  pub unsafe fn set_unknown96(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN96_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: Unknown99"]
  pub const UNKNOWN99_OFFSET: usize = 99;
  #[doc = "source-name: Unknown99"]
  pub unsafe fn unknown99(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN99_OFFSET).cast())
  }
  #[doc = "source-name: Unknown99"]
  pub unsafe fn set_unknown99(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN99_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: UsingChocoboTaxi"]
  pub const USING_CHOCOBO_TAXI_OFFSET: usize = 49;
  #[doc = "source-name: UsingChocoboTaxi"]
  pub unsafe fn using_chocobo_taxi(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USING_CHOCOBO_TAXI_OFFSET).cast())
  }
  #[doc = "source-name: UsingChocoboTaxi"]
  pub unsafe fn set_using_chocobo_taxi(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::USING_CHOCOBO_TAXI_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: UsingFashionAccessory"]
  pub const USING_FASHION_ACCESSORY_OFFSET: usize = 94;
  #[doc = "source-name: UsingFashionAccessory"]
  pub unsafe fn using_fashion_accessory(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USING_FASHION_ACCESSORY_OFFSET).cast())
  }
  #[doc = "source-name: UsingFashionAccessory"]
  pub unsafe fn set_using_fashion_accessory(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::USING_FASHION_ACCESSORY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: UsingHousingFunctions"]
  pub const USING_HOUSING_FUNCTIONS_OFFSET: usize = 67;
  #[doc = "source-name: UsingHousingFunctions"]
  pub unsafe fn using_housing_functions(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USING_HOUSING_FUNCTIONS_OFFSET).cast())
  }
  #[doc = "source-name: UsingHousingFunctions"]
  pub unsafe fn set_using_housing_functions(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::USING_HOUSING_FUNCTIONS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: UsingPartyFinder"]
  pub const USING_PARTY_FINDER_OFFSET: usize = 66;
  #[doc = "source-name: UsingPartyFinder"]
  pub unsafe fn using_party_finder(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USING_PARTY_FINDER_OFFSET).cast())
  }
  #[doc = "source-name: UsingPartyFinder"]
  pub unsafe fn set_using_party_finder(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::USING_PARTY_FINDER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: WaitingForDuty"]
  pub const WAITING_FOR_DUTY_OFFSET: usize = 55;
  #[doc = "source-name: WaitingForDuty"]
  pub unsafe fn waiting_for_duty(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WAITING_FOR_DUTY_OFFSET).cast())
  }
  #[doc = "source-name: WaitingForDuty"]
  pub unsafe fn set_waiting_for_duty(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WAITING_FOR_DUTY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: WaitingForDutyFinder"]
  pub const WAITING_FOR_DUTY_FINDER_OFFSET: usize = 59;
  #[doc = "source-name: WaitingForDutyFinder"]
  pub unsafe fn waiting_for_duty_finder(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WAITING_FOR_DUTY_FINDER_OFFSET).cast())
  }
  #[doc = "source-name: WaitingForDutyFinder"]
  pub unsafe fn set_waiting_for_duty_finder(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WAITING_FOR_DUTY_FINDER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: WaitingForRaceOrMatch"]
  pub const WAITING_FOR_RACE_OR_MATCH_OFFSET: usize = 75;
  #[doc = "source-name: WaitingForRaceOrMatch"]
  pub unsafe fn waiting_for_race_or_match(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WAITING_FOR_RACE_OR_MATCH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WaitingForRaceOrMatch"]
  pub unsafe fn set_waiting_for_race_or_match(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WAITING_FOR_RACE_OR_MATCH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: WaitingForTripleTriadMatch"]
  pub const WAITING_FOR_TRIPLE_TRIAD_MATCH_OFFSET: usize = 76;
  #[doc = "source-name: WaitingForTripleTriadMatch"]
  pub unsafe fn waiting_for_triple_triad_match(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WAITING_FOR_TRIPLE_TRIAD_MATCH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WaitingForTripleTriadMatch"]
  pub unsafe fn set_waiting_for_triple_triad_match(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WAITING_FOR_TRIPLE_TRIAD_MATCH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: WaitingForTripleTriadMatch83"]
  pub const WAITING_FOR_TRIPLE_TRIAD_MATCH83_OFFSET: usize = 83;
  #[doc = "source-name: WaitingForTripleTriadMatch83"]
  pub unsafe fn waiting_for_triple_triad_match83(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WAITING_FOR_TRIPLE_TRIAD_MATCH83_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WaitingForTripleTriadMatch83"]
  pub unsafe fn set_waiting_for_triple_triad_match83(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WAITING_FOR_TRIPLE_TRIAD_MATCH83_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: WaitingToVisitOtherWorld"]
  pub const WAITING_TO_VISIT_OTHER_WORLD_OFFSET: usize = 93;
  #[doc = "source-name: WaitingToVisitOtherWorld"]
  pub unsafe fn waiting_to_visit_other_world(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WAITING_TO_VISIT_OTHER_WORLD_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WaitingToVisitOtherWorld"]
  pub unsafe fn set_waiting_to_visit_other_world(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WAITING_TO_VISIT_OTHER_WORLD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: WatchingCutscene"]
  pub const WATCHING_CUTSCENE_OFFSET: usize = 58;
  #[doc = "source-name: WatchingCutscene"]
  pub unsafe fn watching_cutscene(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WATCHING_CUTSCENE_OFFSET).cast())
  }
  #[doc = "source-name: WatchingCutscene"]
  pub unsafe fn set_watching_cutscene(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WATCHING_CUTSCENE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: WatchingCutscene78"]
  pub const WATCHING_CUTSCENE78_OFFSET: usize = 78;
  #[doc = "source-name: WatchingCutscene78"]
  pub unsafe fn watching_cutscene78(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WATCHING_CUTSCENE78_OFFSET).cast())
  }
  #[doc = "source-name: WatchingCutscene78"]
  pub unsafe fn set_watching_cutscene78(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WATCHING_CUTSCENE78_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Conditions {
  #[doc = "source-name: _flags"]
  pub const _FLAGS_OFFSET: usize = 0;
  #[doc = "source-name: _flags"]
  pub unsafe fn _flags(&self) -> [u8; 112] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: _flags"]
  pub unsafe fn set__flags(&mut self, value: [u8; 112]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FLAGS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::Conditions {
  /// source-name: HasPermission
  /// Generated native callable for HasPermission.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn has_permission_145e4612c0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    permission_id: u32,
    excluded_condition1: i32,
    excluded_condition2: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_145e4612c0b1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, i32, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          permission_id,
          excluded_condition1,
          excluded_condition2
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::Conditions {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_c55cdb79d3<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_c55cdb79d3f0>()?;
    __andromeda_prepared.revalidate(context)
  }
}