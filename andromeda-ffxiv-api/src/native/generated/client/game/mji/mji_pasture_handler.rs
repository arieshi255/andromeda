// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct MJIAnimal {
  #[doc = "source-name: SlotId"]
  pub slot_id: u8,
  #[doc = "source-name: _nickname"]
  pub _nickname: [u8; 24],
  pub __pad_0: [u8; 3],
  #[doc = "source-name: BNPCNameId"]
  pub bnpc_name_id: u32,
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  #[doc = "source-name: AnimalType"]
  pub animal_type: u8,
  #[doc = "source-name: FoodLevel"]
  pub food_level: u8,
  #[doc = "source-name: Mood"]
  pub mood: u8,
  #[doc = "source-name: ManualLeavingsAvailable"]
  pub manual_leavings_available: u8,
  #[doc = "source-name: UnderCare"]
  pub under_care: u8,
  #[doc = "source-name: WasUnderCare"]
  pub was_under_care: u8,
  #[doc = "source-name: CareHalted"]
  pub care_halted: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: AutoFoodItemId"]
  pub auto_food_item_id: u32,
  #[doc = "source-name: AutoAvailableLeavings1"]
  pub auto_available_leavings1: u8,
  #[doc = "source-name: AutoAvailableLeavings2"]
  pub auto_available_leavings2: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct MJIMinionSlot {
  #[doc = "source-name: SlotId"]
  pub slot_id: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  #[doc = "source-name: MinionId"]
  pub minion_id: u16,
  #[doc = "source-name: PopAreaId"]
  pub pop_area_id: u8,
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MJIPastureHandler {
  pub __storage: [u8; 2936]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: AnimalToLeavingItemIds"]
  pub const ANIMAL_TO_LEAVING_ITEM_IDS_OFFSET: usize = 608;
  #[doc = "source-name: AnimalToLeavingItemIds"]
  pub unsafe fn animal_to_leaving_item_ids(
    &self
  ) -> crate::native::std::StdMap__uint__ffxivclientstructs_std_stdpair_uint_uint {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ANIMAL_TO_LEAVING_ITEM_IDS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AnimalToLeavingItemIds"]
  pub unsafe fn set_animal_to_leaving_item_ids(
    &mut self,
    value: crate::native::std::StdMap__uint__ffxivclientstructs_std_stdpair_uint_uint
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ANIMAL_TO_LEAVING_ITEM_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: AvailableMammetLeavings"]
  pub const AVAILABLE_MAMMET_LEAVINGS_OFFSET: usize = 640;
  #[doc = "source-name: AvailableMammetLeavings"]
  pub unsafe fn available_mammet_leavings(&self) -> crate::native::std::StdMap__uint__int {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AVAILABLE_MAMMET_LEAVINGS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AvailableMammetLeavings"]
  pub unsafe fn set_available_mammet_leavings(&mut self, value: crate::native::std::StdMap__uint__int) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AVAILABLE_MAMMET_LEAVINGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler"]
  pub const EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: EventHandler"]
  pub unsafe fn event_handler(&self) -> crate::native::client::game::event::EventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: EventHandler"]
  pub unsafe fn set_event_handler(&mut self, value: crate::native::client::game::event::EventHandler) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_HANDLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::mji::mji_pasture_handler_members::MJIPastureHandlerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::mji::mji_pasture_handler_members::MJIPastureHandlerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: _MJIAnimals"]
  pub const _MJI_ANIMALS_OFFSET: usize = 656;
  #[doc = "source-name: _MJIAnimals"]
  pub unsafe fn _mji_animals(&self) -> [crate::native::client::game::mji::MJIAnimal; 20] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MJI_ANIMALS_OFFSET).cast())
  }
  #[doc = "source-name: _MJIAnimals"]
  pub unsafe fn set__mji_animals(&mut self, value: [crate::native::client::game::mji::MJIAnimal; 20]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MJI_ANIMALS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: _minionSlots"]
  pub const _MINION_SLOTS_OFFSET: usize = 2296;
  #[doc = "source-name: _minionSlots"]
  pub unsafe fn _minion_slots(&self) -> [crate::native::client::game::mji::MJIMinionSlot; 50] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MINION_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: _minionSlots"]
  pub unsafe fn set__minion_slots(&mut self, value: [crate::native::client::game::mji::MJIMinionSlot; 50]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_MINION_SLOTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: _roamingMinions"]
  pub const _ROAMING_MINIONS_OFFSET: usize = 1696;
  #[doc = "source-name: _roamingMinions"]
  pub unsafe fn _roaming_minions(&self) -> [u8; 600] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ROAMING_MINIONS_OFFSET).cast())
  }
  #[doc = "source-name: _roamingMinions"]
  pub unsafe fn set__roaming_minions(&mut self, value: [u8; 600]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_ROAMING_MINIONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheet"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: EventHandler.CustomDefineSheet"]
  pub unsafe fn base_event_handler_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetName"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: EventHandler.CustomDefineSheetName"]
  pub unsafe fn base_event_handler_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetRowCount"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: EventHandler.CustomDefineSheetRowCount"]
  pub unsafe fn base_event_handler_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetWaiter"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: EventHandler.CustomDefineSheetWaiter"]
  pub unsafe fn base_event_handler_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.EventGameObject"]
  pub const BASE_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: EventHandler.EventGameObject"]
  pub unsafe fn base_event_handler_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.EventObjects"]
  pub const BASE_EVENT_HANDLER_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: EventHandler.EventObjects"]  pub unsafe fn base_event_handler_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.EventParam"]
  pub const BASE_EVENT_HANDLER_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: EventHandler.EventParam"]
  pub unsafe fn base_event_handler_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.EventSceneModule"]
  pub const BASE_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: EventHandler.EventSceneModule"]
  pub unsafe fn base_event_handler_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.EventType"]
  pub const BASE_EVENT_HANDLER_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: EventHandler.EventType"]
  pub unsafe fn base_event_handler_event_type_ptr(&self) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.EventUnk20"]
  pub const BASE_EVENT_HANDLER_EVENT_UNK20_OFFSET: usize = 108;
  #[doc = "source-name: EventHandler.EventUnk20"]
  pub unsafe fn base_event_handler_event_unk20_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_UNK20_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.IconId"]
  pub const BASE_EVENT_HANDLER_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: EventHandler.IconId"]
  pub unsafe fn base_event_handler_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.Info"]
  pub const BASE_EVENT_HANDLER_INFO_OFFSET: usize = 32;
  #[doc = "source-name: EventHandler.Info"]
  pub unsafe fn base_event_handler_info_ptr(&self) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.LuaStatus"]
  pub const BASE_EVENT_HANDLER_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: EventHandler.LuaStatus"]
  pub unsafe fn base_event_handler_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.Scene"]
  pub const BASE_EVENT_HANDLER_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: EventHandler.Scene"]
  pub unsafe fn base_event_handler_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.SceneFlags"]
  pub const BASE_EVENT_HANDLER_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: EventHandler.SceneFlags"]
  pub unsafe fn base_event_handler_scene_flags_ptr(&self) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.SceneGameObject"]
  pub const BASE_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: EventHandler.SceneGameObject"]
  pub unsafe fn base_event_handler_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet1"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET1_OFFSET: usize = 160;
  #[doc = "source-name: EventHandler.UnkExcelSheet1"]
  pub unsafe fn base_event_handler_unk_excel_sheet1_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet2"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET2_OFFSET: usize = 176;
  #[doc = "source-name: EventHandler.UnkExcelSheet2"]
  pub unsafe fn base_event_handler_unk_excel_sheet2_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet4"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET4_OFFSET: usize = 352;
  #[doc = "source-name: EventHandler.UnkExcelSheet4"]
  pub unsafe fn base_event_handler_unk_excel_sheet4_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter1"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER1_OFFSET: usize = 152;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter1"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter1_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter2"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER2_OFFSET: usize = 168;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter2"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter2_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter4"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER4_OFFSET: usize = 344;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter4"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter4_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIPastureHandler {
  #[doc = "source-name: EventHandler.VirtualTable"]
  pub const BASE_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: EventHandler.VirtualTable"]
  pub unsafe fn base_event_handler_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::event_handler_members::EventHandlerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIPastureHandler {
  /// source-name: CollectLeavingsAll
  /// Generated native callable for CollectLeavingsAll.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn collect_leavings_all_289f6d4bb4<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_289f6d4bb47d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIPastureHandler {
  /// source-name: GetCurrentRoamingMinionCount
  /// Generated native callable for GetCurrentRoamingMinionCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_current_roaming_minion_count_5d6b050b5f<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5d6b050b5f57>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}