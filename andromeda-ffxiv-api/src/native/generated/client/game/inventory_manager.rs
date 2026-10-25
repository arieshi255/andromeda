// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InventoryManager {
  pub __storage: [u8; 14128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: EquippedItemsInventoryType"]
  pub const EQUIPPED_ITEMS_INVENTORY_TYPE_OFFSET: usize = 7696;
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
impl InventoryManager {
  #[doc = "source-name: GearsetId"]
  pub const GEARSET_ID_OFFSET: usize = 9280;
  #[doc = "source-name: GearsetId"]
  pub unsafe fn gearset_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GEARSET_ID_OFFSET).cast())
  }
  #[doc = "source-name: GearsetId"]
  pub unsafe fn set_gearset_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GEARSET_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: GearsetPortraitData"]
  pub const GEARSET_PORTRAIT_DATA_OFFSET: usize = 9216;
  #[doc = "source-name: GearsetPortraitData"]
  pub unsafe fn gearset_portrait_data(&self) -> crate::native::client::game::ui::BannerData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GEARSET_PORTRAIT_DATA_OFFSET).cast())
  }
  #[doc = "source-name: GearsetPortraitData"]
  pub unsafe fn set_gearset_portrait_data(&mut self, value: crate::native::client::game::ui::BannerData) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GEARSET_PORTRAIT_DATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: GearsetReplaceItemSelectYesNoAddonId"]
  pub const GEARSET_REPLACE_ITEM_SELECT_YES_NO_ADDON_ID_OFFSET: usize = 9272;
  #[doc = "source-name: GearsetReplaceItemSelectYesNoAddonId"]
  pub unsafe fn gearset_replace_item_select_yes_no_addon_id(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::GEARSET_REPLACE_ITEM_SELECT_YES_NO_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: GearsetReplaceItemSelectYesNoAddonId"]
  pub unsafe fn set_gearset_replace_item_select_yes_no_addon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GEARSET_REPLACE_ITEM_SELECT_YES_NO_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: Inventories"]
  pub const INVENTORIES_OFFSET: usize = 7688;
  #[doc = "source-name: Inventories"]
  pub unsafe fn inventories(&self) -> *mut crate::native::client::game::InventoryContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVENTORIES_OFFSET).cast())
  }
  #[doc = "source-name: Inventories"]
  pub unsafe fn set_inventories(&mut self, value: *mut crate::native::client::game::InventoryContainer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INVENTORIES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: ItemLevelInventoryType"]
  pub const ITEM_LEVEL_INVENTORY_TYPE_OFFSET: usize = 7696;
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
impl InventoryManager {
  #[doc = "source-name: NextContextId"]
  pub const NEXT_CONTEXT_ID_OFFSET: usize = 7680;
  #[doc = "source-name: NextContextId"]
  pub unsafe fn next_context_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEXT_CONTEXT_ID_OFFSET).cast())
  }
  #[doc = "source-name: NextContextId"]
  pub unsafe fn set_next_context_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NEXT_CONTEXT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: TradeIsSyncPending"]
  pub const TRADE_IS_SYNC_PENDING_OFFSET: usize = 8619;
  #[doc = "source-name: TradeIsSyncPending"]
  pub unsafe fn trade_is_sync_pending(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRADE_IS_SYNC_PENDING_OFFSET).cast())
  }
  #[doc = "source-name: TradeIsSyncPending"]
  pub unsafe fn set_trade_is_sync_pending(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TRADE_IS_SYNC_PENDING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: TradeLocalState"]
  pub const TRADE_LOCAL_STATE_OFFSET: usize = 8572;
  #[doc = "source-name: TradeLocalState"]
  pub unsafe fn trade_local_state(&self) -> crate::native::client::game::TradeState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRADE_LOCAL_STATE_OFFSET).cast())
  }
  #[doc = "source-name: TradeLocalState"]
  pub unsafe fn set_trade_local_state(&mut self, value: crate::native::client::game::TradeState) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TRADE_LOCAL_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: TradeLockedIn"]
  pub const TRADE_LOCKED_IN_OFFSET: usize = 8616;
  #[doc = "source-name: TradeLockedIn"]
  pub unsafe fn trade_locked_in(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRADE_LOCKED_IN_OFFSET).cast())
  }
  #[doc = "source-name: TradeLockedIn"]
  pub unsafe fn set_trade_locked_in(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TRADE_LOCKED_IN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: TradePartnerEntityId"]
  pub const TRADE_PARTNER_ENTITY_ID_OFFSET: usize = 8612;
  #[doc = "source-name: TradePartnerEntityId"]
  pub unsafe fn trade_partner_entity_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRADE_PARTNER_ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: TradePartnerEntityId"]
  pub unsafe fn set_trade_partner_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TRADE_PARTNER_ENTITY_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: TradeRemoteState"]
  pub const TRADE_REMOTE_STATE_OFFSET: usize = 8576;
  #[doc = "source-name: TradeRemoteState"]
  pub unsafe fn trade_remote_state(&self) -> crate::native::client::game::TradeState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRADE_REMOTE_STATE_OFFSET).cast())
  }
  #[doc = "source-name: TradeRemoteState"]
  pub unsafe fn set_trade_remote_state(&mut self, value: crate::native::client::game::TradeState) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TRADE_REMOTE_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: TradeUnk2178"]
  pub const TRADE_UNK2178_OFFSET: usize = 8568;
  #[doc = "source-name: TradeUnk2178"]
  pub unsafe fn trade_unk2178(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRADE_UNK2178_OFFSET).cast())
  }
  #[doc = "source-name: TradeUnk2178"]
  pub unsafe fn set_trade_unk2178(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TRADE_UNK2178_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: TradeWarnIfMovedTooFar"]
  pub const TRADE_WARN_IF_MOVED_TOO_FAR_OFFSET: usize = 8617;
  #[doc = "source-name: TradeWarnIfMovedTooFar"]
  pub unsafe fn trade_warn_if_moved_too_far(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TRADE_WARN_IF_MOVED_TOO_FAR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TradeWarnIfMovedTooFar"]
  pub unsafe fn set_trade_warn_if_moved_too_far(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TRADE_WARN_IF_MOVED_TOO_FAR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: UnkInventoryItem0"]
  pub const UNK_INVENTORY_ITEM0_OFFSET: usize = 13856;
  #[doc = "source-name: UnkInventoryItem0"]
  pub unsafe fn unk_inventory_item0(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_INVENTORY_ITEM0_OFFSET).cast())
  }
  #[doc = "source-name: UnkInventoryItem0"]
  pub unsafe fn set_unk_inventory_item0(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_INVENTORY_ITEM0_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: UnkInventoryItem1"]
  pub const UNK_INVENTORY_ITEM1_OFFSET: usize = 13928;
  #[doc = "source-name: UnkInventoryItem1"]
  pub unsafe fn unk_inventory_item1(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_INVENTORY_ITEM1_OFFSET).cast())
  }
  #[doc = "source-name: UnkInventoryItem1"]
  pub unsafe fn set_unk_inventory_item1(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_INVENTORY_ITEM1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: _pendingOperations"]
  pub const _PENDING_OPERATIONS_OFFSET: usize = 0;
  #[doc = "source-name: _pendingOperations"]
  pub unsafe fn _pending_operations(
    &self
  ) -> [crate::native::client::game::inventory_manager_members::InventoryOperation; 128] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PENDING_OPERATIONS_OFFSET).cast())
  }
  #[doc = "source-name: _pendingOperations"]
  pub unsafe fn set__pending_operations(
    &mut self,
    value: [crate::native::client::game::inventory_manager_members::InventoryOperation; 128]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PENDING_OPERATIONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: _retainerMarketPrices"]
  pub const _RETAINER_MARKET_PRICES_OFFSET: usize = 8632;
  #[doc = "source-name: _retainerMarketPrices"]
  pub unsafe fn _retainer_market_prices(&self) -> [u64; 20] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_RETAINER_MARKET_PRICES_OFFSET).cast())
  }
  #[doc = "source-name: _retainerMarketPrices"]
  pub unsafe fn set__retainer_market_prices(&mut self, value: [u64; 20]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_RETAINER_MARKET_PRICES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: _tradeItemsLocal"]
  pub const _TRADE_ITEMS_LOCAL_OFFSET: usize = 7704;
  #[doc = "source-name: _tradeItemsLocal"]
  pub unsafe fn _trade_items_local(&self) -> [crate::native::client::game::InventoryItem; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TRADE_ITEMS_LOCAL_OFFSET).cast())
  }
  #[doc = "source-name: _tradeItemsLocal"]
  pub unsafe fn set__trade_items_local(&mut self, value: [crate::native::client::game::InventoryItem; 6]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TRADE_ITEMS_LOCAL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: _tradeItemsRemote"]
  pub const _TRADE_ITEMS_REMOTE_OFFSET: usize = 8136;
  #[doc = "source-name: _tradeItemsRemote"]
  pub unsafe fn _trade_items_remote(&self) -> [crate::native::client::game::InventoryItem; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TRADE_ITEMS_REMOTE_OFFSET).cast())
  }
  #[doc = "source-name: _tradeItemsRemote"]
  pub unsafe fn set__trade_items_remote(&mut self, value: [crate::native::client::game::InventoryItem; 6]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TRADE_ITEMS_REMOTE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryManager {
  #[doc = "source-name: _tradePartnerName"]
  pub const _TRADE_PARTNER_NAME_OFFSET: usize = 8580;
  #[doc = "source-name: _tradePartnerName"]
  pub unsafe fn _trade_partner_name(&self) -> [u8; 32] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TRADE_PARTNER_NAME_OFFSET).cast())
  }
  #[doc = "source-name: _tradePartnerName"]
  pub unsafe fn set__trade_partner_name(&mut self, value: [u8; 32]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TRADE_PARTNER_NAME_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TradeState(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeState {
  #[doc = "source-name: Confirmed"]
  pub const CONFIRMED: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeState {
  #[doc = "source-name: LockedIn"]
  pub const LOCKED_IN: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeState {
  #[doc = "source-name: NotTrading"]
  pub const NOT_TRADING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeState {
  #[doc = "source-name: SelectingTradeGoods"]
  pub const SELECTING_TRADE_GOODS: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeState {
  #[doc = "source-name: TradeRequestPending"]
  pub const TRADE_REQUEST_PENDING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeState {
  #[doc = "source-name: WaitingForConfirmation"]
  pub const WAITING_FOR_CONFIRMATION: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeState {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: CanEquip
  /// Generated native callable for CanEquip.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn can_equip_8628b84d0c<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_id: u32,
    race: u8,
    sex: u8,
    level: u16,
    class_job_id: u8,
    grand_company: u8,
    pvp_rank: u8,
    item_row: *mut core::ffi::c_void
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8628b84d0c9a>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u32, u8, u8, u16, u8, u8, u8, *mut core::ffi::c_void) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          item_id,
          race,
          sex,
          level,
          class_job_id,
          grand_company,
          pvp_rank,
          item_row
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetAlliedSeals
  /// Generated native callable for GetAlliedSeals.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_allied_seals_75a2f2769b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_75a2f2769bb7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetCompanySeals
  /// Generated native callable for GetCompanySeals.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_company_seals_3e7e926d04<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    grandcompany_id: u8
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3e7e926d0459>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, grandcompany_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetEmptySlotsInBag
  /// Generated native callable for GetEmptySlotsInBag.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_empty_slots_in_bag_c684fef680<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c684fef6801b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetEquippedItemIdForSlot
  /// Generated native callable for GetEquippedItemIdForSlot.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_equipped_item_id_for_slot_a49e84d8b5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot_id: i32
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a49e84d8b53d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, slot_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetFreeCompanyGil
  /// Generated native callable for GetFreeCompanyGil.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_free_company_gil_a5afcdb38a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a5afcdb38af4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetGil
  /// Generated native callable for GetGil.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_gil_d7bb7bb682<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d7bb7bb682a3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetGoldSaucerCoin
  /// Generated native callable for GetGoldSaucerCoin.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_gold_saucer_coin_03ab3711f5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_03ab3711f5ba>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetInventoryItemCount
  /// Generated native callable for GetInventoryItemCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_inventory_item_count_2ca0c5a57c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_id: u32,
    is_hq: u8,
    check_equipped: u8,
    check_armory: u8,
    min_collectability: i16
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2ca0c5a57c36>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8, u8, u8, i16) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          item_id,
          is_hq,
          check_equipped,
          check_armory,
          min_collectability
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetLimitedTomestoneCount
  /// Generated native callable for GetLimitedTomestoneCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_limited_tomestone_count_be20416ec6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    a1: i32
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_be20416ec6c6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, a1) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetLimitedTomestoneWeeklyLimit
  /// Generated native callable for GetLimitedTomestoneWeeklyLimit.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_limited_tomestone_weekly_limit_4673c60ffc<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4673c60ffc94>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetMaxCompanySeals
  /// Generated native callable for GetMaxCompanySeals.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_max_company_seals_737b8e7b6e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    grandcompany_id: u8
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_737b8e7b6e8e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, grandcompany_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetPermittedGearsetCount
  /// Generated native callable for GetPermittedGearsetCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_permitted_gearset_count_094b06839e<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_094b06839e86>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetRetainerGil
  /// Generated native callable for GetRetainerGil.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_retainer_gil_dbec970e63<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dbec970e63e0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetRetainerMarketPrice
  /// Generated native callable for GetRetainerMarketPrice.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_retainer_market_price_ede9b1459f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot: i16
  ) -> Result<u64, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ede9b1459f3a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i16) -> u64 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, slot) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetSpecialItemId
  /// Generated native callable for GetSpecialItemId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_special_item_id_ab334a3ce6<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    switch_case: u8
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ab334a3ce68e>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u8) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(switch_case) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetTomestoneCount
  /// Generated native callable for GetTomestoneCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_tomestone_count_b4e9bcf1a8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    tomestone_item_id: u32
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b4e9bcf1a8b7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, tomestone_item_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: GetWolfMarks
  /// Generated native callable for GetWolfMarks.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_wolf_marks_7e37b43cd9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7e37b43cd94d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_07d8381eed<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_07d8381eed87>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: RefuseTrade
  /// Generated native callable for RefuseTrade.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn refuse_trade_d2b747cb5f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d2b747cb5fb0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: SendTradeRequest
  /// Generated native callable for SendTradeRequest.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn send_trade_request_41bba69779<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    entity_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_41bba697791b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, entity_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: SetRetainerMarketPrice
  /// Generated native callable for SetRetainerMarketPrice.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_retainer_market_price_a7f84442b7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot: i16,
    price: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a7f84442b75a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i16, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, slot, price) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::InventoryManager {
  /// source-name: SetTradeGilAmount
  /// Generated native callable for SetTradeGilAmount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_trade_gil_amount_055fca2f65<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    amount: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_055fca2f65f9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, amount) });
    }
  }
}