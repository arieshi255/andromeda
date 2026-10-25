// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentTryon {
  pub __storage: [u8; 1760]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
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
impl AgentTryon {
  #[doc = "source-name: CharaView"]
  pub const CHARA_VIEW_OFFSET: usize = 40;
  #[doc = "source-name: CharaView"]
  pub unsafe fn chara_view(&self) -> crate::native::client::ui::agent::agent_tryon_members::TryonCharaView {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARA_VIEW_OFFSET).cast())
  }
  #[doc = "source-name: CharaView"]
  pub unsafe fn set_chara_view(
    &mut self,
    value: crate::native::client::ui::agent::agent_tryon_members::TryonCharaView
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHARA_VIEW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: ColorantInventoryItem"]
  pub const COLORANT_INVENTORY_ITEM_OFFSET: usize = 1680;
  #[doc = "source-name: ColorantInventoryItem"]
  pub unsafe fn colorant_inventory_item(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLORANT_INVENTORY_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: ColorantInventoryItem"]
  pub unsafe fn set_colorant_inventory_item(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLORANT_INVENTORY_ITEM_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: ContextMenuItem"]
  pub const CONTEXT_MENU_ITEM_OFFSET: usize = 1672;
  #[doc = "source-name: ContextMenuItem"]
  pub unsafe fn context_menu_item(&self) -> *mut crate::native::client::ui::agent::agent_tryon_members::TryOnItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_MENU_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: ContextMenuItem"]
  pub unsafe fn set_context_menu_item(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_tryon_members::TryOnItem
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_MENU_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: DisplayGear"]
  pub const DISPLAY_GEAR_OFFSET: usize = 871;
  #[doc = "source-name: DisplayGear"]
  pub unsafe fn display_gear(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISPLAY_GEAR_OFFSET).cast())
  }
  #[doc = "source-name: DisplayGear"]
  pub unsafe fn set_display_gear(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DISPLAY_GEAR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: EquippedItemsInventoryType"]
  pub const EQUIPPED_ITEMS_INVENTORY_TYPE_OFFSET: usize = 876;
  #[doc = "source-name: EquippedItemsInventoryType"]
  pub unsafe fn equipped_items_inventory_type(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EQUIPPED_ITEMS_INVENTORY_TYPE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: EquippedItemsInventoryType"]
  pub unsafe fn set_equipped_items_inventory_type(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EQUIPPED_ITEMS_INVENTORY_TYPE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: GearItemsChanged"]
  pub const GEAR_ITEMS_CHANGED_OFFSET: usize = 869;
  #[doc = "source-name: GearItemsChanged"]
  pub unsafe fn gear_items_changed(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GEAR_ITEMS_CHANGED_OFFSET).cast())
  }
  #[doc = "source-name: GearItemsChanged"]
  pub unsafe fn set_gear_items_changed(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GEAR_ITEMS_CHANGED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: ItemLevelInventoryType"]
  pub const ITEM_LEVEL_INVENTORY_TYPE_OFFSET: usize = 876;
  #[doc = "source-name: ItemLevelInventoryType"]
  pub unsafe fn item_level_inventory_type(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ITEM_LEVEL_INVENTORY_TYPE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ItemLevelInventoryType"]
  pub unsafe fn set_item_level_inventory_type(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ITEM_LEVEL_INVENTORY_TYPE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: OpenerAddonId"]
  pub const OPENER_ADDON_ID_OFFSET: usize = 856;
  #[doc = "source-name: OpenerAddonId"]
  pub unsafe fn opener_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OPENER_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: OpenerAddonId"]
  pub unsafe fn set_opener_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OPENER_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: RetainerObjectId"]
  pub const RETAINER_OBJECT_ID_OFFSET: usize = 1752;
  #[doc = "source-name: RetainerObjectId"]
  pub unsafe fn retainer_object_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RETAINER_OBJECT_ID_OFFSET).cast())
  }
  #[doc = "source-name: RetainerObjectId"]
  pub unsafe fn set_retainer_object_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RETAINER_OBJECT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: SaveDeleteOutfit"]
  pub const SAVE_DELETE_OUTFIT_OFFSET: usize = 870;
  #[doc = "source-name: SaveDeleteOutfit"]
  pub unsafe fn save_delete_outfit(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SAVE_DELETE_OUTFIT_OFFSET).cast())
  }
  #[doc = "source-name: SaveDeleteOutfit"]
  pub unsafe fn set_save_delete_outfit(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SAVE_DELETE_OUTFIT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: Texture"]
  pub const TEXTURE_OFFSET: usize = 848;
  #[doc = "source-name: Texture"]
  pub unsafe fn texture(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXTURE_OFFSET).cast())
  }
  #[doc = "source-name: Texture"]
  pub unsafe fn set_texture(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXTURE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: TryOnItemsChanged"]
  pub const TRY_ON_ITEMS_CHANGED_OFFSET: usize = 868;
  #[doc = "source-name: TryOnItemsChanged"]
  pub unsafe fn try_on_items_changed(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRY_ON_ITEMS_CHANGED_OFFSET).cast())
  }
  #[doc = "source-name: TryOnItemsChanged"]
  pub unsafe fn set_try_on_items_changed(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TRY_ON_ITEMS_CHANGED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: TryonGlassesSelectAddonId"]
  pub const TRYON_GLASSES_SELECT_ADDON_ID_OFFSET: usize = 864;
  #[doc = "source-name: TryonGlassesSelectAddonId"]
  pub unsafe fn tryon_glasses_select_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TRYON_GLASSES_SELECT_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TryonGlassesSelectAddonId"]
  pub unsafe fn set_tryon_glasses_select_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TRYON_GLASSES_SELECT_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: Unk368"]
  pub const UNK368_OFFSET: usize = 872;
  #[doc = "source-name: Unk368"]
  pub unsafe fn unk368(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK368_OFFSET).cast())
  }
  #[doc = "source-name: Unk368"]
  pub unsafe fn set_unk368(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK368_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: Unk369"]
  pub const UNK369_OFFSET: usize = 873;
  #[doc = "source-name: Unk369"]
  pub unsafe fn unk369(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK369_OFFSET).cast())
  }
  #[doc = "source-name: Unk369"]
  pub unsafe fn set_unk369(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK369_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_tryon_members::AgentTryonVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_tryon_members::AgentTryonVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: YesNoAddonId"]
  pub const YES_NO_ADDON_ID_OFFSET: usize = 860;
  #[doc = "source-name: YesNoAddonId"]
  pub unsafe fn yes_no_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::YES_NO_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: YesNoAddonId"]
  pub unsafe fn set_yes_no_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::YES_NO_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: _gearItems"]
  pub const _GEAR_ITEMS_OFFSET: usize = 1272;
  #[doc = "source-name: _gearItems"]
  pub unsafe fn _gear_items(&self) -> [crate::native::client::ui::agent::agent_tryon_members::TryOnItem; 14] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GEAR_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _gearItems"]
  pub unsafe fn set__gear_items(
    &mut self,
    value: [crate::native::client::ui::agent::agent_tryon_members::TryOnItem; 14]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_GEAR_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
  #[doc = "source-name: _tryOnItems"]
  pub const _TRY_ON_ITEMS_OFFSET: usize = 880;
  #[doc = "source-name: _tryOnItems"]
  pub unsafe fn _try_on_items(&self) -> [crate::native::client::ui::agent::agent_tryon_members::TryOnItem; 14] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TRY_ON_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _tryOnItems"]
  pub unsafe fn set__try_on_items(
    &mut self,
    value: [crate::native::client::ui::agent::agent_tryon_members::TryOnItem; 14]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TRY_ON_ITEMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTryon {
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
impl AgentTryon {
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
impl AgentTryon {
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
impl AgentTryon {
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
impl AgentTryon {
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
impl crate::native::client::ui::agent::AgentTryon {
  /// source-name: TryOn
  /// Generated native callable for TryOn.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn try_on_b486360a64<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    opener_addon_id: u32,
    item_id: u32,
    stain0_id: u8,
    stain1_id: u8,
    glamour_item_id: u32,
    apply_company_crest: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b486360a640b>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u32, u32, u8, u8, u32, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          opener_addon_id,
          item_id,
          stain0_id,
          stain1_id,
          glamour_item_id,
          apply_company_crest
        )
      });
    }
  }
}