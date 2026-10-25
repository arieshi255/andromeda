// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct Effect {
  #[doc = "source-name: Type"]
  pub type_: u8,
  #[doc = "source-name: Param0"]
  pub param0: u8,
  #[doc = "source-name: Param1"]
  pub param1: u8,
  #[doc = "source-name: Param2"]
  pub param2: u8,
  #[doc = "source-name: Param3"]
  pub param3: u8,
  #[doc = "source-name: Param4"]
  pub param4: u8,
  #[doc = "source-name: Value"]
  pub value: u16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EffectEntry {
  #[doc = "source-name: GlobalSequence"]
  pub global_sequence: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: TargetIndex"]
  pub target_index: u8,
  #[doc = "source-name: ActionType"]
  pub action_type: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: ActionId"]
  pub action_id: u32,
  #[doc = "source-name: SpellId"]
  pub spell_id: u16,
  pub __pad_2: [u8; 6],
  #[doc = "source-name: Source"]
  pub source: crate::native::client::game::object::GameObjectId,
  #[doc = "source-name: SourceConfirmed"]
  pub source_confirmed: u8,
  pub __pad_3: [u8; 7],
  #[doc = "source-name: Target"]
  pub target: crate::native::client::game::object::GameObjectId,
  #[doc = "source-name: TargetConfirmed"]
  pub target_confirmed: u8,
  pub __pad_4: [u8; 7],
  #[doc = "source-name: Effects"]
  pub effects: crate::native::client::game::character::action_effect_handler_members::TargetEffects
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Header {
  #[doc = "source-name: AnimationTargetId"]
  pub animation_target_id: crate::native::client::game::object::GameObjectId,
  #[doc = "source-name: ActionId"]
  pub action_id: u32,
  #[doc = "source-name: GlobalSequence"]
  pub global_sequence: u32,
  #[doc = "source-name: AnimationLock"]
  pub animation_lock: f32,
  #[doc = "source-name: BallistaEntityId"]
  pub ballista_entity_id: u32,
  #[doc = "source-name: SourceSequence"]
  pub source_sequence: u16,
  #[doc = "source-name: RotationInt"]
  pub rotation_int: u16,
  #[doc = "source-name: SpellId"]
  pub spell_id: u16,
  #[doc = "source-name: AnimationVariation"]
  pub animation_variation: u8,
  #[doc = "source-name: ActionType"]
  pub action_type: u8,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  #[doc = "source-name: NumTargets"]
  pub num_targets: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct TargetEffects {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetEffects {
  #[doc = "source-name: _effects"]
  pub const _EFFECTS_OFFSET: usize = 0;
  #[doc = "source-name: _effects"]
  pub unsafe fn _effects(&self) -> [crate::native::client::game::character::action_effect_handler_members::Effect; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_EFFECTS_OFFSET).cast())
  }
  #[doc = "source-name: _effects"]
  pub unsafe fn set__effects(
    &mut self,
    value: [crate::native::client::game::character::action_effect_handler_members::Effect; 8]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_EFFECTS_OFFSET).cast(), value);
  }
}
