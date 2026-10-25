// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMiragePrismMiragePlate {
  pub __storage: [u8; 944]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismMiragePlate {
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
impl AgentMiragePrismMiragePlate {
  #[doc = "source-name: CharaView"]
  pub const CHARA_VIEW_OFFSET: usize = 136;
  #[doc = "source-name: CharaView"]
  pub unsafe fn chara_view(
    &self
  ) -> crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_members::MiragePrismMiragePlateCharaView {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARA_VIEW_OFFSET).cast())
  }
  #[doc = "source-name: CharaView"]
  pub unsafe fn set_chara_view(
    &mut self,
    value: crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_members::MiragePrismMiragePlateCharaView
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHARA_VIEW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismMiragePlate {
  #[doc = "source-name: CharaViewInitialized"]
  pub const CHARA_VIEW_INITIALIZED_OFFSET: usize = 130;
  #[doc = "source-name: CharaViewInitialized"]
  pub unsafe fn chara_view_initialized(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARA_VIEW_INITIALIZED_OFFSET).cast())
  }
  #[doc = "source-name: CharaViewInitialized"]
  pub unsafe fn set_chara_view_initialized(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARA_VIEW_INITIALIZED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismMiragePlate {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 40;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> *mut crate::native::client::ui::agent::AgentMiragePrismMiragePlateData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(&mut self, value: *mut crate::native::client::ui::agent::AgentMiragePrismMiragePlateData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismMiragePlate {
  #[doc = "source-name: DialogAddonId"]
  pub const DIALOG_ADDON_ID_OFFSET: usize = 128;
  #[doc = "source-name: DialogAddonId"]
  pub unsafe fn dialog_addon_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIALOG_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: DialogAddonId"]
  pub unsafe fn set_dialog_addon_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DIALOG_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismMiragePlate {
  #[doc = "source-name: UnkInventoryItem"]
  pub const UNK_INVENTORY_ITEM_OFFSET: usize = 56;
  #[doc = "source-name: UnkInventoryItem"]
  pub unsafe fn unk_inventory_item(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_INVENTORY_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: UnkInventoryItem"]
  pub unsafe fn set_unk_inventory_item(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_INVENTORY_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismMiragePlate {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_members::AgentMiragePrismMiragePlateVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_members::AgentMiragePrismMiragePlateVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMiragePrismMiragePlate {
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
impl AgentMiragePrismMiragePlate {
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
impl AgentMiragePrismMiragePlate {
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
impl AgentMiragePrismMiragePlate {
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
impl AgentMiragePrismMiragePlate {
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
pub struct AgentMiragePrismMiragePlateData {
  pub __pad_0: [u8; 1],
  #[doc = "source-name: HasChanges"]
  pub has_changes: u8,
  pub __pad_1: [u8; 6],
  #[doc = "source-name: OpenMode"]
  pub open_mode: u32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: GearsetId"]
  pub gearset_id: u32,
  #[doc = "source-name: SelectedMiragePlateIndex"]
  pub selected_mirage_plate_index: u32,
  #[doc = "source-name: SelectedItemIndex"]
  pub selected_item_index: u32,
  #[doc = "source-name: ContextMenuItemIndex"]
  pub context_menu_item_index: u32,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: _glamourPlates"]
  pub _glamour_plates:
    [crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_data_members::GlamourPlate; 20],
  #[doc = "source-name: _currentItems"]
  pub _current_items:
    [crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_data_members::MiragePlateItem; 12],
  #[doc = "source-name: OpenerAddonId"]
  pub opener_addon_id: u16,
  pub __pad_4: [u8; 2],
  #[doc = "source-name: _dispellItems"]
  pub _dispell_items: [crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_data_members::DispellItem; 12],
  #[doc = "source-name: DispellItemsSelectedBitmask"]
  pub dispell_items_selected_bitmask: u32,
  #[doc = "source-name: DispellItemsBitmask"]
  pub dispell_items_bitmask: u32,
  #[doc = "source-name: GlamourDispellerCount"]
  pub glamour_dispeller_count: u32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentMiragePrismMiragePlate {
  /// source-name: ClearItemData
  /// Generated native callable for ClearItemData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_item_data_d45476dc0c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d45476dc0c24>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentMiragePrismMiragePlate {
  /// source-name: OpenForGearset
  /// Generated native callable for OpenForGearset.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_for_gearset_5ce941fefa<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    gearset_id: i32,
    glamour_set_link: i32,
    opener_addon_id: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5ce941fefaba>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32, u16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, gearset_id, glamour_set_link, opener_addon_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentMiragePrismMiragePlate {
  /// source-name: SetItemStain
  /// Generated native callable for SetItemStain.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_item_stain_42abfca949<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_index: u32,
    pending_stain_id: u8,
    pending_stain_inventory_item: *mut crate::native::client::game::InventoryItem,
    pending_stain_item_id: u32,
    pending_stain_index: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_42abfca9492c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        u8,
        *mut crate::native::client::game::InventoryItem,
        u32,
        i32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          item_index,
          pending_stain_id,
          pending_stain_inventory_item,
          pending_stain_item_id,
          pending_stain_index
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentMiragePrismMiragePlate {
  /// source-name: SetSelectedItemStains
  /// Generated native callable for SetSelectedItemStains.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_selected_item_stains_5ad8c8f351<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    pending_stain0_inventory_item: *mut crate::native::client::game::InventoryItem,
    pending_stain0_id: u8,
    pending_stain0_item_id: u32,
    pending_stain1_inventory_item: *mut crate::native::client::game::InventoryItem,
    pending_stain1_id: u8,
    pending_stain1_item_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5ad8c8f351d4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::InventoryItem,
        u8,
        u32,
        *mut crate::native::client::game::InventoryItem,
        u8,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          pending_stain0_inventory_item,
          pending_stain0_id,
          pending_stain0_item_id,
          pending_stain1_inventory_item,
          pending_stain1_id,
          pending_stain1_item_id
        )
      });
    }
  }
}