// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ClipSoundManager {
  #[doc = "source-name: SoundManager"]
  pub sound_manager: *mut crate::native::client::sound::SoundManager,
  #[doc = "source-name: CriticalSection"]
  pub critical_section: *mut u8,
  pub __tail: [u8; 32]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SoundBus(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: BG"]
  pub const BG: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: BGEnv"]
  pub const BG_ENV: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: CommonVFX"]
  pub const COMMON_VFX: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: Foot"]
  pub const FOOT: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: Housing"]
  pub const HOUSING: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: Instruments"]
  pub const INSTRUMENTS: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: Movie"]
  pub const MOVIE: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: Music"]
  pub const MUSIC: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: Orchestrion"]
  pub const ORCHESTRION: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: PlacedNPC"]
  pub const PLACED_NPC: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: RandomWind"]
  pub const RANDOM_WIND: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: SE"]
  pub const SE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: System"]
  pub const SYSTEM: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: TimeStretchBGM"]
  pub const TIME_STRETCH_BGM: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: Unknown0"]
  pub const UNKNOWN0: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: Unknown1"]
  pub const UNKNOWN1: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: Vibration"]
  pub const VIBRATION: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: Voice"]
  pub const VOICE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: Walla"]
  pub const WALLA: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  #[doc = "source-name: Zingle"]
  pub const ZINGLE: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundBus {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SoundManager {
  pub __storage: [u8; 7440]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: ActiveSoundDataListHead"]
  pub const ACTIVE_SOUND_DATA_LIST_HEAD_OFFSET: usize = 560;
  #[doc = "source-name: ActiveSoundDataListHead"]
  pub unsafe fn active_sound_data_list_head(&self) -> *mut crate::native::client::sound::SoundData {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ACTIVE_SOUND_DATA_LIST_HEAD_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ActiveSoundDataListHead"]
  pub unsafe fn set_active_sound_data_list_head(&mut self, value: *mut crate::native::client::sound::SoundData) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ACTIVE_SOUND_DATA_LIST_HEAD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: ActiveVolume"]
  pub const ACTIVE_VOLUME_OFFSET: usize = 56;
  #[doc = "source-name: ActiveVolume"]
  pub unsafe fn active_volume(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_VOLUME_OFFSET).cast())
  }
  #[doc = "source-name: ActiveVolume"]
  pub unsafe fn set_active_volume(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTIVE_VOLUME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: CriticalSection"]
  pub const CRITICAL_SECTION_OFFSET: usize = 808;
  #[doc = "source-name: CriticalSection"]
  pub unsafe fn critical_section(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CRITICAL_SECTION_OFFSET).cast())
  }
  #[doc = "source-name: CriticalSection"]
  pub unsafe fn set_critical_section(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CRITICAL_SECTION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: Disabled"]
  pub const DISABLED_OFFSET: usize = 49;
  #[doc = "source-name: Disabled"]
  pub unsafe fn disabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISABLED_OFFSET).cast())
  }
  #[doc = "source-name: Disabled"]
  pub unsafe fn set_disabled(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DISABLED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: InactiveSoundDataListHead"]
  pub const INACTIVE_SOUND_DATA_LIST_HEAD_OFFSET: usize = 552;
  #[doc = "source-name: InactiveSoundDataListHead"]
  pub unsafe fn inactive_sound_data_list_head(&self) -> *mut crate::native::client::sound::SoundData {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INACTIVE_SOUND_DATA_LIST_HEAD_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InactiveSoundDataListHead"]
  pub unsafe fn set_inactive_sound_data_list_head(&mut self, value: *mut crate::native::client::sound::SoundData) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INACTIVE_SOUND_DATA_LIST_HEAD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: IsSndMaster"]
  pub const IS_SND_MASTER_OFFSET: usize = 587;
  #[doc = "source-name: IsSndMaster"]
  pub unsafe fn is_snd_master(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_SND_MASTER_OFFSET).cast())
  }
  #[doc = "source-name: IsSndMaster"]
  pub unsafe fn set_is_snd_master(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_SND_MASTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: MasterVolume"]
  pub const MASTER_VOLUME_OFFSET: usize = 52;
  #[doc = "source-name: MasterVolume"]
  pub unsafe fn master_volume(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MASTER_VOLUME_OFFSET).cast())
  }
  #[doc = "source-name: MasterVolume"]
  pub unsafe fn set_master_volume(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MASTER_VOLUME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: OrchestrionPosX"]
  pub const ORCHESTRION_POS_X_OFFSET: usize = 7144;
  #[doc = "source-name: OrchestrionPosX"]
  pub unsafe fn orchestrion_pos_x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORCHESTRION_POS_X_OFFSET).cast())
  }
  #[doc = "source-name: OrchestrionPosX"]
  pub unsafe fn set_orchestrion_pos_x(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ORCHESTRION_POS_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: OrchestrionPosY"]
  pub const ORCHESTRION_POS_Y_OFFSET: usize = 7148;
  #[doc = "source-name: OrchestrionPosY"]
  pub unsafe fn orchestrion_pos_y(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORCHESTRION_POS_Y_OFFSET).cast())
  }
  #[doc = "source-name: OrchestrionPosY"]
  pub unsafe fn set_orchestrion_pos_y(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ORCHESTRION_POS_Y_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: OrchestrionPosZ"]
  pub const ORCHESTRION_POS_Z_OFFSET: usize = 7152;
  #[doc = "source-name: OrchestrionPosZ"]
  pub unsafe fn orchestrion_pos_z(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORCHESTRION_POS_Z_OFFSET).cast())
  }
  #[doc = "source-name: OrchestrionPosZ"]
  pub unsafe fn set_orchestrion_pos_z(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ORCHESTRION_POS_Z_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: PlaySoundsWhenWindowInactive"]
  pub const PLAY_SOUNDS_WHEN_WINDOW_INACTIVE_OFFSET: usize = 586;
  #[doc = "source-name: PlaySoundsWhenWindowInactive"]
  pub unsafe fn play_sounds_when_window_inactive(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PLAY_SOUNDS_WHEN_WINDOW_INACTIVE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: PlaySoundsWhenWindowInactive"]
  pub unsafe fn set_play_sounds_when_window_inactive(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PLAY_SOUNDS_WHEN_WINDOW_INACTIVE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: ResourceEventListener"]
  pub const RESOURCE_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: ResourceEventListener"]
  pub unsafe fn resource_event_listener(&self) -> crate::native::client::system::resource::ResourceEventListener {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOURCE_EVENT_LISTENER_OFFSET).cast())
  }
  #[doc = "source-name: ResourceEventListener"]
  pub unsafe fn set_resource_event_listener(
    &mut self,
    value: crate::native::client::system::resource::ResourceEventListener
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESOURCE_EVENT_LISTENER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: SoundDataPool"]
  pub const SOUND_DATA_POOL_OFFSET: usize = 544;
  #[doc = "source-name: SoundDataPool"]
  pub unsafe fn sound_data_pool(&self) -> *mut crate::native::client::sound::sound_manager_members::SoundDataMemory {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOUND_DATA_POOL_OFFSET).cast())
  }
  #[doc = "source-name: SoundDataPool"]
  pub unsafe fn set_sound_data_pool(
    &mut self,
    value: *mut crate::native::client::sound::sound_manager_members::SoundDataMemory
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SOUND_DATA_POOL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: Thread"]
  pub const THREAD_OFFSET: usize = 8;
  #[doc = "source-name: Thread"]
  pub unsafe fn thread(&self) -> crate::native::client::system::threading::Thread {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::THREAD_OFFSET).cast())
  }
  #[doc = "source-name: Thread"]
  pub unsafe fn set_thread(&mut self, value: crate::native::client::system::threading::Thread) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::THREAD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::sound::sound_manager_members::SoundManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::sound::sound_manager_members::SoundManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: WeatherSoundData"]
  pub const WEATHER_SOUND_DATA_OFFSET: usize = 800;
  #[doc = "source-name: WeatherSoundData"]
  pub unsafe fn weather_sound_data(&self) -> *mut crate::native::client::sound::SoundData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEATHER_SOUND_DATA_OFFSET).cast())
  }
  #[doc = "source-name: WeatherSoundData"]
  pub unsafe fn set_weather_sound_data(&mut self, value: *mut crate::native::client::sound::SoundData) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WEATHER_SOUND_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: WindowInactive"]
  pub const WINDOW_INACTIVE_OFFSET: usize = 588;
  #[doc = "source-name: WindowInactive"]
  pub unsafe fn window_inactive(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WINDOW_INACTIVE_OFFSET).cast())
  }
  #[doc = "source-name: WindowInactive"]
  pub unsafe fn set_window_inactive(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WINDOW_INACTIVE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _FFTBlue1"]
  pub const _FFT_BLUE1_OFFSET: usize = 4960;
  #[doc = "source-name: _FFTBlue1"]
  pub unsafe fn _fft_blue1(&self) -> [f32; 256] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FFT_BLUE1_OFFSET).cast())
  }
  #[doc = "source-name: _FFTBlue1"]
  pub unsafe fn set__fft_blue1(&mut self, value: [f32; 256]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FFT_BLUE1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _FFTBlue2"]
  pub const _FFT_BLUE2_OFFSET: usize = 5984;
  #[doc = "source-name: _FFTBlue2"]
  pub unsafe fn _fft_blue2(&self) -> [f32; 256] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FFT_BLUE2_OFFSET).cast())
  }
  #[doc = "source-name: _FFTBlue2"]
  pub unsafe fn set__fft_blue2(&mut self, value: [f32; 256]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FFT_BLUE2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _FFTGreen1"]
  pub const _FFT_GREEN1_OFFSET: usize = 2912;
  #[doc = "source-name: _FFTGreen1"]
  pub unsafe fn _fft_green1(&self) -> [f32; 256] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FFT_GREEN1_OFFSET).cast())
  }
  #[doc = "source-name: _FFTGreen1"]
  pub unsafe fn set__fft_green1(&mut self, value: [f32; 256]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FFT_GREEN1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _FFTGreen2"]
  pub const _FFT_GREEN2_OFFSET: usize = 3936;
  #[doc = "source-name: _FFTGreen2"]
  pub unsafe fn _fft_green2(&self) -> [f32; 256] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FFT_GREEN2_OFFSET).cast())
  }
  #[doc = "source-name: _FFTGreen2"]
  pub unsafe fn set__fft_green2(&mut self, value: [f32; 256]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FFT_GREEN2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _FFTRed1"]
  pub const _FFT_RED1_OFFSET: usize = 864;
  #[doc = "source-name: _FFTRed1"]
  pub unsafe fn _fft_red1(&self) -> [f32; 256] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FFT_RED1_OFFSET).cast())
  }
  #[doc = "source-name: _FFTRed1"]
  pub unsafe fn set__fft_red1(&mut self, value: [f32; 256]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FFT_RED1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _FFTRed2"]
  pub const _FFT_RED2_OFFSET: usize = 1888;
  #[doc = "source-name: _FFTRed2"]
  pub unsafe fn _fft_red2(&self) -> [f32; 256] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FFT_RED2_OFFSET).cast())
  }
  #[doc = "source-name: _FFTRed2"]
  pub unsafe fn set__fft_red2(&mut self, value: [f32; 256]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FFT_RED2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _busAlwaysOn"]
  pub const _BUS_ALWAYS_ON_OFFSET: usize = 501;
  #[doc = "source-name: _busAlwaysOn"]
  pub unsafe fn _bus_always_on(&self) -> [u8; 21] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_BUS_ALWAYS_ON_OFFSET).cast())
  }
  #[doc = "source-name: _busAlwaysOn"]
  pub unsafe fn set__bus_always_on(&mut self, value: [u8; 21]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_BUS_ALWAYS_ON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _busMuted"]
  pub const _BUS_MUTED_OFFSET: usize = 480;
  #[doc = "source-name: _busMuted"]
  pub unsafe fn _bus_muted(&self) -> [u8; 21] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_BUS_MUTED_OFFSET).cast())
  }
  #[doc = "source-name: _busMuted"]
  pub unsafe fn set__bus_muted(&mut self, value: [u8; 21]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_BUS_MUTED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _orchestrionPath"]
  pub const _ORCHESTRION_PATH_OFFSET: usize = 7156;
  #[doc = "source-name: _orchestrionPath"]
  pub unsafe fn _orchestrion_path(&self) -> [u8; 260] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ORCHESTRION_PATH_OFFSET).cast())
  }
  #[doc = "source-name: _orchestrionPath"]
  pub unsafe fn set__orchestrion_path(&mut self, value: [u8; 260]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_ORCHESTRION_PATH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _unkVolume2"]
  pub const _UNK_VOLUME2_OFFSET: usize = 144;
  #[doc = "source-name: _unkVolume2"]
  pub unsafe fn _unk_volume2(&self) -> [f32; 21] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK_VOLUME2_OFFSET).cast())
  }
  #[doc = "source-name: _unkVolume2"]
  pub unsafe fn set__unk_volume2(&mut self, value: [f32; 21]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK_VOLUME2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _unkVolume3"]
  pub const _UNK_VOLUME3_OFFSET: usize = 228;
  #[doc = "source-name: _unkVolume3"]
  pub unsafe fn _unk_volume3(&self) -> [f32; 21] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK_VOLUME3_OFFSET).cast())
  }
  #[doc = "source-name: _unkVolume3"]
  pub unsafe fn set__unk_volume3(&mut self, value: [f32; 21]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK_VOLUME3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _unkVolume4"]
  pub const _UNK_VOLUME4_OFFSET: usize = 312;
  #[doc = "source-name: _unkVolume4"]
  pub unsafe fn _unk_volume4(&self) -> [f32; 21] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK_VOLUME4_OFFSET).cast())
  }
  #[doc = "source-name: _unkVolume4"]
  pub unsafe fn set__unk_volume4(&mut self, value: [f32; 21]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK_VOLUME4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _unkVolume5"]
  pub const _UNK_VOLUME5_OFFSET: usize = 396;
  #[doc = "source-name: _unkVolume5"]
  pub unsafe fn _unk_volume5(&self) -> [f32; 21] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK_VOLUME5_OFFSET).cast())
  }
  #[doc = "source-name: _unkVolume5"]
  pub unsafe fn set__unk_volume5(&mut self, value: [f32; 21]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK_VOLUME5_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: _volume"]
  pub const _VOLUME_OFFSET: usize = 60;
  #[doc = "source-name: _volume"]
  pub unsafe fn _volume(&self) -> [f32; 21] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_VOLUME_OFFSET).cast())
  }
  #[doc = "source-name: _volume"]
  pub unsafe fn set__volume(&mut self, value: [f32; 21]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_VOLUME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: ResourceEventListener.VirtualTable"]
  pub const BASE_RESOURCE_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ResourceEventListener.VirtualTable"]  pub unsafe fn base_resource_event_listener_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::resource::resource_event_listener_members::ResourceEventListenerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: Thread.AffinityMask"]
  pub const BASE_THREAD_AFFINITY_MASK_OFFSET: usize = 36;
  #[doc = "source-name: Thread.AffinityMask"]
  pub unsafe fn base_thread_affinity_mask_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_AFFINITY_MASK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: Thread.EventHandle"]
  pub const BASE_THREAD_EVENT_HANDLE_OFFSET: usize = 16;
  #[doc = "source-name: Thread.EventHandle"]
  pub unsafe fn base_thread_event_handle_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_EVENT_HANDLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: Thread.HasRequestedStop"]
  pub const BASE_THREAD_HAS_REQUESTED_STOP_OFFSET: usize = 40;
  #[doc = "source-name: Thread.HasRequestedStop"]
  pub unsafe fn base_thread_has_requested_stop_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_HAS_REQUESTED_STOP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: Thread.ThreadHandle"]
  pub const BASE_THREAD_THREAD_HANDLE_OFFSET: usize = 24;
  #[doc = "source-name: Thread.ThreadHandle"]
  pub unsafe fn base_thread_thread_handle_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_THREAD_HANDLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: Thread.ThreadId"]
  pub const BASE_THREAD_THREAD_ID_OFFSET: usize = 32;
  #[doc = "source-name: Thread.ThreadId"]
  pub unsafe fn base_thread_thread_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_THREAD_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundManager {
  #[doc = "source-name: Thread.VirtualTable"]
  pub const BASE_THREAD_VIRTUAL_TABLE_OFFSET: usize = 8;
  #[doc = "source-name: Thread.VirtualTable"]
  pub unsafe fn base_thread_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::threading::thread_members::ThreadVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SoundVolumeCategory(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundVolumeCategory {
  #[doc = "source-name: BypassVolumeRules"]
  pub const BYPASS_VOLUME_RULES: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundVolumeCategory {
  #[doc = "source-name: NoPlay"]
  pub const NO_PLAY: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundVolumeCategory {
  #[doc = "source-name: Other"]
  pub const OTHER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundVolumeCategory {
  #[doc = "source-name: Party"]
  pub const PARTY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundVolumeCategory {
  #[doc = "source-name: Player"]
  pub const PLAYER: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundVolumeCategory {
  #[doc = "source-name: Unk3"]
  pub const UNK3: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundVolumeCategory {
  #[doc = "source-name: Unk4"]
  pub const UNK4: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundVolumeCategory {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::sound::SoundManager {
  /// source-name: AcquireSoundData
  /// Generated native callable for AcquireSoundData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn acquire_sound_data_b2b9bb5748<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::sound::SoundData, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b2b9bb574829>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::sound::SoundData =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::sound::SoundManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_44adabe5ab<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_44adabe5ab72>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::sound::SoundManager {
  /// source-name: PlayLayoutSound
  /// Generated native callable for PlayLayoutSound.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn play_layout_sound_2f32caf6ec<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    resource_handle: *mut crate::native::client::system::resource::handle::SoundResourceHandle,
    options: *mut crate::native::client::sound::SoundLayoutOptions,
    size: u16
  ) -> Result<*mut crate::native::client::sound::SoundData, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2f32caf6ecb4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::resource::handle::SoundResourceHandle,
        *mut crate::native::client::sound::SoundLayoutOptions,
        u16
      ) -> *mut crate::native::client::sound::SoundData = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, resource_handle, options, size) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::sound::SoundManager {
  /// source-name: ReleaseSoundData
  /// Generated native callable for ReleaseSoundData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn release_sound_data_0991681ffe<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    sound_data: *mut crate::native::client::sound::SoundData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0991681ffe8f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::sound::SoundData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, sound_data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::sound::SoundManager {
  /// source-name: SetBgmEnabled
  /// Generated native callable for SetBgmEnabled.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_bgm_enabled_7a5a218c08<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7a5a218c088d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::sound::SoundManager {
  /// source-name: SetEnvironmentEnabled
  /// Generated native callable for SetEnvironmentEnabled.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_environment_enabled_23bb382ece<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_23bb382ece8a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::sound::SoundManager {
  /// source-name: SetMasterEnabled
  /// Generated native callable for SetMasterEnabled.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_master_enabled_4a23e61b8a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4a23e61b8ad5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::sound::SoundManager {
  /// source-name: SetPerfomEnabled
  /// Generated native callable for SetPerfomEnabled.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_perfom_enabled_4bf279b02d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4bf279b02d97>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::sound::SoundManager {
  /// source-name: SetSoundEffectsEnabled
  /// Generated native callable for SetSoundEffectsEnabled.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_sound_effects_enabled_c1f386f883<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c1f386f883a8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::sound::SoundManager {
  /// source-name: SetSystemEnabled
  /// Generated native callable for SetSystemEnabled.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_system_enabled_fe065a85c9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fe065a85c9bd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::sound::SoundManager {
  /// source-name: SetVoiceEnabled
  /// Generated native callable for SetVoiceEnabled.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_voice_enabled_6deffd2afa<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6deffd2afa0e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}