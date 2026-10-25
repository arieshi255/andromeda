// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemOrderModule {
  pub __storage: [u8; 224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ActiveRetainerId"]
  pub const ACTIVE_RETAINER_ID_OFFSET: usize = 184;
  #[doc = "source-name: ActiveRetainerId"]
  pub unsafe fn active_retainer_id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_RETAINER_ID_OFFSET).cast())
  }
  #[doc = "source-name: ActiveRetainerId"]
  pub unsafe fn set_active_retainer_id(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTIVE_RETAINER_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ArmouryBodySorter"]
  pub const ARMOURY_BODY_SORTER_OFFSET: usize = 96;
  #[doc = "source-name: ArmouryBodySorter"]
  pub unsafe fn armoury_body_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMOURY_BODY_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: ArmouryBodySorter"]
  pub unsafe fn set_armoury_body_sorter(&mut self, value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ARMOURY_BODY_SORTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ArmouryEarsSorter"]
  pub const ARMOURY_EARS_SORTER_OFFSET: usize = 136;
  #[doc = "source-name: ArmouryEarsSorter"]
  pub unsafe fn armoury_ears_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMOURY_EARS_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: ArmouryEarsSorter"]
  pub unsafe fn set_armoury_ears_sorter(&mut self, value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ARMOURY_EARS_SORTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ArmouryFeetSorter"]
  pub const ARMOURY_FEET_SORTER_OFFSET: usize = 120;
  #[doc = "source-name: ArmouryFeetSorter"]
  pub unsafe fn armoury_feet_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMOURY_FEET_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: ArmouryFeetSorter"]
  pub unsafe fn set_armoury_feet_sorter(&mut self, value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ARMOURY_FEET_SORTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ArmouryHandsSorter"]
  pub const ARMOURY_HANDS_SORTER_OFFSET: usize = 104;
  #[doc = "source-name: ArmouryHandsSorter"]
  pub unsafe fn armoury_hands_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMOURY_HANDS_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: ArmouryHandsSorter"]
  pub unsafe fn set_armoury_hands_sorter(
    &mut self,
    value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ARMOURY_HANDS_SORTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ArmouryHeadSorter"]
  pub const ARMOURY_HEAD_SORTER_OFFSET: usize = 88;
  #[doc = "source-name: ArmouryHeadSorter"]
  pub unsafe fn armoury_head_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMOURY_HEAD_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: ArmouryHeadSorter"]
  pub unsafe fn set_armoury_head_sorter(&mut self, value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ARMOURY_HEAD_SORTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ArmouryLegsSorter"]
  pub const ARMOURY_LEGS_SORTER_OFFSET: usize = 112;
  #[doc = "source-name: ArmouryLegsSorter"]
  pub unsafe fn armoury_legs_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMOURY_LEGS_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: ArmouryLegsSorter"]
  pub unsafe fn set_armoury_legs_sorter(&mut self, value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ARMOURY_LEGS_SORTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ArmouryMainHandSorter"]
  pub const ARMOURY_MAIN_HAND_SORTER_OFFSET: usize = 80;
  #[doc = "source-name: ArmouryMainHandSorter"]
  pub unsafe fn armoury_main_hand_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ARMOURY_MAIN_HAND_SORTER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ArmouryMainHandSorter"]
  pub unsafe fn set_armoury_main_hand_sorter(
    &mut self,
    value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ARMOURY_MAIN_HAND_SORTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ArmouryNeckSorter"]
  pub const ARMOURY_NECK_SORTER_OFFSET: usize = 144;
  #[doc = "source-name: ArmouryNeckSorter"]
  pub unsafe fn armoury_neck_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMOURY_NECK_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: ArmouryNeckSorter"]
  pub unsafe fn set_armoury_neck_sorter(&mut self, value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ARMOURY_NECK_SORTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ArmouryOffHandSorter"]
  pub const ARMOURY_OFF_HAND_SORTER_OFFSET: usize = 128;
  #[doc = "source-name: ArmouryOffHandSorter"]
  pub unsafe fn armoury_off_hand_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMOURY_OFF_HAND_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: ArmouryOffHandSorter"]
  pub unsafe fn set_armoury_off_hand_sorter(
    &mut self,
    value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ARMOURY_OFF_HAND_SORTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ArmouryRingsSorter"]
  pub const ARMOURY_RINGS_SORTER_OFFSET: usize = 160;
  #[doc = "source-name: ArmouryRingsSorter"]
  pub unsafe fn armoury_rings_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMOURY_RINGS_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: ArmouryRingsSorter"]
  pub unsafe fn set_armoury_rings_sorter(
    &mut self,
    value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ARMOURY_RINGS_SORTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ArmourySoulCrystalSorter"]
  pub const ARMOURY_SOUL_CRYSTAL_SORTER_OFFSET: usize = 168;
  #[doc = "source-name: ArmourySoulCrystalSorter"]
  pub unsafe fn armoury_soul_crystal_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ARMOURY_SOUL_CRYSTAL_SORTER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ArmourySoulCrystalSorter"]
  pub unsafe fn set_armoury_soul_crystal_sorter(
    &mut self,
    value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ARMOURY_SOUL_CRYSTAL_SORTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ArmouryWaistSorter"]
  pub const ARMOURY_WAIST_SORTER_OFFSET: usize = 176;
  #[doc = "source-name: ArmouryWaistSorter"]
  pub unsafe fn armoury_waist_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMOURY_WAIST_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: ArmouryWaistSorter"]
  pub unsafe fn set_armoury_waist_sorter(
    &mut self,
    value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ARMOURY_WAIST_SORTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: ArmouryWristsSorter"]
  pub const ARMOURY_WRISTS_SORTER_OFFSET: usize = 152;
  #[doc = "source-name: ArmouryWristsSorter"]
  pub unsafe fn armoury_wrists_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMOURY_WRISTS_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: ArmouryWristsSorter"]
  pub unsafe fn set_armoury_wrists_sorter(
    &mut self,
    value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ARMOURY_WRISTS_SORTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: InventorySorter"]
  pub const INVENTORY_SORTER_OFFSET: usize = 72;
  #[doc = "source-name: InventorySorter"]
  pub unsafe fn inventory_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVENTORY_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: InventorySorter"]
  pub unsafe fn set_inventory_sorter(&mut self, value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INVENTORY_SORTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: PremiumSaddleBagSorter"]
  pub const PREMIUM_SADDLE_BAG_SORTER_OFFSET: usize = 216;
  #[doc = "source-name: PremiumSaddleBagSorter"]
  pub unsafe fn premium_saddle_bag_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PREMIUM_SADDLE_BAG_SORTER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: PremiumSaddleBagSorter"]
  pub unsafe fn set_premium_saddle_bag_sorter(
    &mut self,
    value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PREMIUM_SADDLE_BAG_SORTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: RetainerSorter"]
  pub const RETAINER_SORTER_OFFSET: usize = 192;
  #[doc = "source-name: RetainerSorter"]
  pub unsafe fn retainer_sorter(&self) -> crate::native::std::StdMap__ulong__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_misc_itemordermodulesorter{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RETAINER_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: RetainerSorter"]
  pub unsafe fn set_retainer_sorter(
    &mut self,
    value: crate::native::std::StdMap__ulong__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_misc_itemordermodulesorter
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RETAINER_SORTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: SaddleBagSorter"]
  pub const SADDLE_BAG_SORTER_OFFSET: usize = 208;
  #[doc = "source-name: SaddleBagSorter"]
  pub unsafe fn saddle_bag_sorter(&self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SADDLE_BAG_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: SaddleBagSorter"]
  pub unsafe fn set_saddle_bag_sorter(&mut self, value: *mut crate::native::client::ui::misc::ItemOrderModuleSorter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SADDLE_BAG_SORTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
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
impl ItemOrderModule {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::misc::item_order_module_members::ItemOrderModuleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::misc::item_order_module_members::ItemOrderModuleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
  #[doc = "source-name: _armourySorter"]
  pub const _ARMOURY_SORTER_OFFSET: usize = 80;
  #[doc = "source-name: _armourySorter"]
  pub unsafe fn _armoury_sorter(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_misc_itemordermodulesorter; 12] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ARMOURY_SORTER_OFFSET).cast())
  }
  #[doc = "source-name: _armourySorter"]
  pub unsafe fn set__armoury_sorter(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_misc_itemordermodulesorter; 12]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_ARMOURY_SORTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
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
impl ItemOrderModule {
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
impl ItemOrderModule {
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
impl ItemOrderModule {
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
impl ItemOrderModule {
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
impl ItemOrderModule {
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
impl ItemOrderModule {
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
impl ItemOrderModule {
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
impl ItemOrderModule {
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
impl ItemOrderModule {
  #[doc = "source-name: UserFileEvent.VirtualTable"]
  pub const BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: UserFileEvent.VirtualTable"]  pub unsafe fn base_user_file_event_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::misc::user_file_manager_members::user_file_event_members::UserFileEventVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemOrderModule {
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
pub struct ItemOrderModuleSorter {
    #[doc = "source-name: InventoryType"]
    pub inventory_type: crate::native::client::game::InventoryType,
    pub __pad_0: [u8; 4],
    #[doc = "source-name: Items"]
    pub items: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_misc_itemordermodulesorteritementry,
    pub __pad_1: [u8; 8],
    #[doc = "source-name: ItemsPerPage"]
    pub items_per_page: i32,
    pub __pad_2: [u8; 12],
    #[doc = "source-name: SortFunctionIndex"]
    pub sort_function_index: i32,
    #[doc = "source-name: PercentComplete"]
    pub percent_complete: i32,
    #[doc = "source-name: SortFunctions"]
    pub sort_functions: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_misc_itemordermodulesortersortfunctionentry,
    #[doc = "source-name: PreviousOrderArray"]
    pub previous_order_array: *mut crate::native::client::ui::misc::ItemOrderModuleSorterPreviousOrderEntry,
    pub __tail: [u8; 8],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct ItemOrderModuleSorterItemEntry {
  #[doc = "source-name: Page"]
  pub page: u16,
  #[doc = "source-name: Slot"]
  pub slot: u16,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Index"]
  pub index: u16,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct ItemOrderModuleSorterPreviousOrderEntry {
  #[doc = "source-name: Slot"]
  pub slot: u16,
  #[doc = "source-name: Page"]
  pub page: u16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemOrderModuleSorterSortFunctionEntry {
  #[doc = "source-name: FunctionPtr"]
  pub function_ptr: isize,
  #[doc = "source-name: Descending"]
  pub descending: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::ItemOrderModule {
  /// source-name: GetActiveRetainerSorter
  /// Generated native callable for GetActiveRetainerSorter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_active_retainer_sorter_6ce179af78<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::ui::misc::ItemOrderModuleSorter, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6ce179af789f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::ui::misc::ItemOrderModuleSorter = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}