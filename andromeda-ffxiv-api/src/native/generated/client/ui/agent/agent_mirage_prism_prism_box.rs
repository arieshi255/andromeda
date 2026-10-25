// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMiragePrismPrismBox {
  pub __storage: [u8; 152]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismBox {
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
impl AgentMiragePrismPrismBox {
  #[doc = "source-name: ContextAddon2Id"]
  pub const CONTEXT_ADDON2_ID_OFFSET: usize = 68;
  #[doc = "source-name: ContextAddon2Id"]
  pub unsafe fn context_addon2_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_ADDON2_ID_OFFSET).cast())
  }
  #[doc = "source-name: ContextAddon2Id"]
  pub unsafe fn set_context_addon2_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_ADDON2_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismBox {
  #[doc = "source-name: ContextAddonId"]
  pub const CONTEXT_ADDON_ID_OFFSET: usize = 64;
  #[doc = "source-name: ContextAddonId"]
  pub unsafe fn context_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ContextAddonId"]
  pub unsafe fn set_context_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismBox {
  #[doc = "source-name: CrystalizeAddonId"]
  pub const CRYSTALIZE_ADDON_ID_OFFSET: usize = 60;
  #[doc = "source-name: CrystalizeAddonId"]
  pub unsafe fn crystalize_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CRYSTALIZE_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: CrystalizeAddonId"]
  pub unsafe fn set_crystalize_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CRYSTALIZE_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismBox {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 40;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> *mut crate::native::client::ui::agent::MiragePrismPrismBoxData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(&mut self, value: *mut crate::native::client::ui::agent::MiragePrismPrismBoxData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismBox {
  #[doc = "source-name: IsDataLoaded"]
  pub const IS_DATA_LOADED_OFFSET: usize = 56;
  #[doc = "source-name: IsDataLoaded"]
  pub unsafe fn is_data_loaded(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_DATA_LOADED_OFFSET).cast())
  }
  #[doc = "source-name: IsDataLoaded"]
  pub unsafe fn set_is_data_loaded(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_DATA_LOADED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismBox {
  #[doc = "source-name: OpenerCallbackPtr"]
  pub const OPENER_CALLBACK_PTR_OFFSET: usize = 48;
  #[doc = "source-name: OpenerCallbackPtr"]
  pub unsafe fn opener_callback_ptr(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OPENER_CALLBACK_PTR_OFFSET).cast())
  }
  #[doc = "source-name: OpenerCallbackPtr"]
  pub unsafe fn set_opener_callback_ptr(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OPENER_CALLBACK_PTR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismBox {
  #[doc = "source-name: PageIndex"]
  pub const PAGE_INDEX_OFFSET: usize = 58;
  #[doc = "source-name: PageIndex"]
  pub unsafe fn page_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAGE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: PageIndex"]
  pub unsafe fn set_page_index(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PAGE_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismBox {
  #[doc = "source-name: SavedAddonX"]
  pub const SAVED_ADDON_X_OFFSET: usize = 72;
  #[doc = "source-name: SavedAddonX"]
  pub unsafe fn saved_addon_x(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SAVED_ADDON_X_OFFSET).cast())
  }
  #[doc = "source-name: SavedAddonX"]
  pub unsafe fn set_saved_addon_x(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SAVED_ADDON_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismBox {
  #[doc = "source-name: SavedAddonY"]
  pub const SAVED_ADDON_Y_OFFSET: usize = 74;
  #[doc = "source-name: SavedAddonY"]
  pub unsafe fn saved_addon_y(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SAVED_ADDON_Y_OFFSET).cast())
  }
  #[doc = "source-name: SavedAddonY"]
  pub unsafe fn set_saved_addon_y(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SAVED_ADDON_Y_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismBox {
  #[doc = "source-name: TabIndex"]
  pub const TAB_INDEX_OFFSET: usize = 57;
  #[doc = "source-name: TabIndex"]
  pub unsafe fn tab_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAB_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: TabIndex"]
  pub unsafe fn set_tab_index(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TAB_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismBox {
  #[doc = "source-name: TempDyeItem"]
  pub const TEMP_DYE_ITEM_OFFSET: usize = 80;
  #[doc = "source-name: TempDyeItem"]
  pub unsafe fn temp_dye_item(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEMP_DYE_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: TempDyeItem"]
  pub unsafe fn set_temp_dye_item(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEMP_DYE_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismBox {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_mirage_prism_prism_box_members::AgentMiragePrismPrismBoxVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_mirage_prism_prism_box_members::AgentMiragePrismPrismBoxVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismPrismBox {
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
impl AgentMiragePrismPrismBox {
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
impl AgentMiragePrismPrismBox {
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
impl AgentMiragePrismPrismBox {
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
impl AgentMiragePrismPrismBox {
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
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.Agent.MiragePrismPrismBoxData: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct MiragePrismPrismBoxData;
pub struct MiragePrismPrismBoxDataView<'a> {
  bytes: &'a [u8]
}
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field AgentCabinet at source offset 1194160; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn agent_cabinet(&self) -> Option<*mut crate::native::client::ui::agent::AgentCabinet> {
    let bytes = self.bytes.get(1194160..1194160 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AgentMiragePrismMiragePlate at source offset 1194168; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn agent_mirage_prism_mirage_plate(
    &self
  ) -> Option<*mut crate::native::client::ui::agent::AgentMiragePrismMiragePlate> {
    let bytes = self.bytes.get(1194168..1194168 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CrystallizeCategory at source offset 1158788; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn crystallize_category(&self) -> Option<i32> {
    let bytes = self.bytes.get(1158788..1158788 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CrystallizeFilterFlags at source offset 1194156; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn crystallize_filter_flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(1194156..1194156 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CrystallizeItemCount at source offset 1158794; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn crystallize_item_count(&self) -> Option<u16> {
    let bytes = self.bytes.get(1158794..1158794 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CrystallizeItemIndex at source offset 1158792; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn crystallize_item_index(&self) -> Option<u16> {
    let bytes = self.bytes.get(1158792..1158792 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CrystallizeSelectedItem at source offset 1162720; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn crystallize_selected_item(&self) -> Option<crate::native::client::ui::agent::PrismBoxCrystallizeItem> {
    let bytes = self.bytes.get(1162720..1162720 + 28)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CrystallizeTreeRowCount at source offset 1158796; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn crystallize_tree_row_count(&self) -> Option<u16> {
    let bytes = self.bytes.get(1158796..1158796 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FilterGlamour at source offset 1194179; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn filter_glamour(&self) -> Option<u8> {
    let bytes = self.bytes.get(1194179..1194179 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FilterLevel at source offset 1194176; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn filter_level(&self) -> Option<u8> {
    let bytes = self.bytes.get(1194176..1194176 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FilterSettingsAddonId at source offset 1158772; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn filter_settings_addon_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(1158772..1158772 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FilterSex at source offset 1194178; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn filter_sex(&self) -> Option<u8> {
    let bytes = self.bytes.get(1194178..1194178 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FilterString at source offset 1194184; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn filter_string(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(1194184..1194184 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FilterString2 at source offset 1194288; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn filter_string2(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(1194288..1194288 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsAddonReady at source offset 1158780; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn is_addon_ready(&self) -> Option<u8> {
    let bytes = self.bytes.get(1158780..1158780 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsAsyncLoadComplete at source offset 1; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn is_async_load_complete(&self) -> Option<u8> {
    let bytes = self.bytes.get(1..1 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsPopulatingComplete at source offset 1158777; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn is_populating_complete(&self) -> Option<u8> {
    let bytes = self.bytes.get(1158777..1158777 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsPopulatingList at source offset 1158776; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn is_populating_list(&self) -> Option<u8> {
    let bytes = self.bytes.get(1158776..1158776 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsPositionSaved at source offset 1158783; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn is_position_saved(&self) -> Option<u8> {
    let bytes = self.bytes.get(1158783..1158783 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ItemCount at source offset 1158768; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn item_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(1158768..1158768 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LastProcessedStep at source offset 1194152; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn last_processed_step(&self) -> Option<u32> {
    let bytes = self.bytes.get(1194152..1194152 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PendingState at source offset 1194144; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn pending_state(&self) -> Option<u32> {
    let bytes = self.bytes.get(1194144..1194144 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PendingStateStep at source offset 1194148; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn pending_state_step(&self) -> Option<u32> {
    let bytes = self.bytes.get(1194148..1194148 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PendingTabIndex at source offset 2; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn pending_tab_index(&self) -> Option<u8> {
    let bytes = self.bytes.get(2..2 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SearchString at source offset 1194392; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn search_string(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(1194392..1194392 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SelectedPageIndex at source offset 1158756; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn selected_page_index(&self) -> Option<i32> {
    let bytes = self.bytes.get(1158756..1158756 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SortType at source offset 1194157; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn sort_type(&self) -> Option<u8> {
    let bytes = self.bytes.get(1194157..1194157 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TempContextItem at source offset 1152008; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn temp_context_item(&self) -> Option<crate::native::client::ui::agent::PrismBoxItem> {
    let bytes = self.bytes.get(1152008..1152008 + 144)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TempContextItemIndex at source offset 1158752; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn temp_context_item_index(&self) -> Option<i32> {
    let bytes = self.bytes.get(1158752..1158752 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk00 at source offset 0; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn unk00(&self) -> Option<u8> {
    let bytes = self.bytes.get(0..0 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk11AE68 at source offset 1158760; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn unk11ae68(&self) -> Option<u32> {
    let bytes = self.bytes.get(1158760..1158760 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk11AE7B at source offset 1158779; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn unk11ae7b(&self) -> Option<u8> {
    let bytes = self.bytes.get(1158779..1158779 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk11AE7D at source offset 1158781; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn unk11ae7d(&self) -> Option<u8> {
    let bytes = self.bytes.get(1158781..1158781 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk11AE7E at source offset 1158782; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn unk11ae7e(&self) -> Option<u8> {
    let bytes = self.bytes.get(1158782..1158782 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk11AE80 at source offset 1158784; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn unk11ae80(&self) -> Option<i32> {
    let bytes = self.bytes.get(1158784..1158784 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk11AE8E at source offset 1158798; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn unk11ae8e(&self) -> Option<u16> {
    let bytes = self.bytes.get(1158798..1158798 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk1238C1 at source offset 1194177; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn unk1238c1(&self) -> Option<u8> {
    let bytes = self.bytes.get(1194177..1194177 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UsedSlots at source offset 1158764; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn used_slots(&self) -> Option<i32> {
    let bytes = self.bytes.get(1158764..1158764 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _atkValues at source offset 1162752; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn _atk_values(&self) -> Option<[crate::native::component::gui::AtkValue; 1962]> {
    let bytes = self.bytes.get(1162752..1162752 + 31392)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _crystallizeItems at source offset 1158800; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn _crystallize_items(&self) -> Option<[crate::native::client::ui::agent::PrismBoxCrystallizeItem; 140]> {
    let bytes = self.bytes.get(1158800..1158800 + 3920)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _pageItemIndexes at source offset 1158552; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn _page_item_indexes(&self) -> Option<[i32; 50]> {
    let bytes = self.bytes.get(1158552..1158552 + 200)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _prismBoxItems at source offset 8; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMiragePrismPrismBox.cs
impl<'a> MiragePrismPrismBoxDataView<'a> {
  pub fn _prism_box_items(&self) -> Option<[crate::native::client::ui::agent::PrismBoxItem; 8000]> {
    let bytes = self.bytes.get(8..8 + 1152000)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct PrismBoxCrystallizeItem {
  #[doc = "source-name: Inventory"]
  pub inventory: crate::native::client::game::InventoryType,
  #[doc = "source-name: Slot"]
  pub slot: i32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  pub __tail: [u8; 16]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PrismBoxItem {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Slot"]
  pub slot: u32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: EquipRestriction"]
  pub equip_restriction: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: Unk7C"]
  pub unk7c: u16,
  #[doc = "source-name: ItemLevel"]
  pub item_level: u16,
  #[doc = "source-name: LevelEquip"]
  pub level_equip: u16,
  #[doc = "source-name: _stains"]
  pub _stains: [u8; 2],
  #[doc = "source-name: Unk84"]
  pub unk84: u8,
  #[doc = "source-name: EquipSlotCategory"]
  pub equip_slot_category: u8,
  pub __pad_2: [u8; 1],
  #[doc = "source-name: ClassJobCategory"]
  pub class_job_category: u8,
  #[doc = "source-name: Unk88"]
  pub unk88: u8,
  #[doc = "source-name: NumOutfitPiecesAdded"]
  pub num_outfit_pieces_added: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentMiragePrismPrismBox {
  /// source-name: PopulateCrystallizeAndFireRefresh
  /// Generated native callable for PopulateCrystallizeAndFireRefresh.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn populate_crystallize_and_fire_refresh_3f363c3483<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3f363c3483ba>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentMiragePrismPrismBox {
  /// source-name: UpdateItems
  /// Generated native callable for UpdateItems.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_items_d41d46ffaf<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    reset_tab_index: u8,
    a2: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d41d46ffaf52>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, reset_tab_index, a2) });
    }
  }
}