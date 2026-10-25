// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentIcon {
  pub __storage: [u8; 312]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: AtkComponentBase"]
  pub const ATK_COMPONENT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase"]
  pub unsafe fn atk_component_base(&self) -> crate::native::component::gui::AtkComponentBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_COMPONENT_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AtkComponentBase"]
  pub unsafe fn set_atk_component_base(&mut self, value: crate::native::component::gui::AtkComponentBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_COMPONENT_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: ComboBorder"]
  pub const COMBO_BORDER_OFFSET: usize = 216;
  #[doc = "source-name: ComboBorder"]
  pub unsafe fn combo_border(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMBO_BORDER_OFFSET).cast())
  }
  #[doc = "source-name: ComboBorder"]
  pub unsafe fn set_combo_border(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COMBO_BORDER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 304;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> crate::native::component::gui::IconComponentFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: crate::native::component::gui::IconComponentFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: Frame"]
  pub const FRAME_OFFSET: usize = 224;
  #[doc = "source-name: Frame"]
  pub unsafe fn frame(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FRAME_OFFSET).cast())
  }
  #[doc = "source-name: Frame"]
  pub unsafe fn set_frame(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FRAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: FrameContainer"]
  pub const FRAME_CONTAINER_OFFSET: usize = 208;
  #[doc = "source-name: FrameContainer"]
  pub unsafe fn frame_container(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FRAME_CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: FrameContainer"]
  pub unsafe fn set_frame_container(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FRAME_CONTAINER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: FrameIcon"]
  pub const FRAME_ICON_OFFSET: usize = 248;
  #[doc = "source-name: FrameIcon"]
  pub unsafe fn frame_icon(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FRAME_ICON_OFFSET).cast())
  }
  #[doc = "source-name: FrameIcon"]
  pub unsafe fn set_frame_icon(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FRAME_ICON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: IconId"]
  pub const ICON_ID_OFFSET: usize = 192;
  #[doc = "source-name: IconId"]
  pub unsafe fn icon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: IconId"]
  pub unsafe fn set_icon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ICON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: IconImage"]
  pub const ICON_IMAGE_OFFSET: usize = 240;
  #[doc = "source-name: IconImage"]
  pub unsafe fn icon_image(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_IMAGE_OFFSET).cast())
  }
  #[doc = "source-name: IconImage"]
  pub unsafe fn set_icon_image(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ICON_IMAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: IconSubFolder"]
  pub const ICON_SUB_FOLDER_OFFSET: usize = 196;
  #[doc = "source-name: IconSubFolder"]
  pub unsafe fn icon_sub_folder(&self) -> crate::native::component::gui::IconSubFolder {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_SUB_FOLDER_OFFSET).cast())
  }
  #[doc = "source-name: IconSubFolder"]
  pub unsafe fn set_icon_sub_folder(&mut self, value: crate::native::component::gui::IconSubFolder) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ICON_SUB_FOLDER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: OuterResNode"]
  pub const OUTER_RES_NODE_OFFSET: usize = 232;
  #[doc = "source-name: OuterResNode"]
  pub unsafe fn outer_res_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OUTER_RES_NODE_OFFSET).cast())
  }
  #[doc = "source-name: OuterResNode"]
  pub unsafe fn set_outer_res_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OUTER_RES_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: QuantityText"]
  pub const QUANTITY_TEXT_OFFSET: usize = 256;
  #[doc = "source-name: QuantityText"]
  pub unsafe fn quantity_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUANTITY_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: QuantityText"]
  pub unsafe fn set_quantity_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::QUANTITY_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: Texture"]
  pub const TEXTURE_OFFSET: usize = 200;
  #[doc = "source-name: Texture"]
  pub unsafe fn texture(&self) -> *mut crate::native::component::gui::AtkUldAsset {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXTURE_OFFSET).cast())
  }
  #[doc = "source-name: Texture"]
  pub unsafe fn set_texture(&mut self, value: *mut crate::native::component::gui::AtkUldAsset) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXTURE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_component_icon_members::AtkComponentIconVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_icon_members::AtkComponentIconVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: _dyeColors"]
  pub const _DYE_COLORS_OFFSET: usize = 264;
  #[doc = "source-name: _dyeColors"]
  pub unsafe fn _dye_colors(&self) -> [crate::native::client::graphics::ByteColor; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DYE_COLORS_OFFSET).cast())
  }
  #[doc = "source-name: _dyeColors"]
  pub unsafe fn set__dye_colors(&mut self, value: [crate::native::client::graphics::ByteColor; 2]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DYE_COLORS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: _indicatorNodes"]
  pub const _INDICATOR_NODES_OFFSET: usize = 272;
  #[doc = "source-name: _indicatorNodes"]
  pub unsafe fn _indicator_nodes(
    &self
  ) -> [crate::native::component::gui::atk_component_icon_members::IndicatorNodesEntry; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_INDICATOR_NODES_OFFSET).cast())
  }
  #[doc = "source-name: _indicatorNodes"]
  pub unsafe fn set__indicator_nodes(
    &mut self,
    value: [crate::native::component::gui::atk_component_icon_members::IndicatorNodesEntry; 2]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_INDICATOR_NODES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: AtkComponentBase.AtkEventListener"]
  pub const BASE_ATK_COMPONENT_BASE_ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase.AtkEventListener"]
  pub unsafe fn base_atk_component_base_atk_event_listener_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkEventListener {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ATK_EVENT_LISTENER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: AtkComponentBase.AtkResNode"]
  pub const BASE_ATK_COMPONENT_BASE_ATK_RES_NODE_OFFSET: usize = 160;
  #[doc = "source-name: AtkComponentBase.AtkResNode"]
  pub unsafe fn base_atk_component_base_atk_res_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ATK_RES_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: AtkComponentBase.ComponentFlags"]
  pub const BASE_ATK_COMPONENT_BASE_COMPONENT_FLAGS_OFFSET: usize = 152;
  #[doc = "source-name: AtkComponentBase.ComponentFlags"]
  pub unsafe fn base_atk_component_base_component_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_COMPONENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: AtkComponentBase.CursorNavigationInfo"]
  pub const BASE_ATK_COMPONENT_BASE_CURSOR_NAVIGATION_INFO_OFFSET: usize = 180;
  #[doc = "source-name: AtkComponentBase.CursorNavigationInfo"]
  pub unsafe fn base_atk_component_base_cursor_navigation_info_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkCursorNavigationInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_CURSOR_NAVIGATION_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: AtkComponentBase.OwnerNode"]
  pub const BASE_ATK_COMPONENT_BASE_OWNER_NODE_OFFSET: usize = 168;
  #[doc = "source-name: AtkComponentBase.OwnerNode"]
  pub unsafe fn base_atk_component_base_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: AtkComponentBase.SoundEffectId"]
  pub const BASE_ATK_COMPONENT_BASE_SOUND_EFFECT_ID_OFFSET: usize = 176;
  #[doc = "source-name: AtkComponentBase.SoundEffectId"]
  pub unsafe fn base_atk_component_base_sound_effect_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: AtkComponentBase.UldManager"]
  pub const BASE_ATK_COMPONENT_BASE_ULD_MANAGER_OFFSET: usize = 8;
  #[doc = "source-name: AtkComponentBase.UldManager"]
  pub unsafe fn base_atk_component_base_uld_manager_ptr(&self) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentIcon {
  #[doc = "source-name: AtkComponentBase.VirtualTable"]
  pub const BASE_ATK_COMPONENT_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase.VirtualTable"]
  pub unsafe fn base_atk_component_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct IconComponentFlags(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: ComboLevel1"]
  pub const COMBO_LEVEL1: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: ComboLevel2"]
  pub const COMBO_LEVEL2: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: ComboLevel3"]
  pub const COMBO_LEVEL3: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: HasComboBorder"]
  pub const HAS_COMBO_BORDER: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: HasFirstDyeChannel"]
  pub const HAS_FIRST_DYE_CHANNEL: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: HasSecondDyeChannel"]
  pub const HAS_SECOND_DYE_CHANNEL: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: IsBeingDragged"]
  pub const IS_BEING_DRAGGED: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: IsCommandPanelShortcut"]
  pub const IS_COMMAND_PANEL_SHORTCUT: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: IsDisabled"]
  pub const IS_DISABLED: Self = Self(8192);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: IsDyeLocked"]
  pub const IS_DYE_LOCKED: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: IsGlamoured"]
  pub const IS_GLAMOURED: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: IsIconLoading"]
  pub const IS_ICON_LOADING: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: IsMacro"]
  pub const IS_MACRO: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: IsRecipe"]
  pub const IS_RECIPE: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  #[doc = "source-name: Unk14"]
  pub const UNK14: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconComponentFlags {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_f2d9f4c82e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentIcon, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f2d9f4c82ef0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentIcon =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: GetFrameLabelId
  /// Generated native callable for GetFrameLabelId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_frame_label_id_7e5be6c0dc<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7e5be6c0dcc7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: IsIconLoaded
  /// Generated native callable for IsIconLoaded.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_icon_loaded_f1e3c2ea89<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f1e3c2ea89af>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: LoadIcon
  /// Generated native callable for LoadIcon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_icon_1e58eb47d5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    icon_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1e58eb47d5d8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, icon_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: LoadLocalizedIcon
  /// Generated native callable for LoadLocalizedIcon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_localized_icon_1dabea4574<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    info: *mut crate::native::component::gui::atk_component_icon_members::LocalizedIconInfo
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1dabea45740e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::atk_component_icon_members::LocalizedIconInfo
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, info) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetComboBorder
  /// Generated native callable for SetComboBorder.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_combo_border_ff3af8d4ff<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enable: u8,
    forced: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ff3af8d4ff83>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enable, forced) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetComboLevel
  /// Generated native callable for SetComboLevel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_combo_level_226102649c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enable: u8,
    level: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_226102649cf9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enable, level) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetCooldownProgress
  /// Generated native callable for SetCooldownProgress.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_cooldown_progress_f6fe37559b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    progress: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f6fe37559b41>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, progress) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetFrameLabelId
  /// Generated native callable for SetFrameLabelId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_frame_label_id_f66fa08f50<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    timeline_id: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f66fa08f50e9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, timeline_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetHasFirstDyeChannel
  /// Generated native callable for SetHasFirstDyeChannel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_has_first_dye_channel_a796261abe<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a796261abe54>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetHasSecondDyeChannel
  /// Generated native callable for SetHasSecondDyeChannel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_has_second_dye_channel_9a0092cfb8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9a0092cfb868>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetIconImageDisableState
  /// Generated native callable for SetIconImageDisableState.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_icon_image_disable_state_22325537ee<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    disabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_22325537ee2f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, disabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetIsCommandPanelShortcut
  /// Generated native callable for SetIsCommandPanelShortcut.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_is_command_panel_shortcut_d8938f29ee<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d8938f29ee54>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetIsDyeLocked
  /// Generated native callable for SetIsDyeLocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_is_dye_locked_a25033c511<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a25033c51189>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetIsGlamoured
  /// Generated native callable for SetIsGlamoured.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_is_glamoured_7538ba252a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7538ba252ab3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetIsMacro
  /// Generated native callable for SetIsMacro.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_is_macro_6a629d086c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6a629d086c16>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetIsRecipe
  /// Generated native callable for SetIsRecipe.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_is_recipe_ff07273289<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ff0727328953>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetOuterResNode
  /// Generated native callable for SetOuterResNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_outer_res_node_98038c1f6f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node: *mut crate::native::component::gui::AtkResNode
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_98038c1f6fef>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkResNode
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, node) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetTimelineState
  /// Generated native callable for SetTimelineState.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_timeline_state_8313fd95d8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    keyframe_value: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8313fd95d85f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, keyframe_value) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: SetUnk14
  /// Generated native callable for SetUnk14.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_unk14_f2279fe58c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f2279fe58cb4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: UnloadIcon
  /// Generated native callable for UnloadIcon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn unload_icon_95e64cbb73<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_95e64cbb73c2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentIcon {
  /// source-name: UpdateIndicator
  /// Generated native callable for UpdateIndicator.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_indicator_c82ac9eeeb<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c82ac9eeebf1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}