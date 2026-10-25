// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct UIModuleHelpers {
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModuleHelpers {
  #[doc = "source-name: BannerHelper"]
  pub const BANNER_HELPER_OFFSET: usize = 8;
  #[doc = "source-name: BannerHelper"]
  pub unsafe fn banner_helper(&self) -> *mut crate::native::client::ui::misc::BannerHelper {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BANNER_HELPER_OFFSET).cast())
  }
  #[doc = "source-name: BannerHelper"]
  pub unsafe fn set_banner_helper(&mut self, value: *mut crate::native::client::ui::misc::BannerHelper) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BANNER_HELPER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModuleHelpers {
  #[doc = "source-name: CurrencySettingsHelper"]
  pub const CURRENCY_SETTINGS_HELPER_OFFSET: usize = 0;
  #[doc = "source-name: CurrencySettingsHelper"]
  pub unsafe fn currency_settings_helper(&self) -> *mut crate::native::client::ui::misc::CurrencySettingsHelper {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENCY_SETTINGS_HELPER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrencySettingsHelper"]
  pub unsafe fn set_currency_settings_helper(
    &mut self,
    value: *mut crate::native::client::ui::misc::CurrencySettingsHelper
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENCY_SETTINGS_HELPER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModuleHelpers {
  #[doc = "source-name: MKDInfoHelper"]
  pub const MKD_INFO_HELPER_OFFSET: usize = 32;
  #[doc = "source-name: MKDInfoHelper"]
  pub unsafe fn mkd_info_helper(&self) -> *mut crate::native::client::ui::misc::HelperInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MKD_INFO_HELPER_OFFSET).cast())
  }
  #[doc = "source-name: MKDInfoHelper"]
  pub unsafe fn set_mkd_info_helper(&mut self, value: *mut crate::native::client::ui::misc::HelperInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MKD_INFO_HELPER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModuleHelpers {
  #[doc = "source-name: MKDInfoHelper2"]
  pub const MKD_INFO_HELPER2_OFFSET: usize = 40;
  #[doc = "source-name: MKDInfoHelper2"]
  pub unsafe fn mkd_info_helper2(&self) -> *mut crate::native::client::ui::misc::HelperInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MKD_INFO_HELPER2_OFFSET).cast())
  }
  #[doc = "source-name: MKDInfoHelper2"]
  pub unsafe fn set_mkd_info_helper2(&mut self, value: *mut crate::native::client::ui::misc::HelperInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MKD_INFO_HELPER2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModuleHelpers {
  #[doc = "source-name: ReplaceActionHelper"]
  pub const REPLACE_ACTION_HELPER_OFFSET: usize = 16;
  #[doc = "source-name: ReplaceActionHelper"]
  pub unsafe fn replace_action_helper(&self) -> *mut crate::native::client::ui::misc::HelperInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REPLACE_ACTION_HELPER_OFFSET).cast())
  }
  #[doc = "source-name: ReplaceActionHelper"]
  pub unsafe fn set_replace_action_helper(&mut self, value: *mut crate::native::client::ui::misc::HelperInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REPLACE_ACTION_HELPER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModuleHelpers {
  #[doc = "source-name: ScreenInfoFrontHelper"]
  pub const SCREEN_INFO_FRONT_HELPER_OFFSET: usize = 48;
  #[doc = "source-name: ScreenInfoFrontHelper"]
  pub unsafe fn screen_info_front_helper(&self) -> *mut crate::native::client::ui::misc::HelperInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SCREEN_INFO_FRONT_HELPER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ScreenInfoFrontHelper"]
  pub unsafe fn set_screen_info_front_helper(&mut self, value: *mut crate::native::client::ui::misc::HelperInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SCREEN_INFO_FRONT_HELPER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModuleHelpers {
  #[doc = "source-name: TofuHelper"]
  pub const TOFU_HELPER_OFFSET: usize = 24;
  #[doc = "source-name: TofuHelper"]
  pub unsafe fn tofu_helper(&self) -> *mut crate::native::client::ui::misc::TofuHelper {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOFU_HELPER_OFFSET).cast())
  }
  #[doc = "source-name: TofuHelper"]
  pub unsafe fn set_tofu_helper(&mut self, value: *mut crate::native::client::ui::misc::TofuHelper) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TOFU_HELPER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModuleHelpers {
  #[doc = "source-name: Unk38"]
  pub const UNK38_OFFSET: usize = 56;
  #[doc = "source-name: Unk38"]
  pub unsafe fn unk38(&self) -> *mut crate::native::client::ui::misc::HelperInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK38_OFFSET).cast())
  }
  #[doc = "source-name: Unk38"]
  pub unsafe fn set_unk38(&mut self, value: *mut crate::native::client::ui::misc::HelperInterface) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK38_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModuleHelpers {
  #[doc = "source-name: Unk40"]
  pub const UNK40_OFFSET: usize = 64;
  #[doc = "source-name: Unk40"]
  pub unsafe fn unk40(&self) -> *mut crate::native::client::ui::misc::HelperInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK40_OFFSET).cast())
  }
  #[doc = "source-name: Unk40"]
  pub unsafe fn set_unk40(&mut self, value: *mut crate::native::client::ui::misc::HelperInterface) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK40_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModuleHelpers {
  #[doc = "source-name: Unk48"]
  pub const UNK48_OFFSET: usize = 72;
  #[doc = "source-name: Unk48"]
  pub unsafe fn unk48(&self) -> *mut crate::native::client::ui::misc::HelperInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK48_OFFSET).cast())
  }
  #[doc = "source-name: Unk48"]
  pub unsafe fn set_unk48(&mut self, value: *mut crate::native::client::ui::misc::HelperInterface) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK48_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModuleHelpers {
  #[doc = "source-name: _helpers"]
  pub const _HELPERS_OFFSET: usize = 0;
  #[doc = "source-name: _helpers"]
  pub unsafe fn _helpers(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_misc_helperinterface; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_HELPERS_OFFSET).cast())
  }
  #[doc = "source-name: _helpers"]
  pub unsafe fn set__helpers(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_misc_helperinterface; 10]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_HELPERS_OFFSET).cast(), value);
  }
}
