// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct AtkTimelineAnimation {
  pub __storage: [u8; 136]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineAnimation {
  #[doc = "source-name: EndFrameIdx"]
  pub const END_FRAME_IDX_OFFSET: usize = 2;
  #[doc = "source-name: EndFrameIdx"]
  pub unsafe fn end_frame_idx(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::END_FRAME_IDX_OFFSET).cast())
  }
  #[doc = "source-name: EndFrameIdx"]
  pub unsafe fn set_end_frame_idx(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::END_FRAME_IDX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineAnimation {
  #[doc = "source-name: StartFrameIdx"]
  pub const START_FRAME_IDX_OFFSET: usize = 0;
  #[doc = "source-name: StartFrameIdx"]
  pub unsafe fn start_frame_idx(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::START_FRAME_IDX_OFFSET).cast())
  }
  #[doc = "source-name: StartFrameIdx"]
  pub unsafe fn set_start_frame_idx(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::START_FRAME_IDX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineAnimation {
  #[doc = "source-name: _keyGroups"]
  pub const _KEY_GROUPS_OFFSET: usize = 8;
  #[doc = "source-name: _keyGroups"]
  pub unsafe fn _key_groups(&self) -> [crate::native::component::gui::AtkTimelineKeyGroup; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_KEY_GROUPS_OFFSET).cast())
  }
  #[doc = "source-name: _keyGroups"]
  pub unsafe fn set__key_groups(&mut self, value: [crate::native::component::gui::AtkTimelineKeyGroup; 8]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_KEY_GROUPS_OFFSET).cast(), value);
  }
}
