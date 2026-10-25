// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentPurify {
  pub __storage: [u8; 304]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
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
impl AgentPurify {
  #[doc = "source-name: AutoAddonId"]
  pub const AUTO_ADDON_ID_OFFSET: usize = 248;
  #[doc = "source-name: AutoAddonId"]
  pub unsafe fn auto_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AUTO_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: AutoAddonId"]
  pub unsafe fn set_auto_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AUTO_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: AutoItemCount"]
  pub const AUTO_ITEM_COUNT_OFFSET: usize = 258;
  #[doc = "source-name: AutoItemCount"]
  pub unsafe fn auto_item_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AUTO_ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: AutoItemCount"]
  pub unsafe fn set_auto_item_count(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AUTO_ITEM_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: AutoItemId"]
  pub const AUTO_ITEM_ID_OFFSET: usize = 252;
  #[doc = "source-name: AutoItemId"]
  pub unsafe fn auto_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AUTO_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: AutoItemId"]
  pub unsafe fn set_auto_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::AUTO_ITEM_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: AutoItemsLeft"]
  pub const AUTO_ITEMS_LEFT_OFFSET: usize = 256;
  #[doc = "source-name: AutoItemsLeft"]
  pub unsafe fn auto_items_left(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AUTO_ITEMS_LEFT_OFFSET).cast())
  }
  #[doc = "source-name: AutoItemsLeft"]
  pub unsafe fn set_auto_items_left(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AUTO_ITEMS_LEFT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: ReducibleItems"]
  pub const REDUCIBLE_ITEMS_OFFSET: usize = 56;
  #[doc = "source-name: ReducibleItems"]
  pub unsafe fn reducible_items(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentpurify_purifyitem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REDUCIBLE_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: ReducibleItems"]
  pub unsafe fn set_reducible_items(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentpurify_purifyitem
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REDUCIBLE_ITEMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: ReducibleItemsCount"]
  pub const REDUCIBLE_ITEMS_COUNT_OFFSET: usize = 208;
  #[doc = "source-name: ReducibleItemsCount"]
  pub unsafe fn reducible_items_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REDUCIBLE_ITEMS_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ReducibleItemsCount"]
  pub unsafe fn set_reducible_items_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REDUCIBLE_ITEMS_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: ResultAddonId"]
  pub const RESULT_ADDON_ID_OFFSET: usize = 212;
  #[doc = "source-name: ResultAddonId"]
  pub unsafe fn result_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESULT_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ResultAddonId"]
  pub unsafe fn set_result_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESULT_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: ResultBonus"]
  pub const RESULT_BONUS_OFFSET: usize = 220;
  #[doc = "source-name: ResultBonus"]
  pub unsafe fn result_bonus(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESULT_BONUS_OFFSET).cast())
  }
  #[doc = "source-name: ResultBonus"]
  pub unsafe fn set_result_bonus(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RESULT_BONUS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: ResultItemId"]
  pub const RESULT_ITEM_ID_OFFSET: usize = 216;
  #[doc = "source-name: ResultItemId"]
  pub unsafe fn result_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESULT_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: ResultItemId"]
  pub unsafe fn set_result_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESULT_ITEM_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: Unk104"]
  pub const UNK104_OFFSET: usize = 260;
  #[doc = "source-name: Unk104"]
  pub unsafe fn unk104(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK104_OFFSET).cast())
  }
  #[doc = "source-name: Unk104"]
  pub unsafe fn set_unk104(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK104_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: Unk108"]
  pub const UNK108_OFFSET: usize = 264;
  #[doc = "source-name: Unk108"]
  pub unsafe fn unk108(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK108_OFFSET).cast())
  }
  #[doc = "source-name: Unk108"]
  pub unsafe fn set_unk108(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK108_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: Unk110"]
  pub const UNK110_OFFSET: usize = 272;
  #[doc = "source-name: Unk110"]
  pub unsafe fn unk110(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentpurify_purifyitem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK110_OFFSET).cast())
  }
  #[doc = "source-name: Unk110"]
  pub unsafe fn set_unk110(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentpurify_purifyitem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK110_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: Unk128"]
  pub const UNK128_OFFSET: usize = 296;
  #[doc = "source-name: Unk128"]
  pub unsafe fn unk128(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK128_OFFSET).cast())
  }
  #[doc = "source-name: Unk128"]
  pub unsafe fn set_unk128(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK128_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_purify_members::AgentPurifyVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_purify_members::AgentPurifyVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
  #[doc = "source-name: _results"]
  pub const _RESULTS_OFFSET: usize = 224;
  #[doc = "source-name: _results"]
  pub unsafe fn _results(&self) -> [crate::native::client::ui::agent::agent_purify_members::ItemResult; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_RESULTS_OFFSET).cast())
  }
  #[doc = "source-name: _results"]
  pub unsafe fn set__results(
    &mut self,
    value: [crate::native::client::ui::agent::agent_purify_members::ItemResult; 3]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_RESULTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPurify {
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
impl AgentPurify {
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
impl AgentPurify {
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
impl AgentPurify {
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
impl AgentPurify {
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
impl crate::native::client::ui::agent::AgentPurify {
  /// source-name: ReduceItem
  /// Generated native callable for ReduceItem.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reduce_item_b3f5f569f9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item: *mut crate::native::client::game::InventoryItem
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b3f5f569f96a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::InventoryItem
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item) });
    }
  }
}