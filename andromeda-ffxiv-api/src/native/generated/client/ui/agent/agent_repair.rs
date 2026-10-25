// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentRepair {
  pub __storage: [u8; 3552]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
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
impl AgentRepair {
  #[doc = "source-name: DialogAddonId"]
  pub const DIALOG_ADDON_ID_OFFSET: usize = 88;
  #[doc = "source-name: DialogAddonId"]
  pub unsafe fn dialog_addon_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIALOG_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: DialogAddonId"]
  pub unsafe fn set_dialog_addon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DIALOG_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: Filter"]
  pub const FILTER_OFFSET: usize = 92;
  #[doc = "source-name: Filter"]
  pub unsafe fn filter(&self) -> crate::native::client::ui::agent::agent_repair_members::ItemFilter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_OFFSET).cast())
  }
  #[doc = "source-name: Filter"]
  pub unsafe fn set_filter(&mut self, value: crate::native::client::ui::agent::agent_repair_members::ItemFilter) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FILTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: FilterItemCount"]
  pub const FILTER_ITEM_COUNT_OFFSET: usize = 2380;
  #[doc = "source-name: FilterItemCount"]
  pub unsafe fn filter_item_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: FilterItemCount"]
  pub unsafe fn set_filter_item_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FILTER_ITEM_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: IsAddonRefreshPending"]
  pub const IS_ADDON_REFRESH_PENDING_OFFSET: usize = 2376;
  #[doc = "source-name: IsAddonRefreshPending"]
  pub unsafe fn is_addon_refresh_pending(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_ADDON_REFRESH_PENDING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsAddonRefreshPending"]
  pub unsafe fn set_is_addon_refresh_pending(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_ADDON_REFRESH_PENDING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: IsSelfRepairOpen"]
  pub const IS_SELF_REPAIR_OPEN_OFFSET: usize = 56;
  #[doc = "source-name: IsSelfRepairOpen"]
  pub unsafe fn is_self_repair_open(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_SELF_REPAIR_OPEN_OFFSET).cast())
  }
  #[doc = "source-name: IsSelfRepairOpen"]
  pub unsafe fn set_is_self_repair_open(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_SELF_REPAIR_OPEN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: NpcRepairCallback"]
  pub const NPC_REPAIR_CALLBACK_OFFSET: usize = 64;
  #[doc = "source-name: NpcRepairCallback"]
  pub unsafe fn npc_repair_callback(&self) -> *mut crate::native::client::game::event::NpcRepairCallback {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NPC_REPAIR_CALLBACK_OFFSET).cast())
  }
  #[doc = "source-name: NpcRepairCallback"]
  pub unsafe fn set_npc_repair_callback(&mut self, value: *mut crate::native::client::game::event::NpcRepairCallback) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NPC_REPAIR_CALLBACK_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: ProcessedFilterItemCount"]
  pub const PROCESSED_FILTER_ITEM_COUNT_OFFSET: usize = 2384;
  #[doc = "source-name: ProcessedFilterItemCount"]
  pub unsafe fn processed_filter_item_count(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PROCESSED_FILTER_ITEM_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ProcessedFilterItemCount"]
  pub unsafe fn set_processed_filter_item_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PROCESSED_FILTER_ITEM_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: RepairAutoAddonId"]
  pub const REPAIR_AUTO_ADDON_ID_OFFSET: usize = 3544;
  #[doc = "source-name: RepairAutoAddonId"]
  pub unsafe fn repair_auto_addon_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REPAIR_AUTO_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: RepairAutoAddonId"]
  pub unsafe fn set_repair_auto_addon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REPAIR_AUTO_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: SelectedItem"]
  pub const SELECTED_ITEM_OFFSET: usize = 72;
  #[doc = "source-name: SelectedItem"]
  pub unsafe fn selected_item(&self) -> crate::native::client::game::InventoryItemRef {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: SelectedItem"]
  pub unsafe fn set_selected_item(&mut self, value: crate::native::client::game::InventoryItemRef) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: SelectedItemIndex"]
  pub const SELECTED_ITEM_INDEX_OFFSET: usize = 96;
  #[doc = "source-name: SelectedItemIndex"]
  pub unsafe fn selected_item_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedItemIndex"]
  pub unsafe fn set_selected_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: ShownRepairEntryAmount"]
  pub const SHOWN_REPAIR_ENTRY_AMOUNT_OFFSET: usize = 100;
  #[doc = "source-name: ShownRepairEntryAmount"]
  pub unsafe fn shown_repair_entry_amount(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SHOWN_REPAIR_ENTRY_AMOUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ShownRepairEntryAmount"]
  pub unsafe fn set_shown_repair_entry_amount(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOWN_REPAIR_ENTRY_AMOUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: Strings"]
  pub const STRINGS_OFFSET: usize = 112;
  #[doc = "source-name: Strings"]
  pub unsafe fn strings(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STRINGS_OFFSET).cast())
  }
  #[doc = "source-name: Strings"]
  pub unsafe fn set_strings(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STRINGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: TargetInventorySlot"]
  pub const TARGET_INVENTORY_SLOT_OFFSET: usize = 48;
  #[doc = "source-name: TargetInventorySlot"]
  pub unsafe fn target_inventory_slot(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_INVENTORY_SLOT_OFFSET).cast())
  }
  #[doc = "source-name: TargetInventorySlot"]
  pub unsafe fn set_target_inventory_slot(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_INVENTORY_SLOT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: TotalRepairCost"]
  pub const TOTAL_REPAIR_COST_OFFSET: usize = 104;
  #[doc = "source-name: TotalRepairCost"]
  pub unsafe fn total_repair_cost(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOTAL_REPAIR_COST_OFFSET).cast())
  }
  #[doc = "source-name: TotalRepairCost"]
  pub unsafe fn set_total_repair_cost(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TOTAL_REPAIR_COST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: Unk28"]
  pub const UNK28_OFFSET: usize = 40;
  #[doc = "source-name: Unk28"]
  pub unsafe fn unk28(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK28_OFFSET).cast())
  }
  #[doc = "source-name: Unk28"]
  pub unsafe fn set_unk28(&mut self, value: isize) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK28_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: UnkDB4"]
  pub const UNK_DB4_OFFSET: usize = 3508;
  #[doc = "source-name: UnkDB4"]
  pub unsafe fn unk_db4(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_DB4_OFFSET).cast())
  }
  #[doc = "source-name: UnkDB4"]
  pub unsafe fn set_unk_db4(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_DB4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: UnkDB8ItemRef"]
  pub const UNK_DB8_ITEM_REF_OFFSET: usize = 3512;
  #[doc = "source-name: UnkDB8ItemRef"]
  pub unsafe fn unk_db8_item_ref(&self) -> crate::native::client::game::InventoryItemRef {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_DB8_ITEM_REF_OFFSET).cast())
  }
  #[doc = "source-name: UnkDB8ItemRef"]
  pub unsafe fn set_unk_db8_item_ref(&mut self, value: crate::native::client::game::InventoryItemRef) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_DB8_ITEM_REF_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: UnkDC8Filter"]
  pub const UNK_DC8_FILTER_OFFSET: usize = 3528;
  #[doc = "source-name: UnkDC8Filter"]
  pub unsafe fn unk_dc8_filter(&self) -> crate::native::client::ui::agent::agent_repair_members::ItemFilter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_DC8_FILTER_OFFSET).cast())
  }
  #[doc = "source-name: UnkDC8Filter"]
  pub unsafe fn set_unk_dc8_filter(
    &mut self,
    value: crate::native::client::ui::agent::agent_repair_members::ItemFilter
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_DC8_FILTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: UnkDCC"]
  pub const UNK_DCC_OFFSET: usize = 3532;
  #[doc = "source-name: UnkDCC"]
  pub unsafe fn unk_dcc(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_DCC_OFFSET).cast())
  }
  #[doc = "source-name: UnkDCC"]
  pub unsafe fn set_unk_dcc(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_DCC_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: UnkDD0AddonId"]
  pub const UNK_DD0_ADDON_ID_OFFSET: usize = 3536;
  #[doc = "source-name: UnkDD0AddonId"]
  pub unsafe fn unk_dd0_addon_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_DD0_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: UnkDD0AddonId"]
  pub unsafe fn set_unk_dd0_addon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_DD0_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: UnkDD4"]
  pub const UNK_DD4_OFFSET: usize = 3540;
  #[doc = "source-name: UnkDD4"]
  pub unsafe fn unk_dd4(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_DD4_OFFSET).cast())
  }
  #[doc = "source-name: UnkDD4"]
  pub unsafe fn set_unk_dd4(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_DD4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: UnkDD5"]
  pub const UNK_DD5_OFFSET: usize = 3541;
  #[doc = "source-name: UnkDD5"]
  pub unsafe fn unk_dd5(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_DD5_OFFSET).cast())
  }
  #[doc = "source-name: UnkDD5"]
  pub unsafe fn set_unk_dd5(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_DD5_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: UnkDD6"]
  pub const UNK_DD6_OFFSET: usize = 3542;
  #[doc = "source-name: UnkDD6"]
  pub unsafe fn unk_dd6(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_DD6_OFFSET).cast())
  }
  #[doc = "source-name: UnkDD6"]
  pub unsafe fn set_unk_dd6(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_DD6_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: UseSelfRepair"]
  pub const USE_SELF_REPAIR_OFFSET: usize = 57;
  #[doc = "source-name: UseSelfRepair"]
  pub unsafe fn use_self_repair(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USE_SELF_REPAIR_OFFSET).cast())
  }
  #[doc = "source-name: UseSelfRepair"]
  pub unsafe fn set_use_self_repair(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::USE_SELF_REPAIR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_repair_members::AgentRepairVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_repair_members::AgentRepairVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: _filterItemRefs"]
  pub const _FILTER_ITEM_REFS_OFFSET: usize = 136;
  #[doc = "source-name: _filterItemRefs"]
  pub unsafe fn _filter_item_refs(&self) -> [crate::native::client::game::InventoryItemRef; 140] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FILTER_ITEM_REFS_OFFSET).cast())
  }
  #[doc = "source-name: _filterItemRefs"]
  pub unsafe fn set__filter_item_refs(&mut self, value: [crate::native::client::game::InventoryItemRef; 140]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_FILTER_ITEM_REFS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
  #[doc = "source-name: _inventoryItemEntries"]
  pub const _INVENTORY_ITEM_ENTRIES_OFFSET: usize = 2388;
  #[doc = "source-name: _inventoryItemEntries"]
  pub unsafe fn _inventory_item_entries(
    &self
  ) -> [crate::native::client::ui::agent::agent_repair_members::ItemEntry; 140] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_INVENTORY_ITEM_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: _inventoryItemEntries"]
  pub unsafe fn set__inventory_item_entries(
    &mut self,
    value: [crate::native::client::ui::agent::agent_repair_members::ItemEntry; 140]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_INVENTORY_ITEM_ENTRIES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRepair {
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
impl AgentRepair {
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
impl AgentRepair {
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
impl AgentRepair {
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
impl AgentRepair {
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
impl crate::native::client::ui::agent::AgentRepair {
  /// source-name: ChangeRepairInventory
  /// Generated native callable for ChangeRepairInventory.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn change_repair_inventory_4aa24f5b22<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> Result<*mut crate::native::client::ui::agent::agent_repair_members::ItemEntry, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4aa24f5b2229>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> *mut crate::native::client::ui::agent::agent_repair_members::ItemEntry = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, arg0) });
    }
  }
}