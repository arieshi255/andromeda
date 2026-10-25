// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AnimationData {
  #[doc = "source-name: Character"]
  pub character: *mut crate::native::client::game::character::Character,
  #[doc = "source-name: ActionTimelineId"]
  pub action_timeline_id: u16,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct CallbackData {
  #[doc = "source-name: IsCallbackCalled"]
  pub is_callback_called: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: IsComplete"]
  pub is_complete: u8,
  pub __tail: [u8; 13]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HandlerData {
  #[doc = "source-name: Callback"]
  pub callback: *mut crate::native::client::game::event::ActionTimelineCallbackInterface,
  #[doc = "source-name: CallbackParam"]
  pub callback_param: u64
}
