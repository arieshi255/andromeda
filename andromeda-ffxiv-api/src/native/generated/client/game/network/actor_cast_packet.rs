// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ActorCastPacket {
  #[doc = "source-name: SpellId"]
  pub spell_id: u16,
  #[doc = "source-name: ActionType"]
  pub action_type: u8,
  #[doc = "source-name: OmenDelay"]
  pub omen_delay: u8,
  #[doc = "source-name: ActionId"]
  pub action_id: u32,
  #[doc = "source-name: CastTime"]
  pub cast_time: f32,
  #[doc = "source-name: TargetEntityId"]
  pub target_entity_id: u32,
  #[doc = "source-name: RotationInt"]
  pub rotation_int: u16,
  #[doc = "source-name: Interruptible"]
  pub interruptible: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: BallistaEntityId"]
  pub ballista_entity_id: u32,
  #[doc = "source-name: _positionInt"]
  pub _position_int: [u16; 3],
  pub __tail: [u8; 2]
}
