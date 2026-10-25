// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SocialListMemberStringArray {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListMemberStringArray {
  #[doc = "source-name: Activity"]
  pub const ACTIVITY_OFFSET: usize = 8;
  #[doc = "source-name: Activity"]
  pub unsafe fn activity(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVITY_OFFSET).cast())
  }
  #[doc = "source-name: Activity"]
  pub unsafe fn set_activity(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACTIVITY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListMemberStringArray {
  #[doc = "source-name: FcName"]
  pub const FC_NAME_OFFSET: usize = 16;
  #[doc = "source-name: FcName"]
  pub unsafe fn fc_name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FC_NAME_OFFSET).cast())
  }
  #[doc = "source-name: FcName"]
  pub unsafe fn set_fc_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FC_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListMemberStringArray {
  #[doc = "source-name: GrandCompanyName"]
  pub const GRAND_COMPANY_NAME_OFFSET: usize = 32;
  #[doc = "source-name: GrandCompanyName"]
  pub unsafe fn grand_company_name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRAND_COMPANY_NAME_OFFSET).cast())
  }
  #[doc = "source-name: GrandCompanyName"]
  pub unsafe fn set_grand_company_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GRAND_COMPANY_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListMemberStringArray {
  #[doc = "source-name: PlayerName"]
  pub const PLAYER_NAME_OFFSET: usize = 0;
  #[doc = "source-name: PlayerName"]
  pub unsafe fn player_name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLAYER_NAME_OFFSET).cast())
  }
  #[doc = "source-name: PlayerName"]
  pub unsafe fn set_player_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PLAYER_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListMemberStringArray {
  #[doc = "source-name: Status"]
  pub const STATUS_OFFSET: usize = 24;
  #[doc = "source-name: Status"]
  pub unsafe fn status(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATUS_OFFSET).cast())
  }
  #[doc = "source-name: Status"]
  pub unsafe fn set_status(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATUS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListMemberStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
