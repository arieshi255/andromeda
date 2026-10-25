// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventIdleCamController {
  #[doc = "source-name: ObjectIndex"]
  pub object_index: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: CurrentTargetObjectId"]
  pub current_target_object_id: crate::native::client::game::object::GameObjectId,
  #[doc = "source-name: LockedTargetObjectId"]
  pub locked_target_object_id: crate::native::client::game::object::GameObjectId,
  #[doc = "source-name: Unk18"]
  pub unk18: *mut crate::native::client::game::object::GameObject,
  #[doc = "source-name: Unk20"]
  pub unk20: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: EmoteId"]
  pub emote_id: u16,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: EmoteCountdown"]
  pub emote_countdown: f32,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::game::event::event_idle_cam_controller_members::IdleCamFlag,
  pub __tail: [u8; 3]
}
