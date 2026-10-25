// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentHowTo {
  pub __storage: [u8; 152]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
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
impl AgentHowTo {
  #[doc = "source-name: ChangeEventInterface"]
  pub const CHANGE_EVENT_INTERFACE_OFFSET: usize = 40;
  #[doc = "source-name: ChangeEventInterface"]
  pub unsafe fn change_event_interface(
    &self
  ) -> crate::native::common::configuration::config_base_members::ChangeEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHANGE_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ChangeEventInterface"]
  pub unsafe fn set_change_event_interface(
    &mut self,
    value: crate::native::common::configuration::config_base_members::ChangeEventInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHANGE_EVENT_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
  #[doc = "source-name: HowToRow"]
  pub const HOW_TO_ROW_OFFSET: usize = 136;
  #[doc = "source-name: HowToRow"]
  pub unsafe fn how_to_row(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOW_TO_ROW_OFFSET).cast())
  }
  #[doc = "source-name: HowToRow"]
  pub unsafe fn set_how_to_row(&mut self, value: isize) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HOW_TO_ROW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
  #[doc = "source-name: IsPadMode"]
  pub const IS_PAD_MODE_OFFSET: usize = 73;
  #[doc = "source-name: IsPadMode"]
  pub unsafe fn is_pad_mode(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_PAD_MODE_OFFSET).cast())
  }
  #[doc = "source-name: IsPadMode"]
  pub unsafe fn set_is_pad_mode(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_PAD_MODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
  #[doc = "source-name: Language"]
  pub const LANGUAGE_OFFSET: usize = 128;
  #[doc = "source-name: Language"]
  pub unsafe fn language(&self) -> crate::native::component::excel::excel_module_interface_members::ExcelLanguage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LANGUAGE_OFFSET).cast())
  }
  #[doc = "source-name: Language"]
  pub unsafe fn set_language(
    &mut self,
    value: crate::native::component::excel::excel_module_interface_members::ExcelLanguage
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LANGUAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
  #[doc = "source-name: OpenFocused"]
  pub const OPEN_FOCUSED_OFFSET: usize = 72;
  #[doc = "source-name: OpenFocused"]
  pub unsafe fn open_focused(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OPEN_FOCUSED_OFFSET).cast())
  }
  #[doc = "source-name: OpenFocused"]
  pub unsafe fn set_open_focused(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OPEN_FOCUSED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
  #[doc = "source-name: OpenType"]
  pub const OPEN_TYPE_OFFSET: usize = 68;
  #[doc = "source-name: OpenType"]
  pub unsafe fn open_type(&self) -> crate::native::client::ui::agent::HowToOpenType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OPEN_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: OpenType"]
  pub unsafe fn set_open_type(&mut self, value: crate::native::client::ui::agent::HowToOpenType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OPEN_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
  #[doc = "source-name: Page"]
  pub const PAGE_OFFSET: usize = 120;
  #[doc = "source-name: Page"]
  pub unsafe fn page(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAGE_OFFSET).cast())
  }
  #[doc = "source-name: Page"]
  pub unsafe fn set_page(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
  #[doc = "source-name: PageCount"]
  pub const PAGE_COUNT_OFFSET: usize = 124;
  #[doc = "source-name: PageCount"]
  pub unsafe fn page_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAGE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: PageCount"]
  pub unsafe fn set_page_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PAGE_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
  #[doc = "source-name: RowId"]
  pub const ROW_ID_OFFSET: usize = 64;
  #[doc = "source-name: RowId"]
  pub unsafe fn row_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: RowId"]
  pub unsafe fn set_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROW_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
  #[doc = "source-name: Unk90"]
  pub const UNK90_OFFSET: usize = 144;
  #[doc = "source-name: Unk90"]
  pub unsafe fn unk90(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK90_OFFSET).cast())
  }
  #[doc = "source-name: Unk90"]
  pub unsafe fn set_unk90(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK90_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_how_to_members::AgentHowToVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_how_to_members::AgentHowToVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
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
impl AgentHowTo {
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
impl AgentHowTo {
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
impl AgentHowTo {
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
impl AgentHowTo {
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
impl AgentHowTo {
  #[doc = "source-name: ChangeEventInterface.NextInterface"]
  pub const BASE_CHANGE_EVENT_INTERFACE_NEXT_INTERFACE_OFFSET: usize = 48;
  #[doc = "source-name: ChangeEventInterface.NextInterface"]
  pub unsafe fn base_change_event_interface_next_interface_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::config_base_members::ChangeEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_NEXT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
  #[doc = "source-name: ChangeEventInterface.Owner"]
  pub const BASE_CHANGE_EVENT_INTERFACE_OWNER_OFFSET: usize = 56;
  #[doc = "source-name: ChangeEventInterface.Owner"]
  pub unsafe fn base_change_event_interface_owner_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::ConfigBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_OWNER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHowTo {
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]
  pub const BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 40;
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]  pub unsafe fn base_change_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::common::configuration::config_base_members::change_event_interface_members::ChangeEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct HowToOpenType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HowToOpenType {
  #[doc = "source-name: HowTo"]
  pub const HOW_TO: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HowToOpenType {
  #[doc = "source-name: HowToNotice"]
  pub const HOW_TO_NOTICE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HowToOpenType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentHowTo {
  /// source-name: GetAdjustedHowToIconId
  /// Generated native callable for GetAdjustedHowToIconId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_adjusted_how_to_icon_id_b2840b21c7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    row_ptr: *mut core::ffi::c_void,
    start_town: u8,
    grand_company: u8
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b2840b21c70f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void, u8, u8) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, row_ptr, start_town, grand_company) });
    }
  }
}