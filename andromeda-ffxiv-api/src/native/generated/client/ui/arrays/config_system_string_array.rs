// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ConfigSystemStringArray {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigSystemStringArray {
  #[doc = "source-name: FPSText"]
  pub const FPS_TEXT_OFFSET: usize = 0;
  #[doc = "source-name: FPSText"]
  pub unsafe fn fps_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FPS_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: FPSText"]
  pub unsafe fn set_fps_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FPS_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigSystemStringArray {
  #[doc = "source-name: ImmersiveGamepackWarningLabel"]
  pub const IMMERSIVE_GAMEPACK_WARNING_LABEL_OFFSET: usize = 8;
  #[doc = "source-name: ImmersiveGamepackWarningLabel"]
  pub unsafe fn immersive_gamepack_warning_label(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IMMERSIVE_GAMEPACK_WARNING_LABEL_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ImmersiveGamepackWarningLabel"]
  pub unsafe fn set_immersive_gamepack_warning_label(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IMMERSIVE_GAMEPACK_WARNING_LABEL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigSystemStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 2]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
