// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonFactoryInfo {
  #[doc = "source-name: Create"]
  pub create: u64,
  pub __tail: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonFactoryInfo {
  pub const CREATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule),None:global::InteropGenerator.Runtime.CStringPointer,None:uint,None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase)";
  pub const CREATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AgentUpdateFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentUpdateFlags {
  #[doc = "source-name: ActionBarUpdate"]
  pub const ACTION_BAR_UPDATE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentUpdateFlags {
  #[doc = "source-name: ContentInventoryUpdate"]
  pub const CONTENT_INVENTORY_UPDATE: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentUpdateFlags {
  #[doc = "source-name: HousingInventoryUpdate"]
  pub const HOUSING_INVENTORY_UPDATE: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentUpdateFlags {
  #[doc = "source-name: InventoryUpdate"]
  pub const INVENTORY_UPDATE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentUpdateFlags {
  #[doc = "source-name: MainCommandEnabledStateUpdate"]
  pub const MAIN_COMMAND_ENABLED_STATE_UPDATE: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentUpdateFlags {
  #[doc = "source-name: NameplateUpdate"]
  pub const NAMEPLATE_UPDATE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentUpdateFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentUpdateFlags {
  #[doc = "source-name: RetainerMarketInventoryUpdate"]
  pub const RETAINER_MARKET_INVENTORY_UPDATE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentUpdateFlags {
  #[doc = "source-name: UnlocksUpdate"]
  pub const UNLOCKS_UPDATE: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentUpdateFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CrystalCache {
  pub __storage: [u8; 152]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: ItemCache"]
  pub const ITEM_CACHE_OFFSET: usize = 0;
  #[doc = "source-name: ItemCache"]
  pub unsafe fn item_cache(&self) -> crate::native::client::ui::rapture_atk_module_members::ItemCache {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_CACHE_OFFSET).cast())
  }
  #[doc = "source-name: ItemCache"]
  pub unsafe fn set_item_cache(&mut self, value: crate::native::client::ui::rapture_atk_module_members::ItemCache) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_CACHE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::rapture_atk_module_members::crystal_cache_members::CrystalCacheVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::rapture_atk_module_members::crystal_cache_members::CrystalCacheVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: ItemCache.AdditionalData"]
  pub const BASE_ITEM_CACHE_ADDITIONAL_DATA_OFFSET: usize = 126;
  #[doc = "source-name: ItemCache.AdditionalData"]
  pub unsafe fn base_item_cache_additional_data_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_ADDITIONAL_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: ItemCache.AdditionalDataCount"]
  pub const BASE_ITEM_CACHE_ADDITIONAL_DATA_COUNT_OFFSET: usize = 125;
  #[doc = "source-name: ItemCache.AdditionalDataCount"]
  pub unsafe fn base_item_cache_additional_data_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_ADDITIONAL_DATA_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: ItemCache.EquipSlotCategory"]
  pub const BASE_ITEM_CACHE_EQUIP_SLOT_CATEGORY_OFFSET: usize = 124;
  #[doc = "source-name: ItemCache.EquipSlotCategory"]
  pub unsafe fn base_item_cache_equip_slot_category_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_EQUIP_SLOT_CATEGORY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: ItemCache.GlamourId"]
  pub const BASE_ITEM_CACHE_GLAMOUR_ID_OFFSET: usize = 132;
  #[doc = "source-name: ItemCache.GlamourId"]
  pub unsafe fn base_item_cache_glamour_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_GLAMOUR_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: ItemCache.IconId"]
  pub const BASE_ITEM_CACHE_ICON_ID_OFFSET: usize = 116;
  #[doc = "source-name: ItemCache.IconId"]
  pub unsafe fn base_item_cache_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: ItemCache.Id"]
  pub const BASE_ITEM_CACHE_ID_OFFSET: usize = 112;
  #[doc = "source-name: ItemCache.Id"]
  pub unsafe fn base_item_cache_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: ItemCache.LevelEquip"]
  pub const BASE_ITEM_CACHE_LEVEL_EQUIP_OFFSET: usize = 127;
  #[doc = "source-name: ItemCache.LevelEquip"]
  pub unsafe fn base_item_cache_level_equip_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_LEVEL_EQUIP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: ItemCache.LevelItem"]
  pub const BASE_ITEM_CACHE_LEVEL_ITEM_OFFSET: usize = 130;
  #[doc = "source-name: ItemCache.LevelItem"]
  pub unsafe fn base_item_cache_level_item_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_LEVEL_ITEM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: ItemCache.Name"]
  pub const BASE_ITEM_CACHE_NAME_OFFSET: usize = 8;
  #[doc = "source-name: ItemCache.Name"]
  pub unsafe fn base_item_cache_name_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: ItemCache.StackSize"]
  pub const BASE_ITEM_CACHE_STACK_SIZE_OFFSET: usize = 120;
  #[doc = "source-name: ItemCache.StackSize"]
  pub unsafe fn base_item_cache_stack_size_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_STACK_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: ItemCache.SubStatCategory"]
  pub const BASE_ITEM_CACHE_SUB_STAT_CATEGORY_OFFSET: usize = 128;
  #[doc = "source-name: ItemCache.SubStatCategory"]
  pub unsafe fn base_item_cache_sub_stat_category_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_SUB_STAT_CATEGORY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrystalCache {
  #[doc = "source-name: ItemCache.VirtualTable"]
  pub const BASE_ITEM_CACHE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ItemCache.VirtualTable"]
  pub unsafe fn base_item_cache_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::rapture_atk_module_members::item_cache_members::ItemCacheVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InventoryCache {
  pub __storage: [u8; 144]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: ItemCache"]
  pub const ITEM_CACHE_OFFSET: usize = 0;
  #[doc = "source-name: ItemCache"]
  pub unsafe fn item_cache(&self) -> crate::native::client::ui::rapture_atk_module_members::ItemCache {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_CACHE_OFFSET).cast())
  }
  #[doc = "source-name: ItemCache"]
  pub unsafe fn set_item_cache(&mut self, value: crate::native::client::ui::rapture_atk_module_members::ItemCache) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_CACHE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::rapture_atk_module_members::inventory_cache_members::InventoryCacheVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::rapture_atk_module_members::inventory_cache_members::InventoryCacheVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: ItemCache.AdditionalData"]
  pub const BASE_ITEM_CACHE_ADDITIONAL_DATA_OFFSET: usize = 126;
  #[doc = "source-name: ItemCache.AdditionalData"]
  pub unsafe fn base_item_cache_additional_data_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_ADDITIONAL_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: ItemCache.AdditionalDataCount"]
  pub const BASE_ITEM_CACHE_ADDITIONAL_DATA_COUNT_OFFSET: usize = 125;
  #[doc = "source-name: ItemCache.AdditionalDataCount"]
  pub unsafe fn base_item_cache_additional_data_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_ADDITIONAL_DATA_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: ItemCache.EquipSlotCategory"]
  pub const BASE_ITEM_CACHE_EQUIP_SLOT_CATEGORY_OFFSET: usize = 124;
  #[doc = "source-name: ItemCache.EquipSlotCategory"]
  pub unsafe fn base_item_cache_equip_slot_category_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_EQUIP_SLOT_CATEGORY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: ItemCache.GlamourId"]
  pub const BASE_ITEM_CACHE_GLAMOUR_ID_OFFSET: usize = 132;
  #[doc = "source-name: ItemCache.GlamourId"]
  pub unsafe fn base_item_cache_glamour_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_GLAMOUR_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: ItemCache.IconId"]
  pub const BASE_ITEM_CACHE_ICON_ID_OFFSET: usize = 116;
  #[doc = "source-name: ItemCache.IconId"]
  pub unsafe fn base_item_cache_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: ItemCache.Id"]
  pub const BASE_ITEM_CACHE_ID_OFFSET: usize = 112;
  #[doc = "source-name: ItemCache.Id"]
  pub unsafe fn base_item_cache_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: ItemCache.LevelEquip"]
  pub const BASE_ITEM_CACHE_LEVEL_EQUIP_OFFSET: usize = 127;
  #[doc = "source-name: ItemCache.LevelEquip"]
  pub unsafe fn base_item_cache_level_equip_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_LEVEL_EQUIP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: ItemCache.LevelItem"]
  pub const BASE_ITEM_CACHE_LEVEL_ITEM_OFFSET: usize = 130;
  #[doc = "source-name: ItemCache.LevelItem"]
  pub unsafe fn base_item_cache_level_item_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_LEVEL_ITEM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: ItemCache.Name"]
  pub const BASE_ITEM_CACHE_NAME_OFFSET: usize = 8;
  #[doc = "source-name: ItemCache.Name"]
  pub unsafe fn base_item_cache_name_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: ItemCache.StackSize"]
  pub const BASE_ITEM_CACHE_STACK_SIZE_OFFSET: usize = 120;
  #[doc = "source-name: ItemCache.StackSize"]
  pub unsafe fn base_item_cache_stack_size_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_STACK_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: ItemCache.SubStatCategory"]
  pub const BASE_ITEM_CACHE_SUB_STAT_CATEGORY_OFFSET: usize = 128;
  #[doc = "source-name: ItemCache.SubStatCategory"]
  pub unsafe fn base_item_cache_sub_stat_category_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_SUB_STAT_CATEGORY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryCache {
  #[doc = "source-name: ItemCache.VirtualTable"]
  pub const BASE_ITEM_CACHE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ItemCache.VirtualTable"]
  pub unsafe fn base_item_cache_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::rapture_atk_module_members::item_cache_members::ItemCacheVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ITEM_CACHE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemCache {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table:
    *mut crate::native::client::ui::rapture_atk_module_members::item_cache_members::ItemCacheVirtualTable,
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Id"]
  pub id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: StackSize"]
  pub stack_size: u32,
  #[doc = "source-name: EquipSlotCategory"]
  pub equip_slot_category: u8,
  #[doc = "source-name: AdditionalDataCount"]
  pub additional_data_count: u8,
  #[doc = "source-name: AdditionalData"]
  pub additional_data: u8,
  #[doc = "source-name: LevelEquip"]
  pub level_equip: u8,
  #[doc = "source-name: SubStatCategory"]
  pub sub_stat_category: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: LevelItem"]
  pub level_item: i16,
  #[doc = "source-name: GlamourId"]
  pub glamour_id: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NamePlateInfo {
  #[doc = "source-name: ObjectId"]
  pub object_id: crate::native::client::game::object::GameObjectId,
  pub __pad_0: [u8; 24],
  #[doc = "source-name: Level"]
  pub level: u32,
  #[doc = "source-name: ClassJobId"]
  pub class_job_id: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: Icon"]
  pub icon: u32,
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: NameOverride"]
  pub name_override: *mut u8,
  #[doc = "source-name: FcName"]
  pub fc_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Title"]
  pub title: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: DisplayTitle"]
  pub display_title: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: LevelText"]
  pub level_text: crate::native::client::system::string::Utf8String,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: Flags"]
  pub flags: i32,
  #[doc = "source-name: IsPrefix"]
  pub is_prefix: u8,
  #[doc = "source-name: IsDirty"]
  pub is_dirty: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TextGimmickHintStyle(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextGimmickHintStyle {
  #[doc = "source-name: Info"]
  pub const INFO: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextGimmickHintStyle {
  #[doc = "source-name: Warning"]
  pub const WARNING: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextGimmickHintStyle {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::rapture_atk_module_members::ItemCache {
  /// source-name: Clear
  /// Generated native callable for Clear.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_a754b88835<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a754b88835f6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::rapture_atk_module_members::ItemCache {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_148a418399<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::client::ui::rapture_atk_module_members::ItemCache, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_148a41839985>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> *mut crate::native::client::ui::rapture_atk_module_members::ItemCache = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::rapture_atk_module_members::ItemCache {
  /// source-name: SetFromInventoryItem
  /// Generated native callable for SetFromInventoryItem.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_from_inventory_item_5431f7b5c4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item: *mut crate::native::client::game::InventoryItem
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5431f7b5c471>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::InventoryItem
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, item) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::rapture_atk_module_members::ItemCache {
  /// source-name: Update
  /// Generated native callable for Update.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_b49e47b465<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_id: u32,
    item_ptr: *mut core::ffi::c_void,
    glamour_id: u32,
    glamour_item_ptr: *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b49e47b46599>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut core::ffi::c_void,
        u32,
        *mut core::ffi::c_void
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          item_id,
          item_ptr,
          glamour_id,
          glamour_item_ptr
        )
      });
    }
  }
}