// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ActionData {
  #[doc = "source-name: DisplayString"]
  pub display_string: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ActionId"]
  pub action_id: u32,
  #[doc = "source-name: UnkValue0"]
  pub unk_value0: u32,
  #[doc = "source-name: ActionCategoryId"]
  pub action_category_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: Level"]
  pub level: u32,
  pub __pad_1: [u8; 5],
  #[doc = "source-name: IsSlotable"]
  pub is_slotable: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentActionMenu {
  pub __storage: [u8; 752]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: ActionChangeAddonId"]
  pub const ACTION_CHANGE_ADDON_ID_OFFSET: usize = 736;
  #[doc = "source-name: ActionChangeAddonId"]
  pub unsafe fn action_change_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_CHANGE_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ActionChangeAddonId"]
  pub unsafe fn set_action_change_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ACTION_CHANGE_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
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
impl AgentActionMenu {
  #[doc = "source-name: ClassId"]
  pub const CLASS_ID_OFFSET: usize = 60;
  #[doc = "source-name: ClassId"]
  pub unsafe fn class_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_ID_OFFSET).cast())
  }
  #[doc = "source-name: ClassId"]
  pub unsafe fn set_class_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLASS_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: ClassJobActionList"]
  pub const CLASS_JOB_ACTION_LIST_OFFSET: usize = 104;
  #[doc = "source-name: ClassJobActionList"]
  pub unsafe fn class_job_action_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_ACTION_LIST_OFFSET).cast())
  }
  #[doc = "source-name: ClassJobActionList"]
  pub unsafe fn set_class_job_action_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CLASS_JOB_ACTION_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: ClassJobCategoryId"]
  pub const CLASS_JOB_CATEGORY_ID_OFFSET: usize = 64;
  #[doc = "source-name: ClassJobCategoryId"]
  pub unsafe fn class_job_category_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_CATEGORY_ID_OFFSET).cast())
  }
  #[doc = "source-name: ClassJobCategoryId"]
  pub unsafe fn set_class_job_category_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CLASS_JOB_CATEGORY_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: ClassJobTitle"]
  pub const CLASS_JOB_TITLE_OFFSET: usize = 480;
  #[doc = "source-name: ClassJobTitle"]
  pub unsafe fn class_job_title(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: ClassJobTitle"]
  pub unsafe fn set_class_job_title(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLASS_JOB_TITLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: CombatRoleActionList"]
  pub const COMBAT_ROLE_ACTION_LIST_OFFSET: usize = 344;
  #[doc = "source-name: CombatRoleActionList"]
  pub unsafe fn combat_role_action_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMBAT_ROLE_ACTION_LIST_OFFSET).cast())
  }
  #[doc = "source-name: CombatRoleActionList"]
  pub unsafe fn set_combat_role_action_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COMBAT_ROLE_ACTION_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: CompactView"]
  pub const COMPACT_VIEW_OFFSET: usize = 92;
  #[doc = "source-name: CompactView"]
  pub unsafe fn compact_view(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPACT_VIEW_OFFSET).cast())
  }
  #[doc = "source-name: CompactView"]
  pub unsafe fn set_compact_view(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COMPACT_VIEW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: CompanionOrderList"]
  pub const COMPANION_ORDER_LIST_OFFSET: usize = 176;
  #[doc = "source-name: CompanionOrderList"]
  pub unsafe fn companion_order_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPANION_ORDER_LIST_OFFSET).cast())
  }
  #[doc = "source-name: CompanionOrderList"]
  pub unsafe fn set_companion_order_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COMPANION_ORDER_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: CrafterSoulEquipped"]
  pub const CRAFTER_SOUL_EQUIPPED_OFFSET: usize = 69;
  #[doc = "source-name: CrafterSoulEquipped"]
  pub unsafe fn crafter_soul_equipped(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CRAFTER_SOUL_EQUIPPED_OFFSET).cast())
  }
  #[doc = "source-name: CrafterSoulEquipped"]
  pub unsafe fn set_crafter_soul_equipped(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CRAFTER_SOUL_EQUIPPED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: DutyActionList"]
  pub const DUTY_ACTION_LIST_OFFSET: usize = 368;
  #[doc = "source-name: DutyActionList"]
  pub unsafe fn duty_action_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DUTY_ACTION_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DutyActionList"]
  pub unsafe fn set_duty_action_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DUTY_ACTION_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: ExtraCommandData"]
  pub const EXTRA_COMMAND_DATA_OFFSET: usize = 672;
  #[doc = "source-name: ExtraCommandData"]
  pub unsafe fn extra_command_data(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_extracommanddata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXTRA_COMMAND_DATA_OFFSET).cast())
  }
  #[doc = "source-name: ExtraCommandData"]
  pub unsafe fn set_extra_command_data(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_extracommanddata
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXTRA_COMMAND_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: ExtraCommandExcelSheet"]
  pub const EXTRA_COMMAND_EXCEL_SHEET_OFFSET: usize = 696;
  #[doc = "source-name: ExtraCommandExcelSheet"]
  pub unsafe fn extra_command_excel_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EXTRA_COMMAND_EXCEL_SHEET_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ExtraCommandExcelSheet"]
  pub unsafe fn set_extra_command_excel_sheet(
    &mut self,
    value: *mut crate::native::common::component::excel::ExcelSheet
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXTRA_COMMAND_EXCEL_SHEET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: ExtraList"]
  pub const EXTRA_LIST_OFFSET: usize = 320;
  #[doc = "source-name: ExtraList"]
  pub unsafe fn extra_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXTRA_LIST_OFFSET).cast())
  }
  #[doc = "source-name: ExtraList"]
  pub unsafe fn set_extra_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXTRA_LIST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 84;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: GatheringRoleActionList"]
  pub const GATHERING_ROLE_ACTION_LIST_OFFSET: usize = 392;
  #[doc = "source-name: GatheringRoleActionList"]
  pub unsafe fn gathering_role_action_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::GATHERING_ROLE_ACTION_LIST_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: GatheringRoleActionList"]
  pub unsafe fn set_gathering_role_action_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GATHERING_ROLE_ACTION_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: GeneralList"]
  pub const GENERAL_LIST_OFFSET: usize = 152;
  #[doc = "source-name: GeneralList"]
  pub unsafe fn general_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GENERAL_LIST_OFFSET).cast())
  }
  #[doc = "source-name: GeneralList"]
  pub unsafe fn set_general_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GENERAL_LIST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: JobIconId"]
  pub const JOB_ICON_ID_OFFSET: usize = 48;
  #[doc = "source-name: JobIconId"]
  pub unsafe fn job_icon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: JobIconId"]
  pub unsafe fn set_job_icon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_ICON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: JobId"]
  pub const JOB_ID_OFFSET: usize = 56;
  #[doc = "source-name: JobId"]
  pub unsafe fn job_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_ID_OFFSET).cast())
  }
  #[doc = "source-name: JobId"]
  pub unsafe fn set_job_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: JobStoneEquipped"]
  pub const JOB_STONE_EQUIPPED_OFFSET: usize = 68;
  #[doc = "source-name: JobStoneEquipped"]
  pub unsafe fn job_stone_equipped(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_STONE_EQUIPPED_OFFSET).cast())
  }
  #[doc = "source-name: JobStoneEquipped"]
  pub unsafe fn set_job_stone_equipped(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::JOB_STONE_EQUIPPED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: Level"]
  pub const LEVEL_OFFSET: usize = 52;
  #[doc = "source-name: Level"]
  pub unsafe fn level(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: Level"]
  pub unsafe fn set_level(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: MainCommandList"]
  pub const MAIN_COMMAND_LIST_OFFSET: usize = 224;
  #[doc = "source-name: MainCommandList"]
  pub unsafe fn main_command_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAIN_COMMAND_LIST_OFFSET).cast())
  }
  #[doc = "source-name: MainCommandList"]
  pub unsafe fn set_main_command_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAIN_COMMAND_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: MainCommandSelectedSubcategory"]
  pub const MAIN_COMMAND_SELECTED_SUBCATEGORY_OFFSET: usize = 76;
  #[doc = "source-name: MainCommandSelectedSubcategory"]
  pub unsafe fn main_command_selected_subcategory(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MAIN_COMMAND_SELECTED_SUBCATEGORY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MainCommandSelectedSubcategory"]
  pub unsafe fn set_main_command_selected_subcategory(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MAIN_COMMAND_SELECTED_SUBCATEGORY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: OpenUpgradeActionId"]
  pub const OPEN_UPGRADE_ACTION_ID_OFFSET: usize = 96;
  #[doc = "source-name: OpenUpgradeActionId"]
  pub unsafe fn open_upgrade_action_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OPEN_UPGRADE_ACTION_ID_OFFSET).cast())
  }
  #[doc = "source-name: OpenUpgradeActionId"]
  pub unsafe fn set_open_upgrade_action_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::OPEN_UPGRADE_ACTION_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: OrdersSelectedSubcategory"]
  pub const ORDERS_SELECTED_SUBCATEGORY_OFFSET: usize = 80;
  #[doc = "source-name: OrdersSelectedSubcategory"]
  pub unsafe fn orders_selected_subcategory(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ORDERS_SELECTED_SUBCATEGORY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: OrdersSelectedSubcategory"]
  pub unsafe fn set_orders_selected_subcategory(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ORDERS_SELECTED_SUBCATEGORY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: PerformanceList"]
  pub const PERFORMANCE_LIST_OFFSET: usize = 296;
  #[doc = "source-name: PerformanceList"]
  pub unsafe fn performance_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PERFORMANCE_LIST_OFFSET).cast())
  }
  #[doc = "source-name: PerformanceList"]
  pub unsafe fn set_performance_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PERFORMANCE_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: PetActionList"]
  pub const PET_ACTION_LIST_OFFSET: usize = 248;
  #[doc = "source-name: PetActionList"]
  pub unsafe fn pet_action_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PET_ACTION_LIST_OFFSET).cast())
  }
  #[doc = "source-name: PetActionList"]
  pub unsafe fn set_pet_action_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PET_ACTION_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: PetOrderList"]
  pub const PET_ORDER_LIST_OFFSET: usize = 272;
  #[doc = "source-name: PetOrderList"]
  pub unsafe fn pet_order_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PET_ORDER_LIST_OFFSET).cast())
  }
  #[doc = "source-name: PetOrderList"]
  pub unsafe fn set_pet_order_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PET_ORDER_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: SelectedActionList"]
  pub const SELECTED_ACTION_LIST_OFFSET: usize = 72;
  #[doc = "source-name: SelectedActionList"]
  pub unsafe fn selected_action_list(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ACTION_LIST_OFFSET).cast())
  }
  #[doc = "source-name: SelectedActionList"]
  pub unsafe fn set_selected_action_list(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_ACTION_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: SquadronOrderList"]
  pub const SQUADRON_ORDER_LIST_OFFSET: usize = 200;
  #[doc = "source-name: SquadronOrderList"]
  pub unsafe fn squadron_order_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SQUADRON_ORDER_LIST_OFFSET).cast())
  }
  #[doc = "source-name: SquadronOrderList"]
  pub unsafe fn set_squadron_order_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SQUADRON_ORDER_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: TraitList"]
  pub const TRAIT_LIST_OFFSET: usize = 128;
  #[doc = "source-name: TraitList"]
  pub unsafe fn trait_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRAIT_LIST_OFFSET).cast())
  }
  #[doc = "source-name: TraitList"]
  pub unsafe fn set_trait_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_actiondata
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRAIT_LIST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: UpgradeAddonId"]
  pub const UPGRADE_ADDON_ID_OFFSET: usize = 744;
  #[doc = "source-name: UpgradeAddonId"]
  pub unsafe fn upgrade_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPGRADE_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: UpgradeAddonId"]
  pub unsafe fn set_upgrade_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UPGRADE_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionMenu {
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
impl AgentActionMenu {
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
impl AgentActionMenu {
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
impl AgentActionMenu {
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
impl AgentActionMenu {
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
pub struct ExtraCommandData {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Description"]
  pub description: crate::native::client::system::string::Utf8String,
  pub __tail: [u8; 8]
}
