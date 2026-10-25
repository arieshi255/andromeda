// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SocialListMemberNumberArray {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListMemberNumberArray {
  #[doc = "source-name: ClientLanguage"]
  pub const CLIENT_LANGUAGE_OFFSET: usize = 24;
  #[doc = "source-name: ClientLanguage"]
  pub unsafe fn client_language(
    &self
  ) -> crate::native::client::ui::arrays::common::social_list_member_number_array_members::SocialMemberLanguage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLIENT_LANGUAGE_OFFSET).cast())
  }
  #[doc = "source-name: ClientLanguage"]
  pub unsafe fn set_client_language(
    &mut self,
    value: crate::native::client::ui::arrays::common::social_list_member_number_array_members::SocialMemberLanguage
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLIENT_LANGUAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListMemberNumberArray {
  #[doc = "source-name: GrandCompanyIconId"]
  pub const GRAND_COMPANY_ICON_ID_OFFSET: usize = 12;
  #[doc = "source-name: GrandCompanyIconId"]
  pub unsafe fn grand_company_icon_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRAND_COMPANY_ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: GrandCompanyIconId"]
  pub unsafe fn set_grand_company_icon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GRAND_COMPANY_ICON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListMemberNumberArray {
  #[doc = "source-name: JobIconId"]
  pub const JOB_ICON_ID_OFFSET: usize = 8;
  #[doc = "source-name: JobIconId"]
  pub unsafe fn job_icon_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: JobIconId"]
  pub unsafe fn set_job_icon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_ICON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListMemberNumberArray {
  #[doc = "source-name: Level"]
  pub const LEVEL_OFFSET: usize = 4;
  #[doc = "source-name: Level"]
  pub unsafe fn level(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: Level"]
  pub unsafe fn set_level(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListMemberNumberArray {
  #[doc = "source-name: SelectedLanguages"]
  pub const SELECTED_LANGUAGES_OFFSET: usize = 20;
  #[doc = "source-name: SelectedLanguages"]
  pub unsafe fn selected_languages(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_LANGUAGES_OFFSET).cast())
  }
  #[doc = "source-name: SelectedLanguages"]
  pub unsafe fn set_selected_languages(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_LANGUAGES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListMemberNumberArray {
  #[doc = "source-name: StatusIconId"]
  pub const STATUS_ICON_ID_OFFSET: usize = 0;
  #[doc = "source-name: StatusIconId"]
  pub unsafe fn status_icon_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATUS_ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: StatusIconId"]
  pub unsafe fn set_status_icon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STATUS_ICON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListMemberNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 12] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 12]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
