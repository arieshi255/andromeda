// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentScreenLog {
  pub __storage: [u8; 1024]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentScreenLog {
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
impl AgentScreenLog {
  #[doc = "source-name: BalloonCounter"]
  pub const BALLOON_COUNTER_OFFSET: usize = 892;
  #[doc = "source-name: BalloonCounter"]
  pub unsafe fn balloon_counter(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BALLOON_COUNTER_OFFSET).cast())
  }
  #[doc = "source-name: BalloonCounter"]
  pub unsafe fn set_balloon_counter(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BALLOON_COUNTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentScreenLog {
  #[doc = "source-name: BalloonQueue"]
  pub const BALLOON_QUEUE_OFFSET: usize = 848;
  #[doc = "source-name: BalloonQueue"]
  pub unsafe fn balloon_queue(
    &self
  ) -> crate::native::std::StdDeque__ffxivclientstructs_ffxiv_client_ui_agent_ballooninfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BALLOON_QUEUE_OFFSET).cast())
  }
  #[doc = "source-name: BalloonQueue"]
  pub unsafe fn set_balloon_queue(
    &mut self,
    value: crate::native::std::StdDeque__ffxivclientstructs_ffxiv_client_ui_agent_ballooninfo
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BALLOON_QUEUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentScreenLog {
  #[doc = "source-name: BalloonsHaveUpdate"]
  pub const BALLOONS_HAVE_UPDATE_OFFSET: usize = 888;
  #[doc = "source-name: BalloonsHaveUpdate"]
  pub unsafe fn balloons_have_update(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BALLOONS_HAVE_UPDATE_OFFSET).cast())
  }
  #[doc = "source-name: BalloonsHaveUpdate"]
  pub unsafe fn set_balloons_have_update(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BALLOONS_HAVE_UPDATE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentScreenLog {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_screen_log_members::AgentScreenLogVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_screen_log_members::AgentScreenLogVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentScreenLog {
  #[doc = "source-name: _balloonSlots"]
  pub const _BALLOON_SLOTS_OFFSET: usize = 912;
  #[doc = "source-name: _balloonSlots"]
  pub unsafe fn _balloon_slots(&self) -> [crate::native::client::ui::agent::BalloonSlot; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_BALLOON_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: _balloonSlots"]
  pub unsafe fn set__balloon_slots(&mut self, value: [crate::native::client::ui::agent::BalloonSlot; 10]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_BALLOON_SLOTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentScreenLog {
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
impl AgentScreenLog {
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
impl AgentScreenLog {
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
impl AgentScreenLog {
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
impl AgentScreenLog {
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
#[repr(C, align(8))]
pub struct BalloonInfo {
  pub __storage: [u8; 240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonInfo {
  #[doc = "source-name: BalloonId"]
  pub const BALLOON_ID_OFFSET: usize = 228;
  #[doc = "source-name: BalloonId"]
  pub unsafe fn balloon_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BALLOON_ID_OFFSET).cast())
  }
  #[doc = "source-name: BalloonId"]
  pub unsafe fn set_balloon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BALLOON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonInfo {
  #[doc = "source-name: CameraDistance"]
  pub const CAMERA_DISTANCE_OFFSET: usize = 224;
  #[doc = "source-name: CameraDistance"]
  pub unsafe fn camera_distance(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAMERA_DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: CameraDistance"]
  pub unsafe fn set_camera_distance(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAMERA_DISTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonInfo {
  #[doc = "source-name: Character"]
  pub const CHARACTER_OFFSET: usize = 216;
  #[doc = "source-name: Character"]
  pub unsafe fn character(&self) -> *mut crate::native::client::game::character::Character {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_OFFSET).cast())
  }
  #[doc = "source-name: Character"]
  pub unsafe fn set_character(&mut self, value: *mut crate::native::client::game::character::Character) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHARACTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonInfo {
  #[doc = "source-name: FormattedText"]
  pub const FORMATTED_TEXT_OFFSET: usize = 0;
  #[doc = "source-name: FormattedText"]
  pub unsafe fn formatted_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FORMATTED_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: FormattedText"]
  pub unsafe fn set_formatted_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FORMATTED_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonInfo {
  #[doc = "source-name: ObjectId"]
  pub const OBJECT_ID_OFFSET: usize = 208;
  #[doc = "source-name: ObjectId"]
  pub unsafe fn object_id(&self) -> crate::native::client::game::object::GameObjectId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ObjectId"]
  pub unsafe fn set_object_id(&mut self, value: crate::native::client::game::object::GameObjectId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonInfo {
  #[doc = "source-name: OriginalText"]
  pub const ORIGINAL_TEXT_OFFSET: usize = 104;
  #[doc = "source-name: OriginalText"]
  pub unsafe fn original_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORIGINAL_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: OriginalText"]
  pub unsafe fn set_original_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ORIGINAL_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonInfo {
  #[doc = "source-name: ParentBone"]
  pub const PARENT_BONE_OFFSET: usize = 232;
  #[doc = "source-name: ParentBone"]
  pub unsafe fn parent_bone(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARENT_BONE_OFFSET).cast())
  }
  #[doc = "source-name: ParentBone"]
  pub unsafe fn set_parent_bone(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PARENT_BONE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonInfo {
  #[doc = "source-name: Slot"]
  pub const SLOT_OFFSET: usize = 233;
  #[doc = "source-name: Slot"]
  pub unsafe fn slot(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SLOT_OFFSET).cast())
  }
  #[doc = "source-name: Slot"]
  pub unsafe fn set_slot(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SLOT_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct BalloonSlot {
  #[doc = "source-name: Id"]
  pub id: i32,
  #[doc = "source-name: Available"]
  pub available: u8,
  pub __tail: [u8; 3]
}
