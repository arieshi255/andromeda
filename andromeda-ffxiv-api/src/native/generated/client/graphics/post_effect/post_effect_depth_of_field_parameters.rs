// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct PostEffectDepthOfFieldParameters {
  #[doc = "source-name: UseUpdatedDepthOfField"]
  pub use_updated_depth_of_field: u8,
  #[doc = "source-name: UseManualDepthOfField"]
  pub use_manual_depth_of_field: u8,
  #[doc = "source-name: UseFocusDistanceOverride"]
  pub use_focus_distance_override: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: NearFocusDistance"]
  pub near_focus_distance: f32,
  #[doc = "source-name: FarFocusDistance"]
  pub far_focus_distance: f32,
  #[doc = "source-name: FarBlurDistance"]
  pub far_blur_distance: f32,
  #[doc = "source-name: NearBlurRate"]
  pub near_blur_rate: f32,
  #[doc = "source-name: FarBlurRate"]
  pub far_blur_rate: f32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: EffectMaskRate"]
  pub effect_mask_rate: f32,
  #[doc = "source-name: FocusDistance"]
  pub focus_distance: f32,
  #[doc = "source-name: FNumber"]
  pub f_number: f32,
  #[doc = "source-name: CocNormalizationDivisor"]
  pub coc_normalization_divisor: f32,
  #[doc = "source-name: PreviousFrameWeight"]
  pub previous_frame_weight: f32,
  #[doc = "source-name: PreviousRangeScale"]
  pub previous_range_scale: f32
}
