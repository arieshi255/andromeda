// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentContext {
  pub __storage: [u8; 6208]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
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
impl AgentContext {
  #[doc = "source-name: ContextMenuBlockFunctionsFlags"]
  pub const CONTEXT_MENU_BLOCK_FUNCTIONS_FLAGS_OFFSET: usize = 6200;
  #[doc = "source-name: ContextMenuBlockFunctionsFlags"]
  pub unsafe fn context_menu_block_functions_flags(
    &self
  ) -> crate::native::client::ui::agent::agent_context_members::BlockFunctionsFlag {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTEXT_MENU_BLOCK_FUNCTIONS_FLAGS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContextMenuBlockFunctionsFlags"]
  pub unsafe fn set_context_menu_block_functions_flags(
    &mut self,
    value: crate::native::client::ui::agent::agent_context_members::BlockFunctionsFlag
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_MENU_BLOCK_FUNCTIONS_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: ContextMenuDepthLayer"]
  pub const CONTEXT_MENU_DEPTH_LAYER_OFFSET: usize = 3576;
  #[doc = "source-name: ContextMenuDepthLayer"]
  pub unsafe fn context_menu_depth_layer(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTEXT_MENU_DEPTH_LAYER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContextMenuDepthLayer"]
  pub unsafe fn set_context_menu_depth_layer(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_MENU_DEPTH_LAYER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: ContextMenuIndex"]
  pub const CONTEXT_MENU_INDEX_OFFSET: usize = 6201;
  #[doc = "source-name: ContextMenuIndex"]
  pub unsafe fn context_menu_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_MENU_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ContextMenuIndex"]
  pub unsafe fn set_context_menu_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_MENU_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: ContextMenuTarget"]
  pub const CONTEXT_MENU_TARGET_OFFSET: usize = 3584;
  #[doc = "source-name: ContextMenuTarget"]
  pub unsafe fn context_menu_target(
    &self
  ) -> crate::native::client::ui::info::info_proxy_common_list_members::CharacterData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_MENU_TARGET_OFFSET).cast())
  }
  #[doc = "source-name: ContextMenuTarget"]
  pub unsafe fn set_context_menu_target(
    &mut self,
    value: crate::native::client::ui::info::info_proxy_common_list_members::CharacterData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_MENU_TARGET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: ContextMenuTitle"]
  pub const CONTEXT_MENU_TITLE_OFFSET: usize = 3456;
  #[doc = "source-name: ContextMenuTitle"]
  pub unsafe fn context_menu_title(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_MENU_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: ContextMenuTitle"]
  pub unsafe fn set_context_menu_title(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_MENU_TITLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: CurrentContextMenu"]
  pub const CURRENT_CONTEXT_MENU_OFFSET: usize = 3448;
  #[doc = "source-name: CurrentContextMenu"]
  pub unsafe fn current_context_menu(&self) -> *mut crate::native::client::ui::agent::ContextMenu {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_CONTEXT_MENU_OFFSET).cast())
  }
  #[doc = "source-name: CurrentContextMenu"]
  pub unsafe fn set_current_context_menu(&mut self, value: *mut crate::native::client::ui::agent::ContextMenu) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_CONTEXT_MENU_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: CurrentContextMenuTarget"]
  pub const CURRENT_CONTEXT_MENU_TARGET_OFFSET: usize = 3696;
  #[doc = "source-name: CurrentContextMenuTarget"]
  pub unsafe fn current_context_menu_target(
    &self
  ) -> *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_CONTEXT_MENU_TARGET_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentContextMenuTarget"]
  pub unsafe fn set_current_context_menu_target(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_CONTEXT_MENU_TARGET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: HouseId"]
  pub const HOUSE_ID_OFFSET: usize = 4088;
  #[doc = "source-name: HouseId"]
  pub unsafe fn house_id(&self) -> crate::native::client::game::HouseId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOUSE_ID_OFFSET).cast())
  }
  #[doc = "source-name: HouseId"]
  pub unsafe fn set_house_id(&mut self, value: crate::native::client::game::HouseId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HOUSE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: MainContextMenu"]
  pub const MAIN_CONTEXT_MENU_OFFSET: usize = 40;
  #[doc = "source-name: MainContextMenu"]
  pub unsafe fn main_context_menu(&self) -> crate::native::client::ui::agent::ContextMenu {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAIN_CONTEXT_MENU_OFFSET).cast())
  }
  #[doc = "source-name: MainContextMenu"]
  pub unsafe fn set_main_context_menu(&mut self, value: crate::native::client::ui::agent::ContextMenu) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAIN_CONTEXT_MENU_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: OpenAtPosition"]
  pub const OPEN_AT_POSITION_OFFSET: usize = 6202;
  #[doc = "source-name: OpenAtPosition"]
  pub unsafe fn open_at_position(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OPEN_AT_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: OpenAtPosition"]
  pub unsafe fn set_open_at_position(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OPEN_AT_POSITION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: OwnerAddon"]
  pub const OWNER_ADDON_OFFSET: usize = 3568;
  #[doc = "source-name: OwnerAddon"]
  pub unsafe fn owner_addon(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_ADDON_OFFSET).cast())
  }
  #[doc = "source-name: OwnerAddon"]
  pub unsafe fn set_owner_addon(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OWNER_ADDON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: Position"]
  pub const POSITION_OFFSET: usize = 3560;
  #[doc = "source-name: Position"]
  pub unsafe fn position(&self) -> crate::native::interop::framework::Point {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POSITION_OFFSET).cast())
  }
  #[doc = "source-name: Position"]
  pub unsafe fn set_position(&mut self, value: crate::native::interop::framework::Point) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POSITION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: SubContextMenu"]
  pub const SUB_CONTEXT_MENU_OFFSET: usize = 1744;
  #[doc = "source-name: SubContextMenu"]
  pub unsafe fn sub_context_menu(&self) -> crate::native::client::ui::agent::ContextMenu {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUB_CONTEXT_MENU_OFFSET).cast())
  }
  #[doc = "source-name: SubContextMenu"]
  pub unsafe fn set_sub_context_menu(&mut self, value: crate::native::client::ui::agent::ContextMenu) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SUB_CONTEXT_MENU_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: TargetAccountId"]
  pub const TARGET_ACCOUNT_ID_OFFSET: usize = 4024;
  #[doc = "source-name: TargetAccountId"]
  pub unsafe fn target_account_id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_ACCOUNT_ID_OFFSET).cast())
  }
  #[doc = "source-name: TargetAccountId"]
  pub unsafe fn set_target_account_id(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_ACCOUNT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: TargetContentId"]
  pub const TARGET_CONTENT_ID_OFFSET: usize = 4032;
  #[doc = "source-name: TargetContentId"]
  pub unsafe fn target_content_id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_CONTENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: TargetContentId"]
  pub unsafe fn set_target_content_id(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_CONTENT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: TargetHomeWorldId"]
  pub const TARGET_HOME_WORLD_ID_OFFSET: usize = 4072;
  #[doc = "source-name: TargetHomeWorldId"]
  pub unsafe fn target_home_world_id(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_HOME_WORLD_ID_OFFSET).cast())
  }
  #[doc = "source-name: TargetHomeWorldId"]
  pub unsafe fn set_target_home_world_id(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_HOME_WORLD_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: TargetMountSeats"]
  pub const TARGET_MOUNT_SEATS_OFFSET: usize = 4084;
  #[doc = "source-name: TargetMountSeats"]
  pub unsafe fn target_mount_seats(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_MOUNT_SEATS_OFFSET).cast())
  }
  #[doc = "source-name: TargetMountSeats"]
  pub unsafe fn set_target_mount_seats(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_MOUNT_SEATS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: TargetName"]
  pub const TARGET_NAME_OFFSET: usize = 3808;
  #[doc = "source-name: TargetName"]
  pub unsafe fn target_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_NAME_OFFSET).cast())
  }
  #[doc = "source-name: TargetName"]
  pub unsafe fn set_target_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TARGET_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: TargetObjectId"]
  pub const TARGET_OBJECT_ID_OFFSET: usize = 4056;
  #[doc = "source-name: TargetObjectId"]
  pub unsafe fn target_object_id(&self) -> crate::native::client::game::object::GameObjectId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_OBJECT_ID_OFFSET).cast())
  }
  #[doc = "source-name: TargetObjectId"]
  pub unsafe fn set_target_object_id(&mut self, value: crate::native::client::game::object::GameObjectId) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_OBJECT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: TargetSex"]
  pub const TARGET_SEX_OFFSET: usize = 4080;
  #[doc = "source-name: TargetSex"]
  pub unsafe fn target_sex(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_SEX_OFFSET).cast())
  }
  #[doc = "source-name: TargetSex"]
  pub unsafe fn set_target_sex(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TARGET_SEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: UnkE78"]
  pub const UNK_E78_OFFSET: usize = 3704;
  #[doc = "source-name: UnkE78"]
  pub unsafe fn unk_e78(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_E78_OFFSET).cast())
  }
  #[doc = "source-name: UnkE78"]
  pub unsafe fn set_unk_e78(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_E78_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: UnkFB0"]
  pub const UNK_FB0_OFFSET: usize = 4016;
  #[doc = "source-name: UnkFB0"]
  pub unsafe fn unk_fb0(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_FB0_OFFSET).cast())
  }
  #[doc = "source-name: UnkFB0"]
  pub unsafe fn set_unk_fb0(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_FB0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: UpdateChecker"]
  pub const UPDATE_CHECKER_OFFSET: usize = 6184;
  #[doc = "source-name: UpdateChecker"]
  pub unsafe fn update_checker(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_CHECKER_OFFSET).cast())
  }
  #[doc = "source-name: UpdateChecker"]
  pub unsafe fn set_update_checker(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UPDATE_CHECKER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: UpdateCheckerParam"]
  pub const UPDATE_CHECKER_PARAM_OFFSET: usize = 6192;
  #[doc = "source-name: UpdateCheckerParam"]
  pub unsafe fn update_checker_param(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_CHECKER_PARAM_OFFSET).cast())
  }
  #[doc = "source-name: UpdateCheckerParam"]
  pub unsafe fn set_update_checker_param(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::UPDATE_CHECKER_PARAM_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_context_members::AgentContextVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_context_members::AgentContextVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: YesNoAddon"]
  pub const YES_NO_ADDON_OFFSET: usize = 3572;
  #[doc = "source-name: YesNoAddon"]
  pub unsafe fn yes_no_addon(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::YES_NO_ADDON_OFFSET).cast())
  }
  #[doc = "source-name: YesNoAddon"]
  pub unsafe fn set_yes_no_addon(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::YES_NO_ADDON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: YesNoEventId"]
  pub const YES_NO_EVENT_ID_OFFSET: usize = 4076;
  #[doc = "source-name: YesNoEventId"]
  pub unsafe fn yes_no_event_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::YES_NO_EVENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: YesNoEventId"]
  pub unsafe fn set_yes_no_event_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::YES_NO_EVENT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: YesNoHouseId"]
  pub const YES_NO_HOUSE_ID_OFFSET: usize = 4096;
  #[doc = "source-name: YesNoHouseId"]
  pub unsafe fn yes_no_house_id(&self) -> crate::native::client::game::HouseId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::YES_NO_HOUSE_ID_OFFSET).cast())
  }
  #[doc = "source-name: YesNoHouseId"]
  pub unsafe fn set_yes_no_house_id(&mut self, value: crate::native::client::game::HouseId) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::YES_NO_HOUSE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: YesNoTargetAccountId"]
  pub const YES_NO_TARGET_ACCOUNT_ID_OFFSET: usize = 4040;
  #[doc = "source-name: YesNoTargetAccountId"]
  pub unsafe fn yes_no_target_account_id(&self) -> u64 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::YES_NO_TARGET_ACCOUNT_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: YesNoTargetAccountId"]
  pub unsafe fn set_yes_no_target_account_id(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::YES_NO_TARGET_ACCOUNT_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: YesNoTargetContentId"]
  pub const YES_NO_TARGET_CONTENT_ID_OFFSET: usize = 4048;
  #[doc = "source-name: YesNoTargetContentId"]
  pub unsafe fn yes_no_target_content_id(&self) -> u64 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::YES_NO_TARGET_CONTENT_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: YesNoTargetContentId"]
  pub unsafe fn set_yes_no_target_content_id(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::YES_NO_TARGET_CONTENT_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: YesNoTargetHomeWorldId"]
  pub const YES_NO_TARGET_HOME_WORLD_ID_OFFSET: usize = 4074;
  #[doc = "source-name: YesNoTargetHomeWorldId"]
  pub unsafe fn yes_no_target_home_world_id(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::YES_NO_TARGET_HOME_WORLD_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: YesNoTargetHomeWorldId"]
  pub unsafe fn set_yes_no_target_home_world_id(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::YES_NO_TARGET_HOME_WORLD_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: YesNoTargetName"]
  pub const YES_NO_TARGET_NAME_OFFSET: usize = 3912;
  #[doc = "source-name: YesNoTargetName"]
  pub unsafe fn yes_no_target_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::YES_NO_TARGET_NAME_OFFSET).cast())
  }
  #[doc = "source-name: YesNoTargetName"]
  pub unsafe fn set_yes_no_target_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::YES_NO_TARGET_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: YesNoTargetObjectId"]
  pub const YES_NO_TARGET_OBJECT_ID_OFFSET: usize = 4064;
  #[doc = "source-name: YesNoTargetObjectId"]
  pub unsafe fn yes_no_target_object_id(&self) -> crate::native::client::game::object::GameObjectId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::YES_NO_TARGET_OBJECT_ID_OFFSET).cast())
  }
  #[doc = "source-name: YesNoTargetObjectId"]
  pub unsafe fn set_yes_no_target_object_id(&mut self, value: crate::native::client::game::object::GameObjectId) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::YES_NO_TARGET_OBJECT_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: _contextMenus"]
  pub const _CONTEXT_MENUS_OFFSET: usize = 40;
  #[doc = "source-name: _contextMenus"]
  pub unsafe fn _context_menus(&self) -> [crate::native::client::ui::agent::ContextMenu; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CONTEXT_MENUS_OFFSET).cast())
  }
  #[doc = "source-name: _contextMenus"]
  pub unsafe fn set__context_menus(&mut self, value: [crate::native::client::ui::agent::ContextMenu; 2]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CONTEXT_MENUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
  #[doc = "source-name: _entryTexts"]
  pub const _ENTRY_TEXTS_OFFSET: usize = 4104;
  #[doc = "source-name: _entryTexts"]
  pub unsafe fn _entry_texts(&self) -> [crate::native::client::system::string::Utf8String; 20] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENTRY_TEXTS_OFFSET).cast())
  }
  #[doc = "source-name: _entryTexts"]
  pub unsafe fn set__entry_texts(&mut self, value: [crate::native::client::system::string::Utf8String; 20]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ENTRY_TEXTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContext {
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
impl AgentContext {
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
impl AgentContext {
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
impl AgentContext {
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
impl AgentContext {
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
pub struct ContextMenu {
  #[doc = "source-name: CurrentEventIndex"]
  pub current_event_index: i16,
  #[doc = "source-name: CurrentEventId"]
  pub current_event_id: u8,
  pub __pad_0: [u8; 5],
  #[doc = "source-name: _eventParams"]
  pub _event_params: [crate::native::component::gui::AtkValue; 34],
  pub __pad_1: [u8; 544],
  #[doc = "source-name: _eventIds"]
  pub _event_ids: [u8; 34],
  pub __pad_2: [u8; 6],
  #[doc = "source-name: _eventHandlers"]
  pub _event_handlers:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkmoduleinterface_atkeventinterface; 34],
  #[doc = "source-name: _eventHandlerParams"]
  pub _event_handler_params: [i64; 34],
  #[doc = "source-name: ContextItemDisabledMask"]
  pub context_item_disabled_mask: u32,
  #[doc = "source-name: ContextSubMenuMask"]
  pub context_sub_menu_mask: u32,
  #[doc = "source-name: ContextTitleString"]
  pub context_title_string: *const core::ffi::c_char,
  #[doc = "source-name: SelectedContextItemIndex"]
  pub selected_context_item_index: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContext {
  /// source-name: AddContextMenuItem2
  /// Generated native callable for AddContextMenuItem2.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_context_menu_item2_db72c1a61e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    event_id: i32,
    addon_text_id: u32,
    disabled: u8,
    submenu: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_db72c1a61e82>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, u32, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, event_id, addon_text_id, disabled, submenu) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContext {
  /// source-name: AddMenuItem2
  /// Generated native callable for AddMenuItem2.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_menu_item2_91c1ee2796<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon_text_id: u32,
    handler: *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface,
    handler_param: i64,
    disabled: u8,
    submenu: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_91c1ee279630>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface,
        i64,
        u8,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          addon_text_id,
          handler,
          handler_param,
          disabled,
          submenu
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContext {
  /// source-name: ClearMenu
  /// Generated native callable for ClearMenu.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_menu_0bd609a3a4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0bd609a3a41e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContext {
  /// source-name: OpenContextMenu
  /// Generated native callable for OpenContextMenu.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_context_menu_331f1f661b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    bind_to_owner: u8,
    close_existing: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_331f1f661b24>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, bind_to_owner, close_existing) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContext {
  /// source-name: OpenContextMenuForAddon
  /// Generated native callable for OpenContextMenuForAddon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_context_menu_for_addon_266edac246<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    owner_addon_id: u32,
    bind_to_owner: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_266edac2461e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, owner_addon_id, bind_to_owner) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContext {
  /// source-name: OpenSubMenu
  /// Generated native callable for OpenSubMenu.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_sub_menu_82b3fac3e2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_82b3fac3e2f5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}