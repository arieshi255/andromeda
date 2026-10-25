// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SoundDataSoundController {
  #[doc = "source-name: SoundController"]
  pub sound_controller: crate::native::sqex::c_dev::engine::sd::driver::SoundController,
  #[doc = "source-name: Unk20"]
  pub unk20: u8,
  pub __tail: [u8; 7]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundDataSoundController {
  #[doc = "source-name: SoundController.SdMemoryAllocator"]
  pub const BASE_SOUND_CONTROLLER_SD_MEMORY_ALLOCATOR_OFFSET: usize = 0;
  #[doc = "source-name: SoundController.SdMemoryAllocator"]
  pub unsafe fn base_sound_controller_sd_memory_allocator_ptr(
    &self
  ) -> *const crate::native::sqex::c_dev::engine::sd::SdMemoryAllocator {
    (self as *const Self as *const u8)
      .add(Self::BASE_SOUND_CONTROLLER_SD_MEMORY_ALLOCATOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundDataSoundController {
  #[doc = "source-name: SoundController.SharedMutex"]
  pub const BASE_SOUND_CONTROLLER_SHARED_MUTEX_OFFSET: usize = 24;
  #[doc = "source-name: SoundController.SharedMutex"]
  pub unsafe fn base_sound_controller_shared_mutex_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_SOUND_CONTROLLER_SHARED_MUTEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundDataSoundController {
  #[doc = "source-name: SoundController.Unk08"]
  pub const BASE_SOUND_CONTROLLER_UNK08_OFFSET: usize = 8;
  #[doc = "source-name: SoundController.Unk08"]
  pub unsafe fn base_sound_controller_unk08_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_SOUND_CONTROLLER_UNK08_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundDataSoundController {
  #[doc = "source-name: SoundController.Unk10"]
  pub const BASE_SOUND_CONTROLLER_UNK10_OFFSET: usize = 16;
  #[doc = "source-name: SoundController.Unk10"]
  pub unsafe fn base_sound_controller_unk10_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_SOUND_CONTROLLER_UNK10_OFFSET)
      .cast()
  }
}
