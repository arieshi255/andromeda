// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EnvSoundState {
  pub __pad_0: [u8; 32],
  #[doc = "source-name: SoundData"]
  pub sound_data: *mut crate::native::client::sound::SoundData,
  pub __tail: [u8; 64]
}
