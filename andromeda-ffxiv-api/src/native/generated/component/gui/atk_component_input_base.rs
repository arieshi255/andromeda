// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentInputBase {
  pub __storage: [u8; 480]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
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
impl AtkComponentInputBase {
  #[doc = "source-name: AtkTextNode"]
  pub const ATK_TEXT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AtkTextNode"]
  pub unsafe fn atk_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_TEXT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: AtkTextNode"]
  pub unsafe fn set_atk_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_TEXT_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  #[doc = "source-name: Callback"]
  pub const CALLBACK_OFFSET: usize = 440;
  #[doc = "source-name: Callback"]
  pub unsafe fn callback(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_OFFSET).cast())
  }
  #[doc = "source-name: Callback"]
  pub unsafe fn set_callback(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CALLBACK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  #[doc = "source-name: CallbackEventKind"]
  pub const CALLBACK_EVENT_KIND_OFFSET: usize = 448;
  #[doc = "source-name: CallbackEventKind"]
  pub unsafe fn callback_event_kind(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_EVENT_KIND_OFFSET).cast())
  }
  #[doc = "source-name: CallbackEventKind"]
  pub unsafe fn set_callback_event_kind(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CALLBACK_EVENT_KIND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  #[doc = "source-name: CollisionNode"]
  pub const COLLISION_NODE_OFFSET: usize = 216;
  #[doc = "source-name: CollisionNode"]
  pub unsafe fn collision_node(&self) -> *mut crate::native::component::gui::AtkCollisionNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLISION_NODE_OFFSET).cast())
  }
  #[doc = "source-name: CollisionNode"]
  pub unsafe fn set_collision_node(&mut self, value: *mut crate::native::component::gui::AtkCollisionNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLLISION_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  #[doc = "source-name: CursorContainer"]
  pub const CURSOR_CONTAINER_OFFSET: usize = 208;
  #[doc = "source-name: CursorContainer"]
  pub unsafe fn cursor_container(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURSOR_CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: CursorContainer"]
  pub unsafe fn set_cursor_container(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURSOR_CONTAINER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  #[doc = "source-name: CursorPos"]
  pub const CURSOR_POS_OFFSET: usize = 460;
  #[doc = "source-name: CursorPos"]
  pub unsafe fn cursor_pos(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURSOR_POS_OFFSET).cast())
  }
  #[doc = "source-name: CursorPos"]
  pub unsafe fn set_cursor_pos(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURSOR_POS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  #[doc = "source-name: EvaluatedString"]
  pub const EVALUATED_STRING_OFFSET: usize = 224;
  #[doc = "source-name: EvaluatedString"]
  pub unsafe fn evaluated_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVALUATED_STRING_OFFSET).cast())
  }
  #[doc = "source-name: EvaluatedString"]
  pub unsafe fn set_evaluated_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVALUATED_STRING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  #[doc = "source-name: InputDataBase"]
  pub const INPUT_DATA_BASE_OFFSET: usize = 464;
  #[doc = "source-name: InputDataBase"]
  pub unsafe fn input_data_base(&self) -> crate::native::component::gui::AtkUldComponentDataInputBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INPUT_DATA_BASE_OFFSET).cast())
  }
  #[doc = "source-name: InputDataBase"]
  pub unsafe fn set_input_data_base(&mut self, value: crate::native::component::gui::AtkUldComponentDataInputBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INPUT_DATA_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  #[doc = "source-name: IsActive"]
  pub const IS_ACTIVE_OFFSET: usize = 192;
  #[doc = "source-name: IsActive"]
  pub unsafe fn is_active(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_ACTIVE_OFFSET).cast())
  }
  #[doc = "source-name: IsActive"]
  pub unsafe fn set_is_active(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_ACTIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  #[doc = "source-name: OwnerAddon"]
  pub const OWNER_ADDON_OFFSET: usize = 432;
  #[doc = "source-name: OwnerAddon"]
  pub unsafe fn owner_addon(&self) -> *mut crate::native::component::gui::AtkUnitBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_ADDON_OFFSET).cast())
  }
  #[doc = "source-name: OwnerAddon"]
  pub unsafe fn set_owner_addon(&mut self, value: *mut crate::native::component::gui::AtkUnitBase) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OWNER_ADDON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  #[doc = "source-name: RawString"]
  pub const RAW_STRING_OFFSET: usize = 328;
  #[doc = "source-name: RawString"]
  pub unsafe fn raw_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RAW_STRING_OFFSET).cast())
  }
  #[doc = "source-name: RawString"]
  pub unsafe fn set_raw_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RAW_STRING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  #[doc = "source-name: SelectionEnd"]
  pub const SELECTION_END_OFFSET: usize = 456;
  #[doc = "source-name: SelectionEnd"]
  pub unsafe fn selection_end(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTION_END_OFFSET).cast())
  }
  #[doc = "source-name: SelectionEnd"]
  pub unsafe fn set_selection_end(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTION_END_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  #[doc = "source-name: SelectionStart"]
  pub const SELECTION_START_OFFSET: usize = 452;
  #[doc = "source-name: SelectionStart"]
  pub unsafe fn selection_start(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTION_START_OFFSET).cast())
  }
  #[doc = "source-name: SelectionStart"]
  pub unsafe fn set_selection_start(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTION_START_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_component_input_base_members::AtkComponentInputBaseVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_input_base_members::AtkComponentInputBaseVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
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
impl AtkComponentInputBase {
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
impl AtkComponentInputBase {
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
impl AtkComponentInputBase {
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
impl AtkComponentInputBase {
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
impl AtkComponentInputBase {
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
impl AtkComponentInputBase {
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
impl AtkComponentInputBase {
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
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentInputBase {
  pub const CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase),None:global::FFXIVClientStructs.FFXIV.Component.GUI.InputCallbackType,None:global::InteropGenerator.Runtime.CStringPointer,None:global::InteropGenerator.Runtime.CStringPointer,None:int)->global::FFXIVClientStructs.FFXIV.Component.GUI.InputCallbackResult";
  pub const CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct InputCallbackResult(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputCallbackResult {
  #[doc = "source-name: ClearText"]
  pub const CLEAR_TEXT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputCallbackResult {
  #[doc = "source-name: InsertLineBreak"]
  pub const INSERT_LINE_BREAK: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputCallbackResult {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputCallbackResult {
  #[doc = "source-name: Unknown2"]
  pub const UNKNOWN2: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputCallbackResult {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct InputCallbackType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputCallbackType {
  #[doc = "source-name: Enter"]
  pub const ENTER: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputCallbackType {
  #[doc = "source-name: Escape"]
  pub const ESCAPE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputCallbackType {
  #[doc = "source-name: FocusLost"]
  pub const FOCUS_LOST: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputCallbackType {
  #[doc = "source-name: Tab"]
  pub const TAB: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputCallbackType {
  #[doc = "source-name: TextChanged"]
  pub const TEXT_CHANGED: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputCallbackType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
