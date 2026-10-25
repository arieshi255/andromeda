// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EmjCharaView {
  pub __storage: [u8; 816]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView"]
  pub const CHARA_VIEW_OFFSET: usize = 0;
  #[doc = "source-name: CharaView"]
  pub unsafe fn chara_view(&self) -> crate::native::client::ui::misc::CharaView {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARA_VIEW_OFFSET).cast())
  }
  #[doc = "source-name: CharaView"]
  pub unsafe fn set_chara_view(&mut self, value: crate::native::client::ui::misc::CharaView) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHARA_VIEW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: EntityId"]
  pub const ENTITY_ID_OFFSET: usize = 792;
  #[doc = "source-name: EntityId"]
  pub unsafe fn entity_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: EntityId"]
  pub unsafe fn set_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENTITY_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: Unk328"]
  pub const UNK328_OFFSET: usize = 808;
  #[doc = "source-name: Unk328"]
  pub unsafe fn unk328(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK328_OFFSET).cast())
  }
  #[doc = "source-name: Unk328"]
  pub unsafe fn set_unk328(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK328_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.Agent"]
  pub const BASE_CHARA_VIEW_AGENT_OFFSET: usize = 48;
  #[doc = "source-name: CharaView.Agent"]
  pub unsafe fn base_chara_view_agent_ptr(&self) -> *const *mut crate::native::client::ui::agent::AgentInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_AGENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.AgentCallbackGetCharacter"]
  pub const BASE_CHARA_VIEW_AGENT_CALLBACK_GET_CHARACTER_OFFSET: usize = 64;
  #[doc = "source-name: CharaView.AgentCallbackGetCharacter"]
  pub unsafe fn base_chara_view_agent_callback_get_character_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_AGENT_CALLBACK_GET_CHARACTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.AgentCallbackReady"]
  pub const BASE_CHARA_VIEW_AGENT_CALLBACK_READY_OFFSET: usize = 56;
  #[doc = "source-name: CharaView.AgentCallbackReady"]
  pub unsafe fn base_chara_view_agent_callback_ready_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_AGENT_CALLBACK_READY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.Camera"]
  pub const BASE_CHARA_VIEW_CAMERA_OFFSET: usize = 32;
  #[doc = "source-name: CharaView.Camera"]
  pub unsafe fn base_chara_view_camera_ptr(&self) -> *const *mut crate::native::client::graphics::scene::Camera {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CAMERA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.CameraManager"]
  pub const BASE_CHARA_VIEW_CAMERA_MANAGER_OFFSET: usize = 24;
  #[doc = "source-name: CharaView.CameraManager"]
  pub unsafe fn base_chara_view_camera_manager_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CAMERA_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.CameraType"]
  pub const BASE_CHARA_VIEW_CAMERA_TYPE_OFFSET: usize = 20;
  #[doc = "source-name: CharaView.CameraType"]
  pub unsafe fn base_chara_view_camera_type_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CAMERA_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.CharacterDataCopied"]
  pub const BASE_CHARA_VIEW_CHARACTER_DATA_COPIED_OFFSET: usize = 777;
  #[doc = "source-name: CharaView.CharacterDataCopied"]
  pub unsafe fn base_chara_view_character_data_copied_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CHARACTER_DATA_COPIED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.CharacterLoaded"]
  pub const BASE_CHARA_VIEW_CHARACTER_LOADED_OFFSET: usize = 778;
  #[doc = "source-name: CharaView.CharacterLoaded"]
  pub unsafe fn base_chara_view_character_loaded_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CHARACTER_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.ClientObjectId"]
  pub const BASE_CHARA_VIEW_CLIENT_OBJECT_ID_OFFSET: usize = 12;
  #[doc = "source-name: CharaView.ClientObjectId"]
  pub unsafe fn base_chara_view_client_object_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CLIENT_OBJECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.ClientObjectIndex"]
  pub const BASE_CHARA_VIEW_CLIENT_OBJECT_INDEX_OFFSET: usize = 16;
  #[doc = "source-name: CharaView.ClientObjectIndex"]
  pub unsafe fn base_chara_view_client_object_index_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CLIENT_OBJECT_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.FreeCompanyCrestBitfield"]
  pub const BASE_CHARA_VIEW_FREE_COMPANY_CREST_BITFIELD_OFFSET: usize = 776;
  #[doc = "source-name: CharaView.FreeCompanyCrestBitfield"]
  pub unsafe fn base_chara_view_free_company_crest_bitfield_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_FREE_COMPANY_CREST_BITFIELD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.IsInSanctumOfTheTwelve"]
  pub const BASE_CHARA_VIEW_IS_IN_SANCTUM_OF_THE_TWELVE_OFFSET: usize = 779;
  #[doc = "source-name: CharaView.IsInSanctumOfTheTwelve"]
  pub unsafe fn base_chara_view_is_in_sanctum_of_the_twelve_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_IS_IN_SANCTUM_OF_THE_TWELVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.ModelData"]
  pub const BASE_CHARA_VIEW_MODEL_DATA_OFFSET: usize = 72;
  #[doc = "source-name: CharaView.ModelData"]
  pub unsafe fn base_chara_view_model_data_ptr(&self) -> *const crate::native::client::ui::misc::CharaViewModelData {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_MODEL_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.Race"]
  pub const BASE_CHARA_VIEW_RACE_OFFSET: usize = 224;
  #[doc = "source-name: CharaView.Race"]
  pub unsafe fn base_chara_view_race_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_RACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.Sex"]
  pub const BASE_CHARA_VIEW_SEX_OFFSET: usize = 228;
  #[doc = "source-name: CharaView.Sex"]
  pub unsafe fn base_chara_view_sex_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_SEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.State"]
  pub const BASE_CHARA_VIEW_STATE_OFFSET: usize = 8;
  #[doc = "source-name: CharaView.State"]
  pub unsafe fn base_chara_view_state_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.UnkE8"]
  pub const BASE_CHARA_VIEW_UNK_E8_OFFSET: usize = 232;
  #[doc = "source-name: CharaView.UnkE8"]
  pub unsafe fn base_chara_view_unk_e8_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_UNK_E8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.VirtualTable"]
  pub const BASE_CHARA_VIEW_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: CharaView.VirtualTable"]
  pub unsafe fn base_chara_view_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::misc::chara_view_members::CharaViewVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView.ZoomRatio"]
  pub const BASE_CHARA_VIEW_ZOOM_RATIO_OFFSET: usize = 236;
  #[doc = "source-name: CharaView.ZoomRatio"]
  pub unsafe fn base_chara_view_zoom_ratio_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_ZOOM_RATIO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjCharaView {
  #[doc = "source-name: CharaView._items"]
  pub const BASE_CHARA_VIEW__ITEMS_OFFSET: usize = 248;
  #[doc = "source-name: CharaView._items"]
  pub unsafe fn base_chara_view__items_ptr(&self) -> *const [crate::native::client::ui::misc::CharaViewItem; 14] {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW__ITEMS_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EmjGame {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: _unk8"]
  pub _unk8: [i32; 5],
  #[doc = "source-name: _unk1C"]
  pub _unk1c: [u8; 4],
  #[doc = "source-name: MemoryManager"]
  pub memory_manager: crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManager,
  #[doc = "source-name: _charaViewContainers"]
  pub _chara_view_containers:
    [crate::native::client::ui::agent::agent_emj_members::emj_game_members::CharaViewContainer; 4],
  pub __pad_1: [u8; 72],
  #[doc = "source-name: UnkD50"]
  pub unk_d50: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: _playerNames"]
  pub _player_names: [crate::native::client::system::string::Utf8String; 4],
  pub __pad_2: [u8; 16],
  #[doc = "source-name: Agent"]
  pub agent: *mut crate::native::client::ui::agent::AgentEmj,
  #[doc = "source-name: UIModule"]
  pub ui_module: *mut crate::native::client::ui::UIModuleInterface,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: Engine"]
  pub engine: *mut crate::native::client::game::emj::EmjEngine,
  pub __pad_4: [u8; 33],
  #[doc = "source-name: EmjVoiceNpc"]
  pub emj_voice_npc: u8,
  pub __pad_5: [u8; 1],
  #[doc = "source-name: EmjCostumeId"]
  pub emj_costume_id: u8,
  pub __tail: [u8; 12]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EmjGameMemoryManager {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjGameMemoryManager {
  #[doc = "source-name: EmjGameMemoryManagerInterface"]
  pub const EMJ_GAME_MEMORY_MANAGER_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: EmjGameMemoryManagerInterface"]
  pub unsafe fn emj_game_memory_manager_interface(
    &self
  ) -> crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EMJ_GAME_MEMORY_MANAGER_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: EmjGameMemoryManagerInterface"]
  pub unsafe fn set_emj_game_memory_manager_interface(
    &mut self,
    value: crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EMJ_GAME_MEMORY_MANAGER_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjGameMemoryManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_members::EmjGameMemoryManagerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_members::EmjGameMemoryManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjGameMemoryManager {
  #[doc = "source-name: EmjGameMemoryManagerInterface.VirtualTable"]
  pub const BASE_EMJ_GAME_MEMORY_MANAGER_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: EmjGameMemoryManagerInterface.VirtualTable"]  pub unsafe fn base_emj_game_memory_manager_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_interface_members::EmjGameMemoryManagerInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_GAME_MEMORY_MANAGER_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EmjGameMemoryManagerInterface {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_interface_members::EmjGameMemoryManagerInterfaceVirtualTable,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_715128be59<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<
    *mut crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_715128be596f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> *mut crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface {
  /// source-name: Free
  /// Generated native callable for Free.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn free_915a3327cc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    ptr: *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_915a3327cc36>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, ptr) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface {
  /// source-name: Malloc
  /// Generated native callable for Malloc.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn malloc_ebb9e0129c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    size: usize
  ) -> Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ebb9e0129c0f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, usize) -> *mut core::ffi::c_void =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, size) });
    }
  }
}