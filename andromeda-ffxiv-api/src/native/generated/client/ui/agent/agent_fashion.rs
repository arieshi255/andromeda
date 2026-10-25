// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentFashion {
  pub __storage: [u8; 2528]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: AgentInterface"]
  pub const AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn agent_interface(&self) -> crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn set_agent_interface(&mut self, value: crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: Callback"]
  pub const CALLBACK_OFFSET: usize = 2520;
  #[doc = "source-name: Callback"]
  pub unsafe fn callback(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_OFFSET).cast())
  }
  #[doc = "source-name: Callback"]
  pub unsafe fn set_callback(&mut self, value: isize) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CALLBACK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: CharaView"]
  pub const CHARA_VIEW_OFFSET: usize = 1704;
  #[doc = "source-name: CharaView"]
  pub unsafe fn chara_view(&self) -> crate::native::client::ui::agent::agent_fashion_members::FashionCharaView {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARA_VIEW_OFFSET).cast())
  }
  #[doc = "source-name: CharaView"]
  pub unsafe fn set_chara_view(
    &mut self,
    value: crate::native::client::ui::agent::agent_fashion_members::FashionCharaView
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHARA_VIEW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: FashionCheckData"]
  pub const FASHION_CHECK_DATA_OFFSET: usize = 100;
  #[doc = "source-name: FashionCheckData"]
  pub unsafe fn fashion_check_data(
    &self
  ) -> crate::native::client::ui::agent::agent_fashion_members::FashionCheckDataStruct {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FASHION_CHECK_DATA_OFFSET).cast())
  }
  #[doc = "source-name: FashionCheckData"]
  pub unsafe fn set_fashion_check_data(
    &mut self,
    value: crate::native::client::ui::agent::agent_fashion_members::FashionCheckDataStruct
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FASHION_CHECK_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: OpenType"]
  pub const OPEN_TYPE_OFFSET: usize = 96;
  #[doc = "source-name: OpenType"]
  pub unsafe fn open_type(&self) -> crate::native::client::ui::agent::AgentFashionOpenType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OPEN_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: OpenType"]
  pub unsafe fn set_open_type(&mut self, value: crate::native::client::ui::agent::AgentFashionOpenType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OPEN_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: ScoreGaugeAddonId"]
  pub const SCORE_GAUGE_ADDON_ID_OFFSET: usize = 92;
  #[doc = "source-name: ScoreGaugeAddonId"]
  pub unsafe fn score_gauge_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCORE_GAUGE_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ScoreGaugeAddonId"]
  pub unsafe fn set_score_gauge_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SCORE_GAUGE_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: WeeklyThemeString"]
  pub const WEEKLY_THEME_STRING_OFFSET: usize = 144;
  #[doc = "source-name: WeeklyThemeString"]
  pub unsafe fn weekly_theme_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEEKLY_THEME_STRING_OFFSET).cast())
  }
  #[doc = "source-name: WeeklyThemeString"]
  pub unsafe fn set_weekly_theme_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WEEKLY_THEME_STRING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: _glassesIds"]
  pub const _GLASSES_IDS_OFFSET: usize = 1700;
  #[doc = "source-name: _glassesIds"]
  pub unsafe fn _glasses_ids(&self) -> [u16; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GLASSES_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _glassesIds"]
  pub unsafe fn set__glasses_ids(&mut self, value: [u16; 2]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_GLASSES_IDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: _itemThemeStrings"]
  pub const _ITEM_THEME_STRINGS_OFFSET: usize = 248;
  #[doc = "source-name: _itemThemeStrings"]
  pub unsafe fn _item_theme_strings(&self) -> [crate::native::client::system::string::Utf8String; 11] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEM_THEME_STRINGS_OFFSET).cast())
  }
  #[doc = "source-name: _itemThemeStrings"]
  pub unsafe fn set__item_theme_strings(&mut self, value: [crate::native::client::system::string::Utf8String; 11]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_ITEM_THEME_STRINGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 1392;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(&self) -> [crate::native::client::ui::agent::agent_fashion_members::ItemData; 11] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(&mut self, value: [crate::native::client::ui::agent::agent_fashion_members::ItemData; 11]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: AgentInterface.AddonId"]
  pub const BASE_AGENT_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentInterface.AddonId"]
  pub unsafe fn base_agent_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub const BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub unsafe fn base_agent_interface_atk_event_interface_ptr(
    &self
  ) -> *const crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub const BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub const BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub unsafe fn base_agent_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashion {
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub const BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub unsafe fn base_agent_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_interface_members::AgentInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AgentFashionOpenType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashionOpenType {
  #[doc = "source-name: HighScore"]
  pub const HIGH_SCORE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashionOpenType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(-1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashionOpenType {
  #[doc = "source-name: Preview"]
  pub const PREVIEW: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashionOpenType {
  #[doc = "source-name: Result"]
  pub const RESULT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFashionOpenType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
