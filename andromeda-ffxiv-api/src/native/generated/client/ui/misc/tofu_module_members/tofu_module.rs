// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TofuModuleData {
  pub __storage: [u8; 176]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuModuleData {
  #[doc = "source-name: TofuModule"]
  pub const TOFU_MODULE_OFFSET: usize = 168;
  #[doc = "source-name: TofuModule"]
  pub unsafe fn tofu_module(&self) -> *mut crate::native::client::ui::misc::TofuModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOFU_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: TofuModule"]
  pub unsafe fn set_tofu_module(&mut self, value: *mut crate::native::client::ui::misc::TofuModule) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TOFU_MODULE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuModuleData {
  #[doc = "source-name: UnkA0"]
  pub const UNK_A0_OFFSET: usize = 160;
  #[doc = "source-name: UnkA0"]
  pub unsafe fn unk_a0(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_A0_OFFSET).cast())
  }
  #[doc = "source-name: UnkA0"]
  pub unsafe fn set_unk_a0(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuModuleData {
  #[doc = "source-name: UnkA2"]
  pub const UNK_A2_OFFSET: usize = 162;
  #[doc = "source-name: UnkA2"]
  pub unsafe fn unk_a2(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_A2_OFFSET).cast())
  }
  #[doc = "source-name: UnkA2"]
  pub unsafe fn set_unk_a2(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_A2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuModuleData {
  #[doc = "source-name: _tofuData"]
  pub const _TOFU_DATA_OFFSET: usize = 0;
  #[doc = "source-name: _tofuData"]
  pub unsafe fn _tofu_data(&self) -> [crate::native::client::ui::misc::TofuData; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TOFU_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _tofuData"]
  pub unsafe fn set__tofu_data(&mut self, value: [crate::native::client::ui::misc::TofuData; 4]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_TOFU_DATA_OFFSET).cast(), value);
  }
}
