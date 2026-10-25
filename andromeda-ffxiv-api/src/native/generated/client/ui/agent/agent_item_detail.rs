// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentItemDetail {
  pub __storage: [u8; 544]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: AgentItemDetailBase"]
  pub const AGENT_ITEM_DETAIL_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AgentItemDetailBase"]
  pub unsafe fn agent_item_detail_base(&self) -> crate::native::client::ui::agent::AgentItemDetailBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_ITEM_DETAIL_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AgentItemDetailBase"]
  pub unsafe fn set_agent_item_detail_base(&mut self, value: crate::native::client::ui::agent::AgentItemDetailBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AGENT_ITEM_DETAIL_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: BuyQuantity"]
  pub const BUY_QUANTITY_OFFSET: usize = 292;
  #[doc = "source-name: BuyQuantity"]
  pub unsafe fn buy_quantity(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUY_QUANTITY_OFFSET).cast())
  }
  #[doc = "source-name: BuyQuantity"]
  pub unsafe fn set_buy_quantity(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BUY_QUANTITY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: DetailKind"]
  pub const DETAIL_KIND_OFFSET: usize = 280;
  #[doc = "source-name: DetailKind"]
  pub unsafe fn detail_kind(&self) -> crate::native::client::enums::DetailKind {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DETAIL_KIND_OFFSET).cast())
  }
  #[doc = "source-name: DetailKind"]
  pub unsafe fn set_detail_kind(&mut self, value: crate::native::client::enums::DetailKind) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DETAIL_KIND_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: Flag1"]
  pub const FLAG1_OFFSET: usize = 296;
  #[doc = "source-name: Flag1"]
  pub unsafe fn flag1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAG1_OFFSET).cast())
  }
  #[doc = "source-name: Flag1"]
  pub unsafe fn set_flag1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAG1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: Flag2"]
  pub const FLAG2_OFFSET: usize = 538;
  #[doc = "source-name: Flag2"]
  pub unsafe fn flag2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAG2_OFFSET).cast())
  }
  #[doc = "source-name: Flag2"]
  pub unsafe fn set_flag2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAG2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: Flag3"]
  pub const FLAG3_OFFSET: usize = 542;
  #[doc = "source-name: Flag3"]
  pub unsafe fn flag3(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAG3_OFFSET).cast())
  }
  #[doc = "source-name: Flag3"]
  pub unsafe fn set_flag3(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAG3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: Index"]
  pub const INDEX_OFFSET: usize = 288;
  #[doc = "source-name: Index"]
  pub unsafe fn index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INDEX_OFFSET).cast())
  }
  #[doc = "source-name: Index"]
  pub unsafe fn set_index(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: IsDirty"]
  pub const IS_DIRTY_OFFSET: usize = 540;
  #[doc = "source-name: IsDirty"]
  pub unsafe fn is_dirty(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_DIRTY_OFFSET).cast())
  }
  #[doc = "source-name: IsDirty"]
  pub unsafe fn set_is_dirty(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_DIRTY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: ItemCanBeHq"]
  pub const ITEM_CAN_BE_HQ_OFFSET: usize = 539;
  #[doc = "source-name: ItemCanBeHq"]
  pub unsafe fn item_can_be_hq(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_CAN_BE_HQ_OFFSET).cast())
  }
  #[doc = "source-name: ItemCanBeHq"]
  pub unsafe fn set_item_can_be_hq(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_CAN_BE_HQ_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: ItemId"]
  pub const ITEM_ID_OFFSET: usize = 312;
  #[doc = "source-name: ItemId"]
  pub unsafe fn item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: ItemId"]
  pub unsafe fn set_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: MaxStackSize"]
  pub const MAX_STACK_SIZE_OFFSET: usize = 308;
  #[doc = "source-name: MaxStackSize"]
  pub unsafe fn max_stack_size(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_STACK_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: MaxStackSize"]
  pub unsafe fn set_max_stack_size(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAX_STACK_SIZE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: NumberArray"]
  pub const NUMBER_ARRAY_OFFSET: usize = 264;
  #[doc = "source-name: NumberArray"]
  pub unsafe fn number_array(&self) -> *mut crate::native::component::gui::NumberArrayData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUMBER_ARRAY_OFFSET).cast())
  }
  #[doc = "source-name: NumberArray"]
  pub unsafe fn set_number_array(&mut self, value: *mut crate::native::component::gui::NumberArrayData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NUMBER_ARRAY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: RacingChocoboNameResolver"]
  pub const RACING_CHOCOBO_NAME_RESOLVER_OFFSET: usize = 80;
  #[doc = "source-name: RacingChocoboNameResolver"]
  pub unsafe fn racing_chocobo_name_resolver(&self) -> crate::native::client::game::event::RacingChocoboNameResolver {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RACING_CHOCOBO_NAME_RESOLVER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RacingChocoboNameResolver"]
  pub unsafe fn set_racing_chocobo_name_resolver(
    &mut self,
    value: crate::native::client::game::event::RacingChocoboNameResolver
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RACING_CHOCOBO_NAME_RESOLVER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: String1"]
  pub const STRING1_OFFSET: usize = 328;
  #[doc = "source-name: String1"]
  pub unsafe fn string1(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STRING1_OFFSET).cast())
  }
  #[doc = "source-name: String1"]
  pub unsafe fn set_string1(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STRING1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: String2"]
  pub const STRING2_OFFSET: usize = 432;
  #[doc = "source-name: String2"]
  pub unsafe fn string2(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STRING2_OFFSET).cast())
  }
  #[doc = "source-name: String2"]
  pub unsafe fn set_string2(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STRING2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: StringArray"]
  pub const STRING_ARRAY_OFFSET: usize = 272;
  #[doc = "source-name: StringArray"]
  pub unsafe fn string_array(&self) -> *mut crate::native::component::gui::StringArrayData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STRING_ARRAY_OFFSET).cast())
  }
  #[doc = "source-name: StringArray"]
  pub unsafe fn set_string_array(&mut self, value: *mut crate::native::component::gui::StringArrayData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STRING_ARRAY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: TypeOrId"]
  pub const TYPE_OR_ID_OFFSET: usize = 284;
  #[doc = "source-name: TypeOrId"]
  pub unsafe fn type_or_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE_OR_ID_OFFSET).cast())
  }
  #[doc = "source-name: TypeOrId"]
  pub unsafe fn set_type_or_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE_OR_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: Unk130Flags"]
  pub const UNK130_FLAGS_OFFSET: usize = 304;
  #[doc = "source-name: Unk130Flags"]
  pub unsafe fn unk130_flags(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK130_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Unk130Flags"]
  pub unsafe fn set_unk130_flags(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK130_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: Unk13C"]
  pub const UNK13C_OFFSET: usize = 316;
  #[doc = "source-name: Unk13C"]
  pub unsafe fn unk13c(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK13C_OFFSET).cast())
  }
  #[doc = "source-name: Unk13C"]
  pub unsafe fn set_unk13c(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK13C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: Unk140"]
  pub const UNK140_OFFSET: usize = 320;
  #[doc = "source-name: Unk140"]
  pub unsafe fn unk140(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK140_OFFSET).cast())
  }
  #[doc = "source-name: Unk140"]
  pub unsafe fn set_unk140(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK140_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: Unk218"]
  pub const UNK218_OFFSET: usize = 536;
  #[doc = "source-name: Unk218"]
  pub unsafe fn unk218(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK218_OFFSET).cast())
  }
  #[doc = "source-name: Unk218"]
  pub unsafe fn set_unk218(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK218_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: Unk219"]
  pub const UNK219_OFFSET: usize = 537;
  #[doc = "source-name: Unk219"]
  pub unsafe fn unk219(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK219_OFFSET).cast())
  }
  #[doc = "source-name: Unk219"]
  pub unsafe fn set_unk219(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK219_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: Unk21D"]
  pub const UNK21D_OFFSET: usize = 541;
  #[doc = "source-name: Unk21D"]
  pub unsafe fn unk21d(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK21D_OFFSET).cast())
  }
  #[doc = "source-name: Unk21D"]
  pub unsafe fn set_unk21d(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK21D_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: UpdateFlags"]
  pub const UPDATE_FLAGS_OFFSET: usize = 300;
  #[doc = "source-name: UpdateFlags"]
  pub unsafe fn update_flags(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: UpdateFlags"]
  pub unsafe fn set_update_flags(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UPDATE_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_item_detail_members::AgentItemDetailVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_item_detail_members::AgentItemDetailVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: AgentItemDetailBase.AddonId"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentItemDetailBase.AddonId"]
  pub unsafe fn base_agent_item_detail_base_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: AgentItemDetailBase.AgentInterface"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentItemDetailBase.AgentInterface"]
  pub unsafe fn base_agent_item_detail_base_agent_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::agent::AgentInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_AGENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: AgentItemDetailBase.OpenerEventInterface"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentItemDetailBase.OpenerEventInterface"]
  pub unsafe fn base_agent_item_detail_base_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: AgentItemDetailBase.UIModuleInterface"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentItemDetailBase.UIModuleInterface"]
  pub unsafe fn base_agent_item_detail_base_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemDetail {
  #[doc = "source-name: AgentItemDetailBase.VirtualTable"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentItemDetailBase.VirtualTable"]
  pub unsafe fn base_agent_item_detail_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_item_detail_base_members::AgentItemDetailBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentItemDetail {
  /// source-name: OnItemHovered
  /// Generated native callable for OnItemHovered.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn on_item_hovered_fbd140dc9d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_item: *mut *mut crate::native::client::game::InventoryItem,
    container: *mut crate::native::client::game::InventoryType,
    slot: *mut i16,
    item_id: u32,
    row_id_or_index: u32,
    item: *mut crate::native::client::game::InventoryItem
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fbd140dc9d35>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut *mut crate::native::client::game::InventoryItem,
        *mut crate::native::client::game::InventoryType,
        *mut i16,
        u32,
        u32,
        *mut crate::native::client::game::InventoryItem
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          out_item,
          container,
          slot,
          item_id,
          row_id_or_index,
          item
        )
      });
    }
  }
}