// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharaView {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::client::ui::misc::chara_view_members::CharaViewVirtualTable,
  #[doc = "source-name: State"]
  pub state: u32,
  #[doc = "source-name: ClientObjectId"]
  pub client_object_id: u32,
  #[doc = "source-name: ClientObjectIndex"]
  pub client_object_index: u32,
  #[doc = "source-name: CameraType"]
  pub camera_type: u32,
  #[doc = "source-name: CameraManager"]
  pub camera_manager: isize,
  #[doc = "source-name: Camera"]
  pub camera: *mut crate::native::client::graphics::scene::Camera,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Agent"]
  pub agent: *mut crate::native::client::ui::agent::AgentInterface,
  #[doc = "source-name: AgentCallbackReady"]
  pub agent_callback_ready: isize,
  #[doc = "source-name: AgentCallbackGetCharacter"]
  pub agent_callback_get_character: isize,
  #[doc = "source-name: ModelData"]
  pub model_data: crate::native::client::ui::misc::CharaViewModelData,
  #[doc = "source-name: Race"]
  pub race: u32,
  #[doc = "source-name: Sex"]
  pub sex: u32,
  #[doc = "source-name: UnkE8"]
  pub unk_e8: u32,
  #[doc = "source-name: ZoomRatio"]
  pub zoom_ratio: f32,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: _items"]
  pub _items: [crate::native::client::ui::misc::CharaViewItem; 14],
  pub __pad_2: [u8; 80],
  #[doc = "source-name: FreeCompanyCrestBitfield"]
  pub free_company_crest_bitfield: u8,
  #[doc = "source-name: CharacterDataCopied"]
  pub character_data_copied: u8,
  #[doc = "source-name: CharacterLoaded"]
  pub character_loaded: u8,
  #[doc = "source-name: IsInSanctumOfTheTwelve"]
  pub is_in_sanctum_of_the_twelve: u8,
  pub __tail: [u8; 12]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct CharaViewCharacterData {
  #[doc = "source-name: CustomizeData"]
  pub customize_data: crate::native::client::game::character::CustomizeData,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: _itemIds"]
  pub _item_ids: [u32; 14],
  #[doc = "source-name: _itemStain0Ids"]
  pub _item_stain0_ids: [u8; 14],
  #[doc = "source-name: _itemStain1Ids"]
  pub _item_stain1_ids: [u8; 14],
  #[doc = "source-name: _glassesIds"]
  pub _glasses_ids: [u16; 2],
  #[doc = "source-name: ClassJobId"]
  pub class_job_id: u8,
  #[doc = "source-name: HeadgearHidden"]
  pub headgear_hidden: u8,
  #[doc = "source-name: WeaponHidden"]
  pub weapon_hidden: u8,
  #[doc = "source-name: VisorClosed"]
  pub visor_closed: u8,
  #[doc = "source-name: HideVieraEars"]
  pub hide_viera_ears: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharaViewItem {
  #[doc = "source-name: SlotId"]
  pub slot_id: u8,
  #[doc = "source-name: EquipSlotCategory"]
  pub equip_slot_category: u8,
  #[doc = "source-name: GlamourEquipSlotCategory"]
  pub glamour_equip_slot_category: u8,
  #[doc = "source-name: Stain0Id"]
  pub stain0_id: u8,
  #[doc = "source-name: Stain1Id"]
  pub stain1_id: u8,
  #[doc = "source-name: GlamourStain0Id"]
  pub glamour_stain0_id: u8,
  #[doc = "source-name: GlamourStain1Id"]
  pub glamour_stain1_id: u8,
  #[doc = "source-name: ApplyCompanyCrest"]
  pub apply_company_crest: u8,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: GlamourItemId"]
  pub glamour_item_id: u32,
  #[doc = "source-name: ModelMain"]
  pub model_main: u64,
  #[doc = "source-name: ModelSub"]
  pub model_sub: u64
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharaViewModelData {
  pub __storage: [u8; 152]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewModelData {
  #[doc = "source-name: CustomizeData"]
  pub const CUSTOMIZE_DATA_OFFSET: usize = 0;
  #[doc = "source-name: CustomizeData"]
  pub unsafe fn customize_data(&self) -> crate::native::client::game::character::CustomizeData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CUSTOMIZE_DATA_OFFSET).cast())
  }
  #[doc = "source-name: CustomizeData"]
  pub unsafe fn set_customize_data(&mut self, value: crate::native::client::game::character::CustomizeData) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CUSTOMIZE_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewModelData {
  #[doc = "source-name: FreeCompanyCrestBitfield"]
  pub const FREE_COMPANY_CREST_BITFIELD_OFFSET: usize = 139;
  #[doc = "source-name: FreeCompanyCrestBitfield"]
  pub unsafe fn free_company_crest_bitfield(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FREE_COMPANY_CREST_BITFIELD_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FreeCompanyCrestBitfield"]
  pub unsafe fn set_free_company_crest_bitfield(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FREE_COMPANY_CREST_BITFIELD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewModelData {
  #[doc = "source-name: FreeCompanyCrestData"]
  pub const FREE_COMPANY_CREST_DATA_OFFSET: usize = 144;
  #[doc = "source-name: FreeCompanyCrestData"]
  pub unsafe fn free_company_crest_data(&self) -> crate::native::client::ui::agent::CrestData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FREE_COMPANY_CREST_DATA_OFFSET).cast())
  }
  #[doc = "source-name: FreeCompanyCrestData"]
  pub unsafe fn set_free_company_crest_data(&mut self, value: crate::native::client::ui::agent::CrestData) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FREE_COMPANY_CREST_DATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewModelData {
  #[doc = "source-name: HeadgearHidden"]
  pub const HEADGEAR_HIDDEN_OFFSET: usize = 136;
  #[doc = "source-name: HeadgearHidden"]
  pub unsafe fn headgear_hidden(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEADGEAR_HIDDEN_OFFSET).cast())
  }
  #[doc = "source-name: HeadgearHidden"]
  pub unsafe fn set_headgear_hidden(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HEADGEAR_HIDDEN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewModelData {
  #[doc = "source-name: VieraEarsHidden"]
  pub const VIERA_EARS_HIDDEN_OFFSET: usize = 139;
  #[doc = "source-name: VieraEarsHidden"]
  pub unsafe fn viera_ears_hidden(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIERA_EARS_HIDDEN_OFFSET).cast())
  }
  #[doc = "source-name: VieraEarsHidden"]
  pub unsafe fn set_viera_ears_hidden(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIERA_EARS_HIDDEN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewModelData {
  #[doc = "source-name: VisorClosed"]
  pub const VISOR_CLOSED_OFFSET: usize = 138;
  #[doc = "source-name: VisorClosed"]
  pub unsafe fn visor_closed(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VISOR_CLOSED_OFFSET).cast())
  }
  #[doc = "source-name: VisorClosed"]
  pub unsafe fn set_visor_closed(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VISOR_CLOSED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewModelData {
  #[doc = "source-name: WeaponHidden"]
  pub const WEAPON_HIDDEN_OFFSET: usize = 137;
  #[doc = "source-name: WeaponHidden"]
  pub unsafe fn weapon_hidden(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEAPON_HIDDEN_OFFSET).cast())
  }
  #[doc = "source-name: WeaponHidden"]
  pub unsafe fn set_weapon_hidden(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WEAPON_HIDDEN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewModelData {
  #[doc = "source-name: _equipmentModelIds"]
  pub const _EQUIPMENT_MODEL_IDS_OFFSET: usize = 32;
  #[doc = "source-name: _equipmentModelIds"]
  pub unsafe fn _equipment_model_ids(&self) -> [crate::native::client::game::character::EquipmentModelId; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_EQUIPMENT_MODEL_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _equipmentModelIds"]
  pub unsafe fn set__equipment_model_ids(
    &mut self,
    value: [crate::native::client::game::character::EquipmentModelId; 10]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_EQUIPMENT_MODEL_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewModelData {
  #[doc = "source-name: _glassesIds"]
  pub const _GLASSES_IDS_OFFSET: usize = 26;
  #[doc = "source-name: _glassesIds"]
  pub unsafe fn _glasses_ids(&self) -> [u16; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GLASSES_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _glassesIds"]
  pub unsafe fn set__glasses_ids(&mut self, value: [u16; 2]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_GLASSES_IDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewModelData {
  #[doc = "source-name: _weaponModelIds"]
  pub const _WEAPON_MODEL_IDS_OFFSET: usize = 112;
  #[doc = "source-name: _weaponModelIds"]
  pub unsafe fn _weapon_model_ids(&self) -> [crate::native::client::game::character::WeaponModelId; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_WEAPON_MODEL_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _weaponModelIds"]
  pub unsafe fn set__weapon_model_ids(&mut self, value: [crate::native::client::game::character::WeaponModelId; 3]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_WEAPON_MODEL_IDS_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_b533b4384b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::ui::misc::CharaView, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b533b4384b58>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::ui::misc::CharaView =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_42c207e1c9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::client::ui::misc::CharaView, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_42c207e1c904>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8
      ) -> *mut crate::native::client::ui::misc::CharaView = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: GetCharacter
  /// Generated native callable for GetCharacter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_character_0ad8902f3f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::character::Character, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0ad8902f3fae>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::client::game::character::Character =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: Initialize
  /// Generated native callable for Initialize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn initialize_827b74cc7a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    agent: *mut crate::native::client::ui::agent::AgentInterface,
    client_object_id: u32,
    agent_callback_ready: isize
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_827b74cc7af6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::agent::AgentInterface,
        u32,
        isize
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          agent,
          client_object_id,
          agent_callback_ready
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: OnReady
  /// Generated native callable for OnReady.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn on_ready_cb0f9767aa<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cb0f9767aa97>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: Release
  /// Generated native callable for Release.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn release_4188019835<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_418801983545>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: Render
  /// Generated native callable for Render.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn render_29ab7c6170<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    frame_index: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_29ab7c617098>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, frame_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: ResetPositions
  /// Generated native callable for ResetPositions.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reset_positions_f7cb867b3a<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f7cb867b3aa3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: SetCameraDistance
  /// Generated native callable for SetCameraDistance.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_camera_distance_9360ba92db<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    delta_distance: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9360ba92db92>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, delta_distance) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: SetCameraXAndY
  /// Generated native callable for SetCameraXAndY.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_camera_x_and_y_4d486bb302<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    delta_x: f32,
    delta_y: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4d486bb302e4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, delta_x, delta_y) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: SetCameraYawAndPitch
  /// Generated native callable for SetCameraYawAndPitch.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_camera_yaw_and_pitch_53d86cd56c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    delta_rotation: f32,
    delta_pitch: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_53d86cd56cf0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_adjusted_receiver as *mut Self, delta_rotation, delta_pitch)
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: SetItemSlotData
  /// Generated native callable for SetItemSlotData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_item_slot_data_079474628d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot_id: u8,
    item_id: u32,
    stain0_id: u8,
    stain1_id: u8,
    glamour_item_id: u32,
    apply_company_crest: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_079474628d9e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u32, u8, u8, u32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          slot_id,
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
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: SetModelData
  /// Generated native callable for SetModelData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_model_data_32034b42d8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    data: *mut crate::native::client::ui::misc::CharaViewModelData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_32034b42d8ec>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::CharaViewModelData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: ToggleDrawWeapon
  /// Generated native callable for ToggleDrawWeapon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_draw_weapon_182d368312<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    drawn: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_182d36831229>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, drawn) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: UnequipGear
  /// Generated native callable for UnequipGear.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn unequip_gear_d018ed6d52<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    has_character_data: u8,
    character_loaded: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d018ed6d5299>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, has_character_data, character_loaded) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaView {
  /// source-name: Update
  /// Generated native callable for Update.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_40242c15c8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    frame_index: u32,
    character: *mut crate::native::client::game::character::Character
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_40242c15c8b0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::client::game::character::Character
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, frame_index, character) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewCharacterData {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_7256fabb81<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::ui::misc::CharaViewCharacterData, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7256fabb812e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::ui::misc::CharaViewCharacterData = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewCharacterData {
  /// source-name: ImportLocalPlayerEquipment
  /// Generated native callable for ImportLocalPlayerEquipment.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn import_local_player_equipment_2fd6a31b86<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2fd6a31b86ef>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::CharaViewModelData {
  /// source-name: CopyFromCharacter
  /// Generated native callable for CopyFromCharacter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn copy_from_character_301aed00ce<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    character: *mut crate::native::client::game::character::Character
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_301aed00ced9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::character::Character
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, character) });
    }
  }
}