// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CastInfo {
  #[doc = "source-name: Flags"]
  pub flags: u8,
  #[doc = "source-name: ActionType"]
  pub action_type: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: ActionId"]
  pub action_id: u32,
  #[doc = "source-name: SourceSequence"]
  pub source_sequence: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: TargetId"]
  pub target_id: crate::native::client::game::object::GameObjectId,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: TargetLocation"]
  pub target_location: crate::native::common::math::Vector3,
  #[doc = "source-name: Rotation"]
  pub rotation: f32,
  #[doc = "source-name: CurrentCastTime"]
  pub current_cast_time: f32,
  #[doc = "source-name: BaseCastTime"]
  pub base_cast_time: f32,
  #[doc = "source-name: TotalCastTime"]
  pub total_cast_time: f32,
  #[doc = "source-name: ResponseSpellId"]
  pub response_spell_id: u32,
  #[doc = "source-name: ResponseActionType"]
  pub response_action_type: crate::native::client::game::ActionType,
  #[doc = "source-name: ResponseActionId"]
  pub response_action_id: u32,
  #[doc = "source-name: ResponseGlobalSequence"]
  pub response_global_sequence: u32,
  #[doc = "source-name: ResponseSourceSequence"]
  pub response_source_sequence: u32,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: _responseTargetIds"]
  pub _response_target_ids: [crate::native::client::game::object::GameObjectId; 32],
  #[doc = "source-name: ResponseTargetCount"]
  pub response_target_count: u8,
  #[doc = "source-name: ResponseFlags"]
  pub response_flags: u8,
  pub __tail: [u8; 22]
}
