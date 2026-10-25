// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentSalvage {
  pub __storage: [u8; 1136]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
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
impl AgentSalvage {
  #[doc = "source-name: DesynthItemId"]
  pub const DESYNTH_ITEM_ID_OFFSET: usize = 1092;
  #[doc = "source-name: DesynthItemId"]
  pub unsafe fn desynth_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DESYNTH_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: DesynthItemId"]
  pub unsafe fn set_desynth_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DESYNTH_ITEM_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: DesynthItemSlot"]
  pub const DESYNTH_ITEM_SLOT_OFFSET: usize = 912;
  #[doc = "source-name: DesynthItemSlot"]
  pub unsafe fn desynth_item_slot(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DESYNTH_ITEM_SLOT_OFFSET).cast())
  }
  #[doc = "source-name: DesynthItemSlot"]
  pub unsafe fn set_desynth_item_slot(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DESYNTH_ITEM_SLOT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: IsSalvageResultAddonOpen"]
  pub const IS_SALVAGE_RESULT_ADDON_OPEN_OFFSET: usize = 1089;
  #[doc = "source-name: IsSalvageResultAddonOpen"]
  pub unsafe fn is_salvage_result_addon_open(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_SALVAGE_RESULT_ADDON_OPEN_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsSalvageResultAddonOpen"]
  pub unsafe fn set_is_salvage_result_addon_open(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_SALVAGE_RESULT_ADDON_OPEN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: ItemCount"]
  pub const ITEM_COUNT_OFFSET: usize = 896;
  #[doc = "source-name: ItemCount"]
  pub unsafe fn item_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ItemCount"]
  pub unsafe fn set_item_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: ItemList"]
  pub const ITEM_LIST_OFFSET: usize = 56;
  #[doc = "source-name: ItemList"]
  pub unsafe fn item_list(&self) -> *mut crate::native::client::ui::agent::agent_salvage_members::SalvageListItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_LIST_OFFSET).cast())
  }
  #[doc = "source-name: ItemList"]
  pub unsafe fn set_item_list(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_salvage_members::SalvageListItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_LIST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: SelectedCategory"]
  pub const SELECTED_CATEGORY_OFFSET: usize = 48;
  #[doc = "source-name: SelectedCategory"]
  pub unsafe fn selected_category(
    &self
  ) -> crate::native::client::ui::agent::agent_salvage_members::SalvageItemCategory {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_CATEGORY_OFFSET).cast())
  }
  #[doc = "source-name: SelectedCategory"]
  pub unsafe fn set_selected_category(
    &mut self,
    value: crate::native::client::ui::agent::agent_salvage_members::SalvageItemCategory
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_CATEGORY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: TextAlchemist"]
  pub const TEXT_ALCHEMIST_OFFSET: usize = 688;
  #[doc = "source-name: TextAlchemist"]
  pub unsafe fn text_alchemist(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_ALCHEMIST_OFFSET).cast())
  }
  #[doc = "source-name: TextAlchemist"]
  pub unsafe fn set_text_alchemist(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXT_ALCHEMIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: TextArmourer"]
  pub const TEXT_ARMOURER_OFFSET: usize = 272;
  #[doc = "source-name: TextArmourer"]
  pub unsafe fn text_armourer(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_ARMOURER_OFFSET).cast())
  }
  #[doc = "source-name: TextArmourer"]
  pub unsafe fn set_text_armourer(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXT_ARMOURER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: TextBlacksmith"]
  pub const TEXT_BLACKSMITH_OFFSET: usize = 168;
  #[doc = "source-name: TextBlacksmith"]
  pub unsafe fn text_blacksmith(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_BLACKSMITH_OFFSET).cast())
  }
  #[doc = "source-name: TextBlacksmith"]
  pub unsafe fn set_text_blacksmith(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXT_BLACKSMITH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: TextCarpenter"]
  pub const TEXT_CARPENTER_OFFSET: usize = 64;
  #[doc = "source-name: TextCarpenter"]
  pub unsafe fn text_carpenter(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_CARPENTER_OFFSET).cast())
  }
  #[doc = "source-name: TextCarpenter"]
  pub unsafe fn set_text_carpenter(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXT_CARPENTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: TextCulinarian"]
  pub const TEXT_CULINARIAN_OFFSET: usize = 792;
  #[doc = "source-name: TextCulinarian"]
  pub unsafe fn text_culinarian(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_CULINARIAN_OFFSET).cast())
  }
  #[doc = "source-name: TextCulinarian"]
  pub unsafe fn set_text_culinarian(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXT_CULINARIAN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: TextGoldsmith"]
  pub const TEXT_GOLDSMITH_OFFSET: usize = 376;
  #[doc = "source-name: TextGoldsmith"]
  pub unsafe fn text_goldsmith(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_GOLDSMITH_OFFSET).cast())
  }
  #[doc = "source-name: TextGoldsmith"]
  pub unsafe fn set_text_goldsmith(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXT_GOLDSMITH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: TextLeatherworker"]
  pub const TEXT_LEATHERWORKER_OFFSET: usize = 480;
  #[doc = "source-name: TextLeatherworker"]
  pub unsafe fn text_leatherworker(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_LEATHERWORKER_OFFSET).cast())
  }
  #[doc = "source-name: TextLeatherworker"]
  pub unsafe fn set_text_leatherworker(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXT_LEATHERWORKER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: TextQuantity"]
  pub const TEXT_QUANTITY_OFFSET: usize = 984;
  #[doc = "source-name: TextQuantity"]
  pub unsafe fn text_quantity(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_QUANTITY_OFFSET).cast())
  }
  #[doc = "source-name: TextQuantity"]
  pub unsafe fn set_text_quantity(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXT_QUANTITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: TextWeaver"]
  pub const TEXT_WEAVER_OFFSET: usize = 584;
  #[doc = "source-name: TextWeaver"]
  pub unsafe fn text_weaver(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_WEAVER_OFFSET).cast())
  }
  #[doc = "source-name: TextWeaver"]
  pub unsafe fn set_text_weaver(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_WEAVER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_salvage_members::AgentSalvageVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_salvage_members::AgentSalvageVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
  #[doc = "source-name: _desynthResults"]
  pub const _DESYNTH_RESULTS_OFFSET: usize = 1096;
  #[doc = "source-name: _desynthResults"]
  pub unsafe fn _desynth_results(&self) -> [crate::native::client::ui::agent::SalvageResult; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DESYNTH_RESULTS_OFFSET).cast())
  }
  #[doc = "source-name: _desynthResults"]
  pub unsafe fn set__desynth_results(&mut self, value: [crate::native::client::ui::agent::SalvageResult; 3]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_DESYNTH_RESULTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSalvage {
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
impl AgentSalvage {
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
impl AgentSalvage {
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
impl AgentSalvage {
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
impl AgentSalvage {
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
#[repr(C, align(4))]
pub struct SalvageResult {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Quantity"]
  pub quantity: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentSalvage {
  /// source-name: ItemListRefresh
  /// Generated native callable for ItemListRefresh.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn item_list_refresh_6cf11644b0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    is_salvage_result_addon_open: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6cf11644b05f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, is_salvage_result_addon_open) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentSalvage {
  /// source-name: SalvageItem
  /// Generated native callable for SalvageItem.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn salvage_item_fb6c8b6ba7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item: *mut crate::native::client::game::InventoryItem,
    addon_id: i32,
    a4: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fb6c8b6ba7d4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::InventoryItem,
        i32,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item, addon_id, a4) });
    }
  }
}