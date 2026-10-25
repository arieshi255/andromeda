// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventState {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: EventId"]
  pub event_id: crate::native::client::game::event::EventId,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: ObjectId"]
  pub object_id: crate::native::client::game::object::GameObjectId,
  #[doc = "source-name: CurrentEvent"]
  pub current_event: u8,
  pub __pad_2: [u8; 3],
  #[doc = "source-name: CurrentEventParam"]
  pub current_event_param: u32,
  #[doc = "source-name: Unk20"]
  pub unk20: u8,
  pub __pad_3: [u8; 3],
  #[doc = "source-name: OccupiedConditionId"]
  pub occupied_condition_id: i32,
  #[doc = "source-name: Unk28"]
  pub unk28: u8,
  pub __pad_4: [u8; 3],
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __tail: [u8; 3]
}
