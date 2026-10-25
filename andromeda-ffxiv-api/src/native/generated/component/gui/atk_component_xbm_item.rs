// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentXBMItem {
  pub __storage: [u8; 552]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: AtkComponentBase"]
  pub const ATK_COMPONENT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase"]
  pub unsafe fn atk_component_base(&self) -> crate::native::component::gui::AtkComponentBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_COMPONENT_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AtkComponentBase"]
  pub unsafe fn set_atk_component_base(&mut self, value: crate::native::component::gui::AtkComponentBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_COMPONENT_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: DescriptionText"]
  pub const DESCRIPTION_TEXT_OFFSET: usize = 432;
  #[doc = "source-name: DescriptionText"]
  pub unsafe fn description_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DESCRIPTION_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: DescriptionText"]
  pub unsafe fn set_description_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DESCRIPTION_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: DescriptionTextNode"]
  pub const DESCRIPTION_TEXT_NODE_OFFSET: usize = 216;
  #[doc = "source-name: DescriptionTextNode"]
  pub unsafe fn description_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DESCRIPTION_TEXT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: DescriptionTextNode"]
  pub unsafe fn set_description_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DESCRIPTION_TEXT_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: IconComponent"]
  pub const ICON_COMPONENT_OFFSET: usize = 192;
  #[doc = "source-name: IconComponent"]
  pub unsafe fn icon_component(&self) -> *mut crate::native::component::gui::AtkComponentIcon {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_COMPONENT_OFFSET).cast())
  }
  #[doc = "source-name: IconComponent"]
  pub unsafe fn set_icon_component(&mut self, value: *mut crate::native::component::gui::AtkComponentIcon) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ICON_COMPONENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: IsItemLoaded"]
  pub const IS_ITEM_LOADED_OFFSET: usize = 544;
  #[doc = "source-name: IsItemLoaded"]
  pub unsafe fn is_item_loaded(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_ITEM_LOADED_OFFSET).cast())
  }
  #[doc = "source-name: IsItemLoaded"]
  pub unsafe fn set_is_item_loaded(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_ITEM_LOADED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: NameText"]
  pub const NAME_TEXT_OFFSET: usize = 224;
  #[doc = "source-name: NameText"]
  pub unsafe fn name_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: NameText"]
  pub unsafe fn set_name_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NAME_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: NameTextNode"]
  pub const NAME_TEXT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: NameTextNode"]
  pub unsafe fn name_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_TEXT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: NameTextNode"]
  pub unsafe fn set_name_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NAME_TEXT_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: OriginalDescriptionHeight"]
  pub const ORIGINAL_DESCRIPTION_HEIGHT_OFFSET: usize = 540;
  #[doc = "source-name: OriginalDescriptionHeight"]
  pub unsafe fn original_description_height(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ORIGINAL_DESCRIPTION_HEIGHT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: OriginalDescriptionHeight"]
  pub unsafe fn set_original_description_height(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ORIGINAL_DESCRIPTION_HEIGHT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: ResizeDescriptionToText"]
  pub const RESIZE_DESCRIPTION_TO_TEXT_OFFSET: usize = 543;
  #[doc = "source-name: ResizeDescriptionToText"]
  pub unsafe fn resize_description_to_text(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RESIZE_DESCRIPTION_TO_TEXT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ResizeDescriptionToText"]
  pub unsafe fn set_resize_description_to_text(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESIZE_DESCRIPTION_TO_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: ShowPossessionCount"]
  pub const SHOW_POSSESSION_COUNT_OFFSET: usize = 542;
  #[doc = "source-name: ShowPossessionCount"]
  pub unsafe fn show_possession_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOW_POSSESSION_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ShowPossessionCount"]
  pub unsafe fn set_show_possession_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOW_POSSESSION_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: TypeText"]
  pub const TYPE_TEXT_OFFSET: usize = 328;
  #[doc = "source-name: TypeText"]
  pub unsafe fn type_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: TypeText"]
  pub unsafe fn set_type_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: TypeTextNode"]
  pub const TYPE_TEXT_NODE_OFFSET: usize = 208;
  #[doc = "source-name: TypeTextNode"]
  pub unsafe fn type_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE_TEXT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: TypeTextNode"]
  pub unsafe fn set_type_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TYPE_TEXT_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_component_xbm_item_members::AtkComponentXBMItemVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_xbm_item_members::AtkComponentXBMItemVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: XBMItemId"]
  pub const XBM_ITEM_ID_OFFSET: usize = 536;
  #[doc = "source-name: XBMItemId"]
  pub unsafe fn xbm_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::XBM_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: XBMItemId"]
  pub unsafe fn set_xbm_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::XBM_ITEM_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: AtkComponentBase.AtkEventListener"]
  pub const BASE_ATK_COMPONENT_BASE_ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase.AtkEventListener"]
  pub unsafe fn base_atk_component_base_atk_event_listener_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkEventListener {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ATK_EVENT_LISTENER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: AtkComponentBase.AtkResNode"]
  pub const BASE_ATK_COMPONENT_BASE_ATK_RES_NODE_OFFSET: usize = 160;
  #[doc = "source-name: AtkComponentBase.AtkResNode"]
  pub unsafe fn base_atk_component_base_atk_res_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ATK_RES_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: AtkComponentBase.ComponentFlags"]
  pub const BASE_ATK_COMPONENT_BASE_COMPONENT_FLAGS_OFFSET: usize = 152;
  #[doc = "source-name: AtkComponentBase.ComponentFlags"]
  pub unsafe fn base_atk_component_base_component_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_COMPONENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: AtkComponentBase.CursorNavigationInfo"]
  pub const BASE_ATK_COMPONENT_BASE_CURSOR_NAVIGATION_INFO_OFFSET: usize = 180;
  #[doc = "source-name: AtkComponentBase.CursorNavigationInfo"]
  pub unsafe fn base_atk_component_base_cursor_navigation_info_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkCursorNavigationInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_CURSOR_NAVIGATION_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: AtkComponentBase.OwnerNode"]
  pub const BASE_ATK_COMPONENT_BASE_OWNER_NODE_OFFSET: usize = 168;
  #[doc = "source-name: AtkComponentBase.OwnerNode"]
  pub unsafe fn base_atk_component_base_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: AtkComponentBase.SoundEffectId"]
  pub const BASE_ATK_COMPONENT_BASE_SOUND_EFFECT_ID_OFFSET: usize = 176;
  #[doc = "source-name: AtkComponentBase.SoundEffectId"]
  pub unsafe fn base_atk_component_base_sound_effect_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: AtkComponentBase.UldManager"]
  pub const BASE_ATK_COMPONENT_BASE_ULD_MANAGER_OFFSET: usize = 8;
  #[doc = "source-name: AtkComponentBase.UldManager"]
  pub unsafe fn base_atk_component_base_uld_manager_ptr(&self) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMItem {
  #[doc = "source-name: AtkComponentBase.VirtualTable"]
  pub const BASE_ATK_COMPONENT_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase.VirtualTable"]
  pub unsafe fn base_atk_component_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
