// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct CastBarNumberArray {
  pub __storage: [u8; 28]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarNumberArray {
  #[doc = "source-name: CastIconId"]
  pub const CAST_ICON_ID_OFFSET: usize = 0;
  #[doc = "source-name: CastIconId"]
  pub unsafe fn cast_icon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: CastIconId"]
  pub unsafe fn set_cast_icon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAST_ICON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarNumberArray {
  #[doc = "source-name: CastTime"]
  pub const CAST_TIME_OFFSET: usize = 8;
  #[doc = "source-name: CastTime"]
  pub unsafe fn cast_time(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_TIME_OFFSET).cast())
  }
  #[doc = "source-name: CastTime"]
  pub unsafe fn set_cast_time(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAST_TIME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarNumberArray {
  #[doc = "source-name: CompletionPercentage"]
  pub const COMPLETION_PERCENTAGE_OFFSET: usize = 16;
  #[doc = "source-name: CompletionPercentage"]
  pub unsafe fn completion_percentage(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPLETION_PERCENTAGE_OFFSET).cast())
  }
  #[doc = "source-name: CompletionPercentage"]
  pub unsafe fn set_completion_percentage(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COMPLETION_PERCENTAGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarNumberArray {
  #[doc = "source-name: Interupted"]
  pub const INTERUPTED_OFFSET: usize = 20;
  #[doc = "source-name: Interupted"]
  pub unsafe fn interupted(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INTERUPTED_OFFSET).cast())
  }
  #[doc = "source-name: Interupted"]
  pub unsafe fn set_interupted(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INTERUPTED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarNumberArray {
  #[doc = "source-name: TotalCastTime"]
  pub const TOTAL_CAST_TIME_OFFSET: usize = 12;
  #[doc = "source-name: TotalCastTime"]
  pub unsafe fn total_cast_time(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOTAL_CAST_TIME_OFFSET).cast())
  }
  #[doc = "source-name: TotalCastTime"]
  pub unsafe fn set_total_cast_time(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TOTAL_CAST_TIME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 6]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
