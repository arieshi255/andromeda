// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct SoundDataMemory {
  pub __storage: [u8; 53248]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundDataMemory {
  #[doc = "source-name: _entries"]
  pub const _ENTRIES_OFFSET: usize = 0;
  #[doc = "source-name: _entries"]
  pub unsafe fn _entries(&self) -> [crate::native::client::sound::SoundData; 256] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: _entries"]
  pub unsafe fn set__entries(&mut self, value: [crate::native::client::sound::SoundData; 256]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ENTRIES_OFFSET).cast(), value);
  }
}
