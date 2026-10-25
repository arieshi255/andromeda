// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemFinderModule {
  pub __storage: [u8; 6672]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: CabinetState"]
  pub const CABINET_STATE_OFFSET: usize = 169;
  #[doc = "source-name: CabinetState"]
  pub unsafe fn cabinet_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CABINET_STATE_OFFSET).cast())
  }
  #[doc = "source-name: CabinetState"]
  pub unsafe fn set_cabinet_state(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CABINET_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: IsGlamourDresserCached"]
  pub const IS_GLAMOUR_DRESSER_CACHED_OFFSET: usize = 172;
  #[doc = "source-name: IsGlamourDresserCached"]
  pub unsafe fn is_glamour_dresser_cached(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_GLAMOUR_DRESSER_CACHED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsGlamourDresserCached"]
  pub unsafe fn set_is_glamour_dresser_cached(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_GLAMOUR_DRESSER_CACHED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: IsRequestUnfulfilled"]
  pub const IS_REQUEST_UNFULFILLED_OFFSET: usize = 168;
  #[doc = "source-name: IsRequestUnfulfilled"]
  pub unsafe fn is_request_unfulfilled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_REQUEST_UNFULFILLED_OFFSET).cast())
  }
  #[doc = "source-name: IsRequestUnfulfilled"]
  pub unsafe fn set_is_request_unfulfilled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_REQUEST_UNFULFILLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: IsRetainerManagerReady"]
  pub const IS_RETAINER_MANAGER_READY_OFFSET: usize = 170;
  #[doc = "source-name: IsRetainerManagerReady"]
  pub unsafe fn is_retainer_manager_ready(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_RETAINER_MANAGER_READY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsRetainerManagerReady"]
  pub unsafe fn set_is_retainer_manager_ready(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_RETAINER_MANAGER_READY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: IsSaddleBagCached"]
  pub const IS_SADDLE_BAG_CACHED_OFFSET: usize = 171;
  #[doc = "source-name: IsSaddleBagCached"]
  pub unsafe fn is_saddle_bag_cached(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_SADDLE_BAG_CACHED_OFFSET).cast())
  }
  #[doc = "source-name: IsSaddleBagCached"]
  pub unsafe fn set_is_saddle_bag_cached(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_SADDLE_BAG_CACHED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: Result"]
  pub const RESULT_OFFSET: usize = 6360;
  #[doc = "source-name: Result"]
  pub unsafe fn result(&self) -> *mut crate::native::client::ui::misc::ItemFinderModuleResult {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESULT_OFFSET).cast())
  }
  #[doc = "source-name: Result"]
  pub unsafe fn set_result(&mut self, value: *mut crate::native::client::ui::misc::ItemFinderModuleResult) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RESULT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: RetainerInventories"]
  pub const RETAINER_INVENTORIES_OFFSET: usize = 192;
  #[doc = "source-name: RetainerInventories"]
  pub unsafe fn retainer_inventories(&self) -> crate::native::std::StdMap__ulong__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_misc_itemfinderretainerinventory{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RETAINER_INVENTORIES_OFFSET).cast())
  }
  #[doc = "source-name: RetainerInventories"]
  pub unsafe fn set_retainer_inventories(
    &mut self,
    value: crate::native::std::StdMap__ulong__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_misc_itemfinderretainerinventory
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RETAINER_INVENTORIES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: ShouldResetInvalid"]
  pub const SHOULD_RESET_INVALID_OFFSET: usize = 173;
  #[doc = "source-name: ShouldResetInvalid"]
  pub unsafe fn should_reset_invalid(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOULD_RESET_INVALID_OFFSET).cast())
  }
  #[doc = "source-name: ShouldResetInvalid"]
  pub unsafe fn set_should_reset_invalid(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOULD_RESET_INVALID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UnkA6"]
  pub const UNK_A6_OFFSET: usize = 174;
  #[doc = "source-name: UnkA6"]
  pub unsafe fn unk_a6(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_A6_OFFSET).cast())
  }
  #[doc = "source-name: UnkA6"]
  pub unsafe fn set_unk_a6(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_A6_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UnkA7"]
  pub const UNK_A7_OFFSET: usize = 175;
  #[doc = "source-name: UnkA7"]
  pub unsafe fn unk_a7(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_A7_OFFSET).cast())
  }
  #[doc = "source-name: UnkA7"]
  pub unsafe fn set_unk_a7(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_A7_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UpdatedRetainerIds"]
  pub const UPDATED_RETAINER_IDS_OFFSET: usize = 176;
  #[doc = "source-name: UpdatedRetainerIds"]
  pub unsafe fn updated_retainer_ids(&self) -> crate::native::std::StdList__ulong {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATED_RETAINER_IDS_OFFSET).cast())
  }
  #[doc = "source-name: UpdatedRetainerIds"]
  pub unsafe fn set_updated_retainer_ids(&mut self, value: crate::native::std::StdList__ulong) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::UPDATED_RETAINER_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UserFileEvent"]
  pub const USER_FILE_EVENT_OFFSET: usize = 0;
  #[doc = "source-name: UserFileEvent"]
  pub unsafe fn user_file_event(&self) -> crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USER_FILE_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: UserFileEvent"]
  pub unsafe fn set_user_file_event(
    &mut self,
    value: crate::native::client::ui::misc::user_file_manager_members::UserFileEvent
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::USER_FILE_EVENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::misc::item_finder_module_members::ItemFinderModuleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::misc::item_finder_module_members::ItemFinderModuleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: _cabinetItemUnlockBits"]
  pub const _CABINET_ITEM_UNLOCK_BITS_OFFSET: usize = 5848;
  #[doc = "source-name: _cabinetItemUnlockBits"]
  pub unsafe fn _cabinet_item_unlock_bits(&self) -> [u32; 125] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_CABINET_ITEM_UNLOCK_BITS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _cabinetItemUnlockBits"]
  pub unsafe fn set__cabinet_item_unlock_bits(&mut self, value: [u32; 125]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_CABINET_ITEM_UNLOCK_BITS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: _glamourDresserItemIds"]
  pub const _GLAMOUR_DRESSER_ITEM_IDS_OFFSET: usize = 1048;
  #[doc = "source-name: _glamourDresserItemIds"]
  pub unsafe fn _glamour_dresser_item_ids(&self) -> [u32; 800] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_GLAMOUR_DRESSER_ITEM_IDS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _glamourDresserItemIds"]
  pub unsafe fn set__glamour_dresser_item_ids(&mut self, value: [u32; 800]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_GLAMOUR_DRESSER_ITEM_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: _glamourDresserItemSetUnlockBits"]
  pub const _GLAMOUR_DRESSER_ITEM_SET_UNLOCK_BITS_OFFSET: usize = 4248;
  #[doc = "source-name: _glamourDresserItemSetUnlockBits"]
  pub unsafe fn _glamour_dresser_item_set_unlock_bits(&self) -> [u16; 800] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_GLAMOUR_DRESSER_ITEM_SET_UNLOCK_BITS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _glamourDresserItemSetUnlockBits"]
  pub unsafe fn set__glamour_dresser_item_set_unlock_bits(&mut self, value: [u16; 800]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_GLAMOUR_DRESSER_ITEM_SET_UNLOCK_BITS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: _premiumSaddleBagItemCount"]
  pub const _PREMIUM_SADDLE_BAG_ITEM_COUNT_OFFSET: usize = 908;
  #[doc = "source-name: _premiumSaddleBagItemCount"]
  pub unsafe fn _premium_saddle_bag_item_count(&self) -> [u16; 70] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_PREMIUM_SADDLE_BAG_ITEM_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _premiumSaddleBagItemCount"]
  pub unsafe fn set__premium_saddle_bag_item_count(&mut self, value: [u16; 70]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_PREMIUM_SADDLE_BAG_ITEM_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: _premiumSaddleBagItemIds"]
  pub const _PREMIUM_SADDLE_BAG_ITEM_IDS_OFFSET: usize = 488;
  #[doc = "source-name: _premiumSaddleBagItemIds"]
  pub unsafe fn _premium_saddle_bag_item_ids(&self) -> [u32; 70] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_PREMIUM_SADDLE_BAG_ITEM_IDS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _premiumSaddleBagItemIds"]
  pub unsafe fn set__premium_saddle_bag_item_ids(&mut self, value: [u32; 70]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_PREMIUM_SADDLE_BAG_ITEM_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: _requestItemIds"]
  pub const _REQUEST_ITEM_IDS_OFFSET: usize = 72;
  #[doc = "source-name: _requestItemIds"]
  pub unsafe fn _request_item_ids(&self) -> [u32; 24] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_REQUEST_ITEM_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _requestItemIds"]
  pub unsafe fn set__request_item_ids(&mut self, value: [u32; 24]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_REQUEST_ITEM_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: _saddleBagItemCount"]
  pub const _SADDLE_BAG_ITEM_COUNT_OFFSET: usize = 768;
  #[doc = "source-name: _saddleBagItemCount"]
  pub unsafe fn _saddle_bag_item_count(&self) -> [u16; 70] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SADDLE_BAG_ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: _saddleBagItemCount"]
  pub unsafe fn set__saddle_bag_item_count(&mut self, value: [u16; 70]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_SADDLE_BAG_ITEM_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: _saddleBagItemIds"]
  pub const _SADDLE_BAG_ITEM_IDS_OFFSET: usize = 208;
  #[doc = "source-name: _saddleBagItemIds"]
  pub unsafe fn _saddle_bag_item_ids(&self) -> [u32; 70] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SADDLE_BAG_ITEM_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _saddleBagItemIds"]
  pub unsafe fn set__saddle_bag_item_ids(&mut self, value: [u32; 70]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_SADDLE_BAG_ITEM_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UserFileEvent.CharacterContentId"]
  pub const BASE_USER_FILE_EVENT_CHARACTER_CONTENT_ID_OFFSET: usize = 8;
  #[doc = "source-name: UserFileEvent.CharacterContentId"]
  pub unsafe fn base_user_file_event_character_content_id_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_CHARACTER_CONTENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UserFileEvent.HasChanges"]
  pub const BASE_USER_FILE_EVENT_HAS_CHANGES_OFFSET: usize = 68;
  #[doc = "source-name: UserFileEvent.HasChanges"]
  pub unsafe fn base_user_file_event_has_changes_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_HAS_CHANGES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UserFileEvent.IsSavePending"]
  pub const BASE_USER_FILE_EVENT_IS_SAVE_PENDING_OFFSET: usize = 69;
  #[doc = "source-name: UserFileEvent.IsSavePending"]
  pub unsafe fn base_user_file_event_is_save_pending_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_IS_SAVE_PENDING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UserFileEvent.IsVirtual"]
  pub const BASE_USER_FILE_EVENT_IS_VIRTUAL_OFFSET: usize = 70;
  #[doc = "source-name: UserFileEvent.IsVirtual"]
  pub unsafe fn base_user_file_event_is_virtual_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_IS_VIRTUAL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UserFileEvent.TempDataBytesWritten"]
  pub const BASE_USER_FILE_EVENT_TEMP_DATA_BYTES_WRITTEN_OFFSET: usize = 32;
  #[doc = "source-name: UserFileEvent.TempDataBytesWritten"]
  pub unsafe fn base_user_file_event_temp_data_bytes_written_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_TEMP_DATA_BYTES_WRITTEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UserFileEvent.TempDataPtr"]
  pub const BASE_USER_FILE_EVENT_TEMP_DATA_PTR_OFFSET: usize = 24;
  #[doc = "source-name: UserFileEvent.TempDataPtr"]
  pub unsafe fn base_user_file_event_temp_data_ptr_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_TEMP_DATA_PTR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UserFileEvent.Unk3C"]
  pub const BASE_USER_FILE_EVENT_UNK3C_OFFSET: usize = 60;
  #[doc = "source-name: UserFileEvent.Unk3C"]
  pub unsafe fn base_user_file_event_unk3c_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_UNK3C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UserFileEvent.Unk40"]
  pub const BASE_USER_FILE_EVENT_UNK40_OFFSET: usize = 64;
  #[doc = "source-name: UserFileEvent.Unk40"]
  pub unsafe fn base_user_file_event_unk40_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_UNK40_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UserFileEvent.UserFileManager"]
  pub const BASE_USER_FILE_EVENT_USER_FILE_MANAGER_OFFSET: usize = 16;
  #[doc = "source-name: UserFileEvent.UserFileManager"]
  pub unsafe fn base_user_file_event_user_file_manager_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_USER_FILE_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UserFileEvent.VirtualTable"]
  pub const BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: UserFileEvent.VirtualTable"]  pub unsafe fn base_user_file_event_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::misc::user_file_manager_members::user_file_event_members::UserFileEventVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModule {
  #[doc = "source-name: UserFileEvent._fileName"]
  pub const BASE_USER_FILE_EVENT__FILE_NAME_OFFSET: usize = 48;
  #[doc = "source-name: UserFileEvent._fileName"]
  pub unsafe fn base_user_file_event__file_name_ptr(&self) -> *const [u8; 12] {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT__FILE_NAME_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemFinderModuleResult {
  #[doc = "source-name: ItemName"]
  pub item_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ItemNameHQ"]
  pub item_name_hq: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ItemNameCollectible"]
  pub item_name_collectible: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: EquipmentSlot"]
  pub equipment_slot: i32,
  #[doc = "source-name: ArmouryChestCategory"]
  pub armoury_chest_category: i32,
  #[doc = "source-name: ArmouryChestCount"]
  pub armoury_chest_count: i32,
  #[doc = "source-name: CrystalsCount"]
  pub crystals_count: i32,
  #[doc = "source-name: InventoryPage1Count"]
  pub inventory_page1_count: i32,
  #[doc = "source-name: InventoryPage2Count"]
  pub inventory_page2_count: i32,
  #[doc = "source-name: InventoryPage3Count"]
  pub inventory_page3_count: i32,
  #[doc = "source-name: InventoryPage4Count"]
  pub inventory_page4_count: i32,
  #[doc = "source-name: ArmoireCount"]
  pub armoire_count: i32,
  #[doc = "source-name: SaddleBagPage1Count"]
  pub saddle_bag_page1_count: i32,
  #[doc = "source-name: SaddleBagPage2Count"]
  pub saddle_bag_page2_count: i32,
  #[doc = "source-name: PremiumSaddleBagPage1Count"]
  pub premium_saddle_bag_page1_count: i32,
  #[doc = "source-name: PremiumSaddleBagPage2Count"]
  pub premium_saddle_bag_page2_count: i32,
  #[doc = "source-name: GlamourDresserCount"]
  pub glamour_dresser_count: i32,
  #[doc = "source-name: EquipmentSlotHQ"]
  pub equipment_slot_hq: i32,
  #[doc = "source-name: ArmouryChestCategoryHQ"]
  pub armoury_chest_category_hq: i32,
  #[doc = "source-name: ArmouryChestCountHQ"]
  pub armoury_chest_count_hq: i32,
  #[doc = "source-name: CrystalsCountHQ"]
  pub crystals_count_hq: i32,
  #[doc = "source-name: InventoryPage1CountHQ"]
  pub inventory_page1_count_hq: i32,
  #[doc = "source-name: InventoryPage2CountHQ"]
  pub inventory_page2_count_hq: i32,
  #[doc = "source-name: InventoryPage3CountHQ"]
  pub inventory_page3_count_hq: i32,
  #[doc = "source-name: InventoryPage4CountHQ"]
  pub inventory_page4_count_hq: i32,
  #[doc = "source-name: ArmoireCountHQ"]
  pub armoire_count_hq: i32,
  #[doc = "source-name: SaddleBagPage1CountHQ"]
  pub saddle_bag_page1_count_hq: i32,
  #[doc = "source-name: SaddleBagPage2CountHQ"]
  pub saddle_bag_page2_count_hq: i32,
  #[doc = "source-name: PremiumSaddleBagPage1CountHQ"]
  pub premium_saddle_bag_page1_count_hq: i32,
  #[doc = "source-name: PremiumSaddleBagPage2CountHQ"]
  pub premium_saddle_bag_page2_count_hq: i32,
  #[doc = "source-name: GlamourDresserCountHQ"]
  pub glamour_dresser_count_hq: i32,
  #[doc = "source-name: EquipmentSlotCollectible"]
  pub equipment_slot_collectible: i32,
  #[doc = "source-name: ArmouryChestCategoryCollectible"]
  pub armoury_chest_category_collectible: i32,
  #[doc = "source-name: ArmouryChestCountCollectible"]
  pub armoury_chest_count_collectible: i32,
  #[doc = "source-name: CrystalsCountCollectible"]
  pub crystals_count_collectible: i32,
  #[doc = "source-name: InventoryPage1CountCollectible"]
  pub inventory_page1_count_collectible: i32,
  #[doc = "source-name: InventoryPage2CountCollectible"]
  pub inventory_page2_count_collectible: i32,
  #[doc = "source-name: InventoryPage3CountCollectible"]
  pub inventory_page3_count_collectible: i32,
  #[doc = "source-name: InventoryPage4CountCollectible"]
  pub inventory_page4_count_collectible: i32,
  #[doc = "source-name: ArmoireCountCollectible"]
  pub armoire_count_collectible: i32,
  #[doc = "source-name: SaddleBagPage1CountCollectible"]
  pub saddle_bag_page1_count_collectible: i32,
  #[doc = "source-name: SaddleBagPage2CountCollectible"]
  pub saddle_bag_page2_count_collectible: i32,
  #[doc = "source-name: PremiumSaddleBagPage1CountCollectible"]
  pub premium_saddle_bag_page1_count_collectible: i32,
  #[doc = "source-name: PremiumSaddleBagPage2CountCollectible"]
  pub premium_saddle_bag_page2_count_collectible: i32,
  #[doc = "source-name: GlamourDresserCountCollectible"]
  pub glamour_dresser_count_collectible: i32,
  #[doc = "source-name: Retainer"]
  pub retainer: *mut *mut crate::native::client::ui::misc::ItemFinderModuleRetainerResult,
  #[doc = "source-name: RetainerCount"]
  pub retainer_count: i64,
  #[doc = "source-name: ShowHQCount"]
  pub show_hq_count: u8,
  #[doc = "source-name: Unk1F1"]
  pub unk1f1: u8,
  #[doc = "source-name: ShowCollectibleCount"]
  pub show_collectible_count: u8,
  #[doc = "source-name: Unk1F3"]
  pub unk1f3: u8,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct ItemFinderModuleRetainerResult {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResult {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ItemFinderModuleRetainerResultBytes {
  pub __storage: [u8; 124]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  pub const SOURCE_EXTENT: usize = 124;
  pub const SOURCE_STRIDE: usize = 124;
  pub fn from_slice(bytes: &[u8]) -> Option<Self> {
    let source = bytes.get(..Self::SOURCE_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_EXTENT]
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
  pub fn as_bytes_mut(&mut self) -> &mut [u8] {
    &mut self.__storage
  }
  pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> {
    let start = index.checked_mul(Self::SOURCE_STRIDE)?;
    Self::from_slice(bytes.get(start..)?)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: CrystalsCount"]
  pub const CRYSTALS_COUNT_OFFSET: usize = 44;
  #[doc = "source-name: CrystalsCount"]
  pub fn crystals_count(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::CRYSTALS_COUNT_OFFSET..Self::CRYSTALS_COUNT_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CrystalsCount"]
  pub fn set_crystals_count(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CRYSTALS_COUNT_OFFSET..Self::CRYSTALS_COUNT_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: CrystalsCountCollectible"]
  pub const CRYSTALS_COUNT_COLLECTIBLE_OFFSET: usize = 100;
  #[doc = "source-name: CrystalsCountCollectible"]
  pub fn crystals_count_collectible(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::CRYSTALS_COUNT_COLLECTIBLE_OFFSET..Self::CRYSTALS_COUNT_COLLECTIBLE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CrystalsCountCollectible"]
  pub fn set_crystals_count_collectible(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CRYSTALS_COUNT_COLLECTIBLE_OFFSET..Self::CRYSTALS_COUNT_COLLECTIBLE_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: CrystalsCountHQ"]
  pub const CRYSTALS_COUNT_HQ_OFFSET: usize = 72;
  #[doc = "source-name: CrystalsCountHQ"]
  pub fn crystals_count_hq(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::CRYSTALS_COUNT_HQ_OFFSET..Self::CRYSTALS_COUNT_HQ_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CrystalsCountHQ"]
  pub fn set_crystals_count_hq(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CRYSTALS_COUNT_HQ_OFFSET..Self::CRYSTALS_COUNT_HQ_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: EquipmentSlot"]
  pub const EQUIPMENT_SLOT_OFFSET: usize = 40;
  #[doc = "source-name: EquipmentSlot"]
  pub fn equipment_slot(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::EQUIPMENT_SLOT_OFFSET..Self::EQUIPMENT_SLOT_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: EquipmentSlot"]
  pub fn set_equipment_slot(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::EQUIPMENT_SLOT_OFFSET..Self::EQUIPMENT_SLOT_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: EquipmentSlotCollectible"]
  pub const EQUIPMENT_SLOT_COLLECTIBLE_OFFSET: usize = 96;
  #[doc = "source-name: EquipmentSlotCollectible"]
  pub fn equipment_slot_collectible(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::EQUIPMENT_SLOT_COLLECTIBLE_OFFSET..Self::EQUIPMENT_SLOT_COLLECTIBLE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: EquipmentSlotCollectible"]
  pub fn set_equipment_slot_collectible(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::EQUIPMENT_SLOT_COLLECTIBLE_OFFSET..Self::EQUIPMENT_SLOT_COLLECTIBLE_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: EquipmentSlotHQ"]
  pub const EQUIPMENT_SLOT_HQ_OFFSET: usize = 68;
  #[doc = "source-name: EquipmentSlotHQ"]
  pub fn equipment_slot_hq(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::EQUIPMENT_SLOT_HQ_OFFSET..Self::EQUIPMENT_SLOT_HQ_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: EquipmentSlotHQ"]
  pub fn set_equipment_slot_hq(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::EQUIPMENT_SLOT_HQ_OFFSET..Self::EQUIPMENT_SLOT_HQ_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Next"]
  pub const NEXT_OFFSET: usize = 0;
  #[doc = "source-name: Next"]
  pub fn next(&self) -> Option<*mut crate::native::client::ui::misc::ItemFinderModuleRetainerResult> {
    let bytes = self.__storage.get(Self::NEXT_OFFSET..Self::NEXT_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Next"]
  pub fn set_next(&mut self, value: *mut crate::native::client::ui::misc::ItemFinderModuleRetainerResult) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::NEXT_OFFSET..Self::NEXT_OFFSET + 8) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page1Count"]
  pub const PAGE1_COUNT_OFFSET: usize = 48;
  #[doc = "source-name: Page1Count"]
  pub fn page1_count(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE1_COUNT_OFFSET..Self::PAGE1_COUNT_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page1Count"]
  pub fn set_page1_count(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE1_COUNT_OFFSET..Self::PAGE1_COUNT_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page1CountCollectible"]
  pub const PAGE1_COUNT_COLLECTIBLE_OFFSET: usize = 104;
  #[doc = "source-name: Page1CountCollectible"]
  pub fn page1_count_collectible(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE1_COUNT_COLLECTIBLE_OFFSET..Self::PAGE1_COUNT_COLLECTIBLE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page1CountCollectible"]
  pub fn set_page1_count_collectible(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE1_COUNT_COLLECTIBLE_OFFSET..Self::PAGE1_COUNT_COLLECTIBLE_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page1CountHQ"]
  pub const PAGE1_COUNT_HQ_OFFSET: usize = 76;
  #[doc = "source-name: Page1CountHQ"]
  pub fn page1_count_hq(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE1_COUNT_HQ_OFFSET..Self::PAGE1_COUNT_HQ_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page1CountHQ"]
  pub fn set_page1_count_hq(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE1_COUNT_HQ_OFFSET..Self::PAGE1_COUNT_HQ_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page2Count"]
  pub const PAGE2_COUNT_OFFSET: usize = 52;
  #[doc = "source-name: Page2Count"]
  pub fn page2_count(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE2_COUNT_OFFSET..Self::PAGE2_COUNT_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page2Count"]
  pub fn set_page2_count(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE2_COUNT_OFFSET..Self::PAGE2_COUNT_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page2CountCollectible"]
  pub const PAGE2_COUNT_COLLECTIBLE_OFFSET: usize = 108;
  #[doc = "source-name: Page2CountCollectible"]
  pub fn page2_count_collectible(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE2_COUNT_COLLECTIBLE_OFFSET..Self::PAGE2_COUNT_COLLECTIBLE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page2CountCollectible"]
  pub fn set_page2_count_collectible(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE2_COUNT_COLLECTIBLE_OFFSET..Self::PAGE2_COUNT_COLLECTIBLE_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page2CountHQ"]
  pub const PAGE2_COUNT_HQ_OFFSET: usize = 80;
  #[doc = "source-name: Page2CountHQ"]
  pub fn page2_count_hq(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE2_COUNT_HQ_OFFSET..Self::PAGE2_COUNT_HQ_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page2CountHQ"]
  pub fn set_page2_count_hq(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE2_COUNT_HQ_OFFSET..Self::PAGE2_COUNT_HQ_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page3Count"]
  pub const PAGE3_COUNT_OFFSET: usize = 56;
  #[doc = "source-name: Page3Count"]
  pub fn page3_count(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE3_COUNT_OFFSET..Self::PAGE3_COUNT_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page3Count"]
  pub fn set_page3_count(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE3_COUNT_OFFSET..Self::PAGE3_COUNT_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page3CountCollectible"]
  pub const PAGE3_COUNT_COLLECTIBLE_OFFSET: usize = 112;
  #[doc = "source-name: Page3CountCollectible"]
  pub fn page3_count_collectible(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE3_COUNT_COLLECTIBLE_OFFSET..Self::PAGE3_COUNT_COLLECTIBLE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page3CountCollectible"]
  pub fn set_page3_count_collectible(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE3_COUNT_COLLECTIBLE_OFFSET..Self::PAGE3_COUNT_COLLECTIBLE_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page3CountHQ"]
  pub const PAGE3_COUNT_HQ_OFFSET: usize = 84;
  #[doc = "source-name: Page3CountHQ"]
  pub fn page3_count_hq(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE3_COUNT_HQ_OFFSET..Self::PAGE3_COUNT_HQ_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page3CountHQ"]
  pub fn set_page3_count_hq(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE3_COUNT_HQ_OFFSET..Self::PAGE3_COUNT_HQ_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page4Count"]
  pub const PAGE4_COUNT_OFFSET: usize = 60;
  #[doc = "source-name: Page4Count"]
  pub fn page4_count(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE4_COUNT_OFFSET..Self::PAGE4_COUNT_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page4Count"]
  pub fn set_page4_count(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE4_COUNT_OFFSET..Self::PAGE4_COUNT_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page4CountCollectible"]
  pub const PAGE4_COUNT_COLLECTIBLE_OFFSET: usize = 116;
  #[doc = "source-name: Page4CountCollectible"]
  pub fn page4_count_collectible(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE4_COUNT_COLLECTIBLE_OFFSET..Self::PAGE4_COUNT_COLLECTIBLE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page4CountCollectible"]
  pub fn set_page4_count_collectible(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE4_COUNT_COLLECTIBLE_OFFSET..Self::PAGE4_COUNT_COLLECTIBLE_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page4CountHQ"]
  pub const PAGE4_COUNT_HQ_OFFSET: usize = 88;
  #[doc = "source-name: Page4CountHQ"]
  pub fn page4_count_hq(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE4_COUNT_HQ_OFFSET..Self::PAGE4_COUNT_HQ_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page4CountHQ"]
  pub fn set_page4_count_hq(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE4_COUNT_HQ_OFFSET..Self::PAGE4_COUNT_HQ_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page5Count"]
  pub const PAGE5_COUNT_OFFSET: usize = 64;
  #[doc = "source-name: Page5Count"]
  pub fn page5_count(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE5_COUNT_OFFSET..Self::PAGE5_COUNT_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page5Count"]
  pub fn set_page5_count(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE5_COUNT_OFFSET..Self::PAGE5_COUNT_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page5CountCollectible"]
  pub const PAGE5_COUNT_COLLECTIBLE_OFFSET: usize = 120;
  #[doc = "source-name: Page5CountCollectible"]
  pub fn page5_count_collectible(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE5_COUNT_COLLECTIBLE_OFFSET..Self::PAGE5_COUNT_COLLECTIBLE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page5CountCollectible"]
  pub fn set_page5_count_collectible(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE5_COUNT_COLLECTIBLE_OFFSET..Self::PAGE5_COUNT_COLLECTIBLE_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: Page5CountHQ"]
  pub const PAGE5_COUNT_HQ_OFFSET: usize = 92;
  #[doc = "source-name: Page5CountHQ"]
  pub fn page5_count_hq(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::PAGE5_COUNT_HQ_OFFSET..Self::PAGE5_COUNT_HQ_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Page5CountHQ"]
  pub fn set_page5_count_hq(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PAGE5_COUNT_HQ_OFFSET..Self::PAGE5_COUNT_HQ_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFinderModuleRetainerResultBytes {
  #[doc = "source-name: RetainerId"]
  pub const RETAINER_ID_OFFSET: usize = 32;
  #[doc = "source-name: RetainerId"]
  pub fn retainer_id(&self) -> Option<i64> {
    let bytes = self
      .__storage
      .get(Self::RETAINER_ID_OFFSET..Self::RETAINER_ID_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: RetainerId"]
  pub fn set_retainer_id(&mut self, value: i64) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::RETAINER_ID_OFFSET..Self::RETAINER_ID_OFFSET + 8)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct ItemFinderRetainerInventory {
  #[doc = "source-name: _equippedItemIds"]
  pub _equipped_item_ids: [u32; 14],
  #[doc = "source-name: _itemIds"]
  pub _item_ids: [u32; 175],
  #[doc = "source-name: _itemCount"]
  pub _item_count: [u16; 175],
  #[doc = "source-name: _crystalQuantities"]
  pub _crystal_quantities: [u16; 18],
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::ItemFinderModule {
  /// source-name: IsRetainerCurrent
  /// Generated native callable for IsRetainerCurrent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_retainer_current_fc1acb3b8f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    retainer_id: u64
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fc1acb3b8f9d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, retainer_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::ItemFinderModule {
  /// source-name: SearchForItem
  /// Generated native callable for SearchForItem.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn search_for_item_2c529cdf9b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_id: u32,
    include_hq_and_collectibles: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2c529cdf9b73>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item_id, include_hq_and_collectibles) });
    }
  }
}