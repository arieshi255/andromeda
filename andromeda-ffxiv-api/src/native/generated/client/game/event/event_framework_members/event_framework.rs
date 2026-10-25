// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct QueuedActionTimelineCallback {
  #[doc = "source-name: Animation"]
  pub animation:
    crate::native::client::game::event::event_framework_members::queued_action_timeline_callback_members::AnimationData,
  #[doc = "source-name: Handler"]
  pub handler:
    crate::native::client::game::event::event_framework_members::queued_action_timeline_callback_members::HandlerData,
  #[doc = "source-name: Callback"]
  pub callback:
    crate::native::client::game::event::event_framework_members::queued_action_timeline_callback_members::CallbackData,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct QueuedFormatStringCallback {
  #[doc = "source-name: String"]
  pub string: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Parameters"]
  pub parameters: crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
  #[doc = "source-name: Callback"]
  pub callback: *mut crate::native::client::game::event::FormatStringCallbackInterface,
  #[doc = "source-name: CallbackParam"]
  pub callback_param: u64,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __tail: [u8; 7]
}
