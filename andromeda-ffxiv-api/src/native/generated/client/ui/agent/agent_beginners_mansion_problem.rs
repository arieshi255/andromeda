// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentBeginnersMansionProblem {
  pub __storage: [u8; 824]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBeginnersMansionProblem {
  #[doc = "source-name: AddonSelectedCategory"]
  pub const ADDON_SELECTED_CATEGORY_OFFSET: usize = 264;
  #[doc = "source-name: AddonSelectedCategory"]
  pub unsafe fn addon_selected_category(
    &self
  ) -> crate::native::client::ui::agent::agent_beginners_mansion_problem_members::TutorialCategory {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_SELECTED_CATEGORY_OFFSET).cast())
  }
  #[doc = "source-name: AddonSelectedCategory"]
  pub unsafe fn set_addon_selected_category(
    &mut self,
    value: crate::native::client::ui::agent::agent_beginners_mansion_problem_members::TutorialCategory
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADDON_SELECTED_CATEGORY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBeginnersMansionProblem {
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
impl AgentBeginnersMansionProblem {
  #[doc = "source-name: CurrentRoleTutorialCategoryRowId"]
  pub const CURRENT_ROLE_TUTORIAL_CATEGORY_ROW_ID_OFFSET: usize = 252;
  #[doc = "source-name: CurrentRoleTutorialCategoryRowId"]
  pub unsafe fn current_role_tutorial_category_row_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_ROLE_TUTORIAL_CATEGORY_ROW_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentRoleTutorialCategoryRowId"]
  pub unsafe fn set_current_role_tutorial_category_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_ROLE_TUTORIAL_CATEGORY_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBeginnersMansionProblem {
  #[doc = "source-name: CurrentRoleTutorialRows"]
  pub const CURRENT_ROLE_TUTORIAL_ROWS_OFFSET: usize = 272;
  #[doc = "source-name: CurrentRoleTutorialRows"]
  pub unsafe fn current_role_tutorial_rows(&self) -> crate::native::std::StdVector__nint {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_ROLE_TUTORIAL_ROWS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentRoleTutorialRows"]
  pub unsafe fn set_current_role_tutorial_rows(&mut self, value: crate::native::std::StdVector__nint) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_ROLE_TUTORIAL_ROWS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBeginnersMansionProblem {
  #[doc = "source-name: CurrentRoleType"]
  pub const CURRENT_ROLE_TYPE_OFFSET: usize = 244;
  #[doc = "source-name: CurrentRoleType"]
  pub unsafe fn current_role_type(
    &self
  ) -> crate::native::client::ui::agent::agent_beginners_mansion_problem_members::RoleType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_ROLE_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentRoleType"]
  pub unsafe fn set_current_role_type(
    &mut self,
    value: crate::native::client::ui::agent::agent_beginners_mansion_problem_members::RoleType
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_ROLE_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBeginnersMansionProblem {
  #[doc = "source-name: CurrentTutorialCategory"]
  pub const CURRENT_TUTORIAL_CATEGORY_OFFSET: usize = 248;
  #[doc = "source-name: CurrentTutorialCategory"]
  pub unsafe fn current_tutorial_category(
    &self
  ) -> crate::native::client::ui::agent::agent_beginners_mansion_problem_members::TutorialCategory {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_TUTORIAL_CATEGORY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentTutorialCategory"]
  pub unsafe fn set_current_tutorial_category(
    &mut self,
    value: crate::native::client::ui::agent::agent_beginners_mansion_problem_members::TutorialCategory
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_TUTORIAL_CATEGORY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBeginnersMansionProblem {
  #[doc = "source-name: GroupMemberCount"]
  pub const GROUP_MEMBER_COUNT_OFFSET: usize = 816;
  #[doc = "source-name: GroupMemberCount"]
  pub unsafe fn group_member_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GROUP_MEMBER_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: GroupMemberCount"]
  pub unsafe fn set_group_member_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GROUP_MEMBER_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBeginnersMansionProblem {
  #[doc = "source-name: RewardItemId"]
  pub const REWARD_ITEM_ID_OFFSET: usize = 260;
  #[doc = "source-name: RewardItemId"]
  pub unsafe fn reward_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REWARD_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: RewardItemId"]
  pub unsafe fn set_reward_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REWARD_ITEM_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBeginnersMansionProblem {
  #[doc = "source-name: SheetWaiter"]
  pub const SHEET_WAITER_OFFSET: usize = 40;
  #[doc = "source-name: SheetWaiter"]
  pub unsafe fn sheet_waiter(&self) -> crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_WAITER_OFFSET).cast())
  }
  #[doc = "source-name: SheetWaiter"]
  pub unsafe fn set_sheet_waiter(&mut self, value: crate::native::common::component::excel::ExcelSheetWaiter) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_WAITER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBeginnersMansionProblem {
  #[doc = "source-name: TutorialRowId"]
  pub const TUTORIAL_ROW_ID_OFFSET: usize = 256;
  #[doc = "source-name: TutorialRowId"]
  pub unsafe fn tutorial_row_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TUTORIAL_ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: TutorialRowId"]
  pub unsafe fn set_tutorial_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TUTORIAL_ROW_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBeginnersMansionProblem {
  #[doc = "source-name: TutorialRows"]
  pub const TUTORIAL_ROWS_OFFSET: usize = 200;
  #[doc = "source-name: TutorialRows"]
  pub unsafe fn tutorial_rows(&self) -> crate::native::std::StdVector__nint {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TUTORIAL_ROWS_OFFSET).cast())
  }
  #[doc = "source-name: TutorialRows"]
  pub unsafe fn set_tutorial_rows(&mut self, value: crate::native::std::StdVector__nint) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TUTORIAL_ROWS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBeginnersMansionProblem {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBeginnersMansionProblem {
  #[doc = "source-name: _strings"]
  pub const _STRINGS_OFFSET: usize = 296;
  #[doc = "source-name: _strings"]
  pub unsafe fn _strings(&self) -> [crate::native::client::system::string::Utf8String; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STRINGS_OFFSET).cast())
  }
  #[doc = "source-name: _strings"]
  pub unsafe fn set__strings(&mut self, value: [crate::native::client::system::string::Utf8String; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_STRINGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBeginnersMansionProblem {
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
impl AgentBeginnersMansionProblem {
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
impl AgentBeginnersMansionProblem {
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
impl AgentBeginnersMansionProblem {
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
impl AgentBeginnersMansionProblem {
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
