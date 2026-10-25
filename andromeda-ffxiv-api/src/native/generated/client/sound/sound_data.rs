// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SoundData {
  pub __storage: [u8; 208]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: DriverResourceIndex"]
  pub const DRIVER_RESOURCE_INDEX_OFFSET: usize = 156;
  #[doc = "source-name: DriverResourceIndex"]
  pub unsafe fn driver_resource_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRIVER_RESOURCE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: DriverResourceIndex"]
  pub unsafe fn set_driver_resource_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DRIVER_RESOURCE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: FadeInDuration"]
  pub const FADE_IN_DURATION_OFFSET: usize = 48;
  #[doc = "source-name: FadeInDuration"]
  pub unsafe fn fade_in_duration(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_IN_DURATION_OFFSET).cast())
  }
  #[doc = "source-name: FadeInDuration"]
  pub unsafe fn set_fade_in_duration(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FADE_IN_DURATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: FadeOutDuration"]
  pub const FADE_OUT_DURATION_OFFSET: usize = 136;
  #[doc = "source-name: FadeOutDuration"]
  pub unsafe fn fade_out_duration(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_OUT_DURATION_OFFSET).cast())
  }
  #[doc = "source-name: FadeOutDuration"]
  pub unsafe fn set_fade_out_duration(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FADE_OUT_DURATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: ISoundData"]
  pub const I_SOUND_DATA_OFFSET: usize = 0;
  #[doc = "source-name: ISoundData"]
  pub unsafe fn i_sound_data(&self) -> crate::native::client::sound::ISoundData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::I_SOUND_DATA_OFFSET).cast())
  }
  #[doc = "source-name: ISoundData"]
  pub unsafe fn set_i_sound_data(&mut self, value: crate::native::client::sound::ISoundData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::I_SOUND_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: IsAutoReleaseEnabled"]
  pub const IS_AUTO_RELEASE_ENABLED_OFFSET: usize = 187;
  #[doc = "source-name: IsAutoReleaseEnabled"]
  pub unsafe fn is_auto_release_enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_AUTO_RELEASE_ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: IsAutoReleaseEnabled"]
  pub unsafe fn set_is_auto_release_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_AUTO_RELEASE_ENABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: IsDefaultFadeOut"]
  pub const IS_DEFAULT_FADE_OUT_OFFSET: usize = 197;
  #[doc = "source-name: IsDefaultFadeOut"]
  pub unsafe fn is_default_fade_out(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_DEFAULT_FADE_OUT_OFFSET).cast())
  }
  #[doc = "source-name: IsDefaultFadeOut"]
  pub unsafe fn set_is_default_fade_out(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_DEFAULT_FADE_OUT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: IsFadeInEnabled"]
  pub const IS_FADE_IN_ENABLED_OFFSET: usize = 186;
  #[doc = "source-name: IsFadeInEnabled"]
  pub unsafe fn is_fade_in_enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_FADE_IN_ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: IsFadeInEnabled"]
  pub unsafe fn set_is_fade_in_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_FADE_IN_ENABLED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: IsFadeOutEnabled"]
  pub const IS_FADE_OUT_ENABLED_OFFSET: usize = 189;
  #[doc = "source-name: IsFadeOutEnabled"]
  pub unsafe fn is_fade_out_enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_FADE_OUT_ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: IsFadeOutEnabled"]
  pub unsafe fn set_is_fade_out_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_FADE_OUT_ENABLED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: IsLoadingSoundResource"]
  pub const IS_LOADING_SOUND_RESOURCE_OFFSET: usize = 184;
  #[doc = "source-name: IsLoadingSoundResource"]
  pub unsafe fn is_loading_sound_resource(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_LOADING_SOUND_RESOURCE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsLoadingSoundResource"]
  pub unsafe fn set_is_loading_sound_resource(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_LOADING_SOUND_RESOURCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: IsLocalPlayer"]
  pub const IS_LOCAL_PLAYER_OFFSET: usize = 195;
  #[doc = "source-name: IsLocalPlayer"]
  pub unsafe fn is_local_player(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_LOCAL_PLAYER_OFFSET).cast())
  }
  #[doc = "source-name: IsLocalPlayer"]
  pub unsafe fn set_is_local_player(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_LOCAL_PLAYER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: IsPositional"]
  pub const IS_POSITIONAL_OFFSET: usize = 185;
  #[doc = "source-name: IsPositional"]
  pub unsafe fn is_positional(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_POSITIONAL_OFFSET).cast())
  }
  #[doc = "source-name: IsPositional"]
  pub unsafe fn set_is_positional(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_POSITIONAL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: MidiNote"]
  pub const MIDI_NOTE_OFFSET: usize = 140;
  #[doc = "source-name: MidiNote"]
  pub unsafe fn midi_note(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MIDI_NOTE_OFFSET).cast())
  }
  #[doc = "source-name: MidiNote"]
  pub unsafe fn set_midi_note(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MIDI_NOTE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: PosX"]
  pub const POS_X_OFFSET: usize = 104;
  #[doc = "source-name: PosX"]
  pub unsafe fn pos_x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POS_X_OFFSET).cast())
  }
  #[doc = "source-name: PosX"]
  pub unsafe fn set_pos_x(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POS_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: PosY"]
  pub const POS_Y_OFFSET: usize = 108;
  #[doc = "source-name: PosY"]
  pub unsafe fn pos_y(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POS_Y_OFFSET).cast())
  }
  #[doc = "source-name: PosY"]
  pub unsafe fn set_pos_y(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POS_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: PosZ"]
  pub const POS_Z_OFFSET: usize = 112;
  #[doc = "source-name: PosZ"]
  pub unsafe fn pos_z(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POS_Z_OFFSET).cast())
  }
  #[doc = "source-name: PosZ"]
  pub unsafe fn set_pos_z(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POS_Z_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: SoundController"]
  pub const SOUND_CONTROLLER_OFFSET: usize = 56;
  #[doc = "source-name: SoundController"]
  pub unsafe fn sound_controller(&self) -> crate::native::client::sound::SoundDataSoundController {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOUND_CONTROLLER_OFFSET).cast())
  }
  #[doc = "source-name: SoundController"]
  pub unsafe fn set_sound_controller(&mut self, value: crate::native::client::sound::SoundDataSoundController) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SOUND_CONTROLLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: SoundLayoutOptions"]
  pub const SOUND_LAYOUT_OPTIONS_OFFSET: usize = 160;
  #[doc = "source-name: SoundLayoutOptions"]
  pub unsafe fn sound_layout_options(&self) -> *mut crate::native::client::sound::SoundLayoutOptions {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOUND_LAYOUT_OPTIONS_OFFSET).cast())
  }
  #[doc = "source-name: SoundLayoutOptions"]
  pub unsafe fn set_sound_layout_options(&mut self, value: *mut crate::native::client::sound::SoundLayoutOptions) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SOUND_LAYOUT_OPTIONS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: SoundNumber"]
  pub const SOUND_NUMBER_OFFSET: usize = 124;
  #[doc = "source-name: SoundNumber"]
  pub unsafe fn sound_number(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOUND_NUMBER_OFFSET).cast())
  }
  #[doc = "source-name: SoundNumber"]
  pub unsafe fn set_sound_number(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SOUND_NUMBER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: SoundResourceHandle"]
  pub const SOUND_RESOURCE_HANDLE_OFFSET: usize = 40;
  #[doc = "source-name: SoundResourceHandle"]
  pub unsafe fn sound_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::SoundResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOUND_RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: SoundResourceHandle"]
  pub unsafe fn set_sound_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::SoundResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SOUND_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: Speed"]
  pub const SPEED_OFFSET: usize = 116;
  #[doc = "source-name: Speed"]
  pub unsafe fn speed(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPEED_OFFSET).cast())
  }
  #[doc = "source-name: Speed"]
  pub unsafe fn set_speed(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SPEED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: Unk64"]
  pub const UNK64_OFFSET: usize = 100;
  #[doc = "source-name: Unk64"]
  pub unsafe fn unk64(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK64_OFFSET).cast())
  }
  #[doc = "source-name: Unk64"]
  pub unsafe fn set_unk64(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK64_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: Unk78"]
  pub const UNK78_OFFSET: usize = 120;
  #[doc = "source-name: Unk78"]
  pub unsafe fn unk78(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK78_OFFSET).cast())
  }
  #[doc = "source-name: Unk78"]
  pub unsafe fn set_unk78(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK78_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: Unk80"]
  pub const UNK80_OFFSET: usize = 128;
  #[doc = "source-name: Unk80"]
  pub unsafe fn unk80(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK80_OFFSET).cast())
  }
  #[doc = "source-name: Unk80"]
  pub unsafe fn set_unk80(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK80_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: Unk84"]
  pub const UNK84_OFFSET: usize = 132;
  #[doc = "source-name: Unk84"]
  pub unsafe fn unk84(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK84_OFFSET).cast())
  }
  #[doc = "source-name: Unk84"]
  pub unsafe fn set_unk84(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK84_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: Unk90"]
  pub const UNK90_OFFSET: usize = 144;
  #[doc = "source-name: Unk90"]
  pub unsafe fn unk90(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK90_OFFSET).cast())
  }
  #[doc = "source-name: Unk90"]
  pub unsafe fn set_unk90(&mut self, value: isize) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK90_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: Unk98"]
  pub const UNK98_OFFSET: usize = 152;
  #[doc = "source-name: Unk98"]
  pub unsafe fn unk98(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK98_OFFSET).cast())
  }
  #[doc = "source-name: Unk98"]
  pub unsafe fn set_unk98(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK98_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: UnkB0"]
  pub const UNK_B0_OFFSET: usize = 176;
  #[doc = "source-name: UnkB0"]
  pub unsafe fn unk_b0(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_B0_OFFSET).cast())
  }
  #[doc = "source-name: UnkB0"]
  pub unsafe fn set_unk_b0(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_B0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: UnkBC"]
  pub const UNK_BC_OFFSET: usize = 188;
  #[doc = "source-name: UnkBC"]
  pub unsafe fn unk_bc(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_BC_OFFSET).cast())
  }
  #[doc = "source-name: UnkBC"]
  pub unsafe fn set_unk_bc(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_BC_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: UnkBE"]
  pub const UNK_BE_OFFSET: usize = 190;
  #[doc = "source-name: UnkBE"]
  pub unsafe fn unk_be(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_BE_OFFSET).cast())
  }
  #[doc = "source-name: UnkBE"]
  pub unsafe fn set_unk_be(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_BE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: UnkBF"]
  pub const UNK_BF_OFFSET: usize = 191;
  #[doc = "source-name: UnkBF"]
  pub unsafe fn unk_bf(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_BF_OFFSET).cast())
  }
  #[doc = "source-name: UnkBF"]
  pub unsafe fn set_unk_bf(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_BF_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: UnkC0"]
  pub const UNK_C0_OFFSET: usize = 192;
  #[doc = "source-name: UnkC0"]
  pub unsafe fn unk_c0(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_C0_OFFSET).cast())
  }
  #[doc = "source-name: UnkC0"]
  pub unsafe fn set_unk_c0(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_C0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: UnkC1"]
  pub const UNK_C1_OFFSET: usize = 193;
  #[doc = "source-name: UnkC1"]
  pub unsafe fn unk_c1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_C1_OFFSET).cast())
  }
  #[doc = "source-name: UnkC1"]
  pub unsafe fn set_unk_c1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_C1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: UnkC2"]
  pub const UNK_C2_OFFSET: usize = 194;
  #[doc = "source-name: UnkC2"]
  pub unsafe fn unk_c2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_C2_OFFSET).cast())
  }
  #[doc = "source-name: UnkC2"]
  pub unsafe fn set_unk_c2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_C2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: UnkC4"]
  pub const UNK_C4_OFFSET: usize = 196;
  #[doc = "source-name: UnkC4"]
  pub unsafe fn unk_c4(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_C4_OFFSET).cast())
  }
  #[doc = "source-name: UnkC4"]
  pub unsafe fn set_unk_c4(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_C4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: UnkC8"]
  pub const UNK_C8_OFFSET: usize = 200;
  #[doc = "source-name: UnkC8"]
  pub unsafe fn unk_c8(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_C8_OFFSET).cast())
  }
  #[doc = "source-name: UnkC8"]
  pub unsafe fn set_unk_c8(&mut self, value: isize) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_C8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::sound::sound_data_members::SoundDataVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::sound::sound_data_members::SoundDataVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: Volume"]
  pub const VOLUME_OFFSET: usize = 96;
  #[doc = "source-name: Volume"]
  pub unsafe fn volume(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VOLUME_OFFSET).cast())
  }
  #[doc = "source-name: Volume"]
  pub unsafe fn set_volume(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VOLUME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: VolumeCategory"]
  pub const VOLUME_CATEGORY_OFFSET: usize = 180;
  #[doc = "source-name: VolumeCategory"]
  pub unsafe fn volume_category(&self) -> crate::native::client::sound::SoundVolumeCategory {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VOLUME_CATEGORY_OFFSET).cast())
  }
  #[doc = "source-name: VolumeCategory"]
  pub unsafe fn set_volume_category(&mut self, value: crate::native::client::sound::SoundVolumeCategory) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VOLUME_CATEGORY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: ISoundData.IsActive"]
  pub const BASE_I_SOUND_DATA_IS_ACTIVE_OFFSET: usize = 36;
  #[doc = "source-name: ISoundData.IsActive"]
  pub unsafe fn base_i_sound_data_is_active_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_SOUND_DATA_IS_ACTIVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: ISoundData.Next"]
  pub const BASE_I_SOUND_DATA_NEXT_OFFSET: usize = 24;
  #[doc = "source-name: ISoundData.Next"]
  pub unsafe fn base_i_sound_data_next_ptr(&self) -> *const *mut crate::native::client::sound::ISoundData {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_SOUND_DATA_NEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundData {
  #[doc = "source-name: ISoundData.VirtualTable"]
  pub const BASE_I_SOUND_DATA_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ISoundData.VirtualTable"]
  pub unsafe fn base_i_sound_data_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::sound::i_sound_data_members::ISoundDataVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_SOUND_DATA_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
