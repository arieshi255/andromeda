// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentProxy {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentProxy {
  #[doc = "source-name: AddonId"]
  pub const ADDON_ID_OFFSET: usize = 24;
  #[doc = "source-name: AddonId"]
  pub unsafe fn addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: AddonId"]
  pub unsafe fn set_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentProxy {
  #[doc = "source-name: AtkEventInterface"]
  pub const ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn atk_event_interface(
    &self
  ) -> crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn set_atk_event_interface(
    &mut self,
    value: crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentProxy {
  #[doc = "source-name: Handler"]
  pub const HANDLER_OFFSET: usize = 16;
  #[doc = "source-name: Handler"]
  pub unsafe fn handler(&self) -> *mut crate::native::client::game::event::ShopEventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: Handler"]
  pub unsafe fn set_handler(&mut self, value: *mut crate::native::client::game::event::ShopEventHandler) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HANDLER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentProxy {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::shop_event_handler_members::agent_proxy_members::AgentProxyVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::shop_event_handler_members::agent_proxy_members::AgentProxyVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentProxy {
  #[doc = "source-name: AtkEventInterface.VirtualTable"]
  pub const BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface.VirtualTable"]  pub unsafe fn base_atk_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_module_interface_members::atk_event_interface_members::AtkEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BuybackItem {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Quantity"]
  pub quantity: i32,
  #[doc = "source-name: Price"]
  pub price: i32,
  #[doc = "source-name: NumOwned"]
  pub num_owned: i32,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::game::inventory_item_members::ItemFlags,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: ItemName"]
  pub item_name: crate::native::client::system::string::Utf8String,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: CategoryIcon"]
  pub category_icon: u32,
  #[doc = "source-name: ShopId"]
  pub shop_id: u32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: CrafterContentId"]
  pub crafter_content_id: u64,
  #[doc = "source-name: _materia"]
  pub _materia: [u16; 5],
  #[doc = "source-name: _materiaGrades"]
  pub _materia_grades: [u8; 5],
  pub __pad_3: [u8; 1],
  #[doc = "source-name: Condition"]
  pub condition: u16,
  #[doc = "source-name: Spiritbond"]
  pub spiritbond: u16,
  #[doc = "source-name: _stains"]
  pub _stains: [u8; 2],
  pub __pad_4: [u8; 2],
  #[doc = "source-name: GlamourId"]
  pub glamour_id: u32,
  #[doc = "source-name: IsUnique"]
  pub is_unique: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShopItem {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: PriceBuy"]
  pub price_buy: i32,
  #[doc = "source-name: PriceSell"]
  pub price_sell: i32,
  #[doc = "source-name: NumOwned"]
  pub num_owned: i32,
  #[doc = "source-name: StackSize"]
  pub stack_size: i32,
  #[doc = "source-name: IsUnique"]
  pub is_unique: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: CategoryIcon"]
  pub category_icon: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: ItemName"]
  pub item_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: IsHQ"]
  pub is_hq: u8,
  pub __pad_2: [u8; 3],
  #[doc = "source-name: QuestRequired1"]
  pub quest_required1: u32,
  #[doc = "source-name: QuestRequired2"]
  pub quest_required2: u32,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: SubRowId"]
  pub sub_row_id: u32,
  #[doc = "source-name: CategoryOrderMajor"]
  pub category_order_major: u8,
  #[doc = "source-name: CategoryOrderMinor"]
  pub category_order_minor: u8,
  pub __pad_4: [u8; 2],
  #[doc = "source-name: SubcategorySort"]
  pub subcategory_sort: i32,
  #[doc = "source-name: StateRequired"]
  pub state_required: u16,
  #[doc = "source-name: PatchAdded"]
  pub patch_added: u16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct YesNoProxy {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl YesNoProxy {
  #[doc = "source-name: AddonId"]
  pub const ADDON_ID_OFFSET: usize = 24;
  #[doc = "source-name: AddonId"]
  pub unsafe fn addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: AddonId"]
  pub unsafe fn set_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl YesNoProxy {
  #[doc = "source-name: AtkEventInterface"]
  pub const ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn atk_event_interface(
    &self
  ) -> crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn set_atk_event_interface(
    &mut self,
    value: crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl YesNoProxy {
  #[doc = "source-name: Handler"]
  pub const HANDLER_OFFSET: usize = 16;
  #[doc = "source-name: Handler"]
  pub unsafe fn handler(&self) -> *mut crate::native::client::game::event::ShopEventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: Handler"]
  pub unsafe fn set_handler(&mut self, value: *mut crate::native::client::game::event::ShopEventHandler) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HANDLER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl YesNoProxy {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::shop_event_handler_members::yes_no_proxy_members::YesNoProxyVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::shop_event_handler_members::yes_no_proxy_members::YesNoProxyVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl YesNoProxy {
  #[doc = "source-name: AtkEventInterface.VirtualTable"]
  pub const BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface.VirtualTable"]  pub unsafe fn base_atk_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_module_interface_members::atk_event_interface_members::AtkEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::shop_event_handler_members::AgentProxy {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_956ab3c1ce<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_956ab3c1ceec>()?;
    __andromeda_prepared.revalidate(context)
  }
}