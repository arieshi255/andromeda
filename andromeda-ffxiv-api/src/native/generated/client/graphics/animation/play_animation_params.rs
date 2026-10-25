// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PlayAnimationParams {
  #[doc = "source-name: Unk0"]
  pub unk0: u32,
  #[doc = "source-name: EaseTime"]
  pub ease_time: f32,
  #[doc = "source-name: ControlListener"]
  pub control_listener: *mut crate::native::client::graphics::animation::IAnimationControllerListener,
  #[doc = "source-name: MaxCycles"]
  pub max_cycles: i16,
  #[doc = "source-name: StartTimeFrames"]
  pub start_time_frames: i16,
  #[doc = "source-name: EndTimeFrames"]
  pub end_time_frames: i16,
  #[doc = "source-name: Unk16"]
  pub unk16: u8,
  pub __tail: [u8; 1]
}
