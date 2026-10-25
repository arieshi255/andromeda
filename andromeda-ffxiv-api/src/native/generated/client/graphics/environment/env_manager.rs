// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EnvManager {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: EnvScene"]
  pub env_scene: *mut crate::native::client::graphics::scene::EnvScene,
  #[doc = "source-name: DayTimeSeconds"]
  pub day_time_seconds: f32,
  #[doc = "source-name: ActiveTransitionTime"]
  pub active_transition_time: f32,
  #[doc = "source-name: CurrentTransitionTime"]
  pub current_transition_time: f32,
  #[doc = "source-name: TransitionProgress"]
  pub transition_progress: f32,
  pub __pad_1: [u8; 7],
  #[doc = "source-name: ActiveWeather"]
  pub active_weather: u8,
  #[doc = "source-name: TransitionTime"]
  pub transition_time: f32,
  pub __pad_2: [u8; 12],
  #[doc = "source-name: EnvSpace"]
  pub env_space: *mut crate::native::client::graphics::scene::EnvSpace,
  pub __pad_3: [u8; 24],
  #[doc = "source-name: EnvState"]
  pub env_state: crate::native::client::graphics::environment::EnvState,
  pub __pad_4: [u8; 128],
  #[doc = "source-name: ColorFilterOverride"]
  pub color_filter_override: crate::native::client::graphics::environment::EnvColorFilterParameters,
  pub __pad_5: [u8; 60],
  #[doc = "source-name: EnvSoundState"]
  pub env_sound_state: crate::native::client::graphics::environment::EnvSoundState,
  pub __pad_6: [u8; 16],
  #[doc = "source-name: EnvSimulator"]
  pub env_simulator: crate::native::client::graphics::environment::EnvSimulator,
  pub __pad_7: [u8; 64],
  #[doc = "source-name: ShadowCamera"]
  pub shadow_camera: crate::native::client::graphics::render::ShadowCamera,
  pub __tail: [u8; 96]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::environment::EnvManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_b6b0426842<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_b6b0426842f0>()?;
    __andromeda_prepared.revalidate(context)
  }
}