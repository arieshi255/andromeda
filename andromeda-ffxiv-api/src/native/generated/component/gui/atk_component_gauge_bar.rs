// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentGaugeBar {
  pub __storage: [u8; 424]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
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
impl AtkComponentGaugeBar {
  #[doc = "source-name: BackdropImageNode"]
  pub const BACKDROP_IMAGE_NODE_OFFSET: usize = 288;
  #[doc = "source-name: BackdropImageNode"]
  pub unsafe fn backdrop_image_node(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BACKDROP_IMAGE_NODE_OFFSET).cast())
  }
  #[doc = "source-name: BackdropImageNode"]
  pub unsafe fn set_backdrop_image_node(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BACKDROP_IMAGE_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: BorderNineGridNode"]
  pub const BORDER_NINE_GRID_NODE_OFFSET: usize = 384;
  #[doc = "source-name: BorderNineGridNode"]
  pub unsafe fn border_nine_grid_node(&self) -> *mut crate::native::component::gui::AtkNineGridNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BORDER_NINE_GRID_NODE_OFFSET).cast())
  }
  #[doc = "source-name: BorderNineGridNode"]
  pub unsafe fn set_border_nine_grid_node(&mut self, value: *mut crate::native::component::gui::AtkNineGridNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BORDER_NINE_GRID_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: MarginX"]
  pub const MARGIN_X_OFFSET: usize = 416;
  #[doc = "source-name: MarginX"]
  pub unsafe fn margin_x(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MARGIN_X_OFFSET).cast())
  }
  #[doc = "source-name: MarginX"]
  pub unsafe fn set_margin_x(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MARGIN_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: MaxFillPositionX"]
  pub const MAX_FILL_POSITION_X_OFFSET: usize = 418;
  #[doc = "source-name: MaxFillPositionX"]
  pub unsafe fn max_fill_position_x(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_FILL_POSITION_X_OFFSET).cast())
  }
  #[doc = "source-name: MaxFillPositionX"]
  pub unsafe fn set_max_fill_position_x(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAX_FILL_POSITION_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: MaxValue"]
  pub const MAX_VALUE_OFFSET: usize = 404;
  #[doc = "source-name: MaxValue"]
  pub unsafe fn max_value(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: MaxValue"]
  pub unsafe fn set_max_value(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_VALUE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: MinValue"]
  pub const MIN_VALUE_OFFSET: usize = 400;
  #[doc = "source-name: MinValue"]
  pub unsafe fn min_value(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MIN_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: MinValue"]
  pub unsafe fn set_min_value(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MIN_VALUE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: ParameterTextNode"]
  pub const PARAMETER_TEXT_NODE_OFFSET: usize = 392;
  #[doc = "source-name: ParameterTextNode"]
  pub unsafe fn parameter_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARAMETER_TEXT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ParameterTextNode"]
  pub unsafe fn set_parameter_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PARAMETER_TEXT_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: PrimaryFill"]
  pub const PRIMARY_FILL_OFFSET: usize = 296;
  #[doc = "source-name: PrimaryFill"]
  pub unsafe fn primary_fill(&self) -> crate::native::component::gui::atk_component_gauge_bar_members::GaugeFill {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PRIMARY_FILL_OFFSET).cast())
  }
  #[doc = "source-name: PrimaryFill"]
  pub unsafe fn set_primary_fill(
    &mut self,
    value: crate::native::component::gui::atk_component_gauge_bar_members::GaugeFill
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PRIMARY_FILL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: RestedExpNode"]
  pub const RESTED_EXP_NODE_OFFSET: usize = 376;
  #[doc = "source-name: RestedExpNode"]
  pub unsafe fn rested_exp_node(&self) -> *mut crate::native::component::gui::AtkNineGridNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESTED_EXP_NODE_OFFSET).cast())
  }
  #[doc = "source-name: RestedExpNode"]
  pub unsafe fn set_rested_exp_node(&mut self, value: *mut crate::native::component::gui::AtkNineGridNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESTED_EXP_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: SecondaryFill"]
  pub const SECONDARY_FILL_OFFSET: usize = 320;
  #[doc = "source-name: SecondaryFill"]
  pub unsafe fn secondary_fill(&self) -> crate::native::component::gui::atk_component_gauge_bar_members::GaugeFill {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SECONDARY_FILL_OFFSET).cast())
  }
  #[doc = "source-name: SecondaryFill"]
  pub unsafe fn set_secondary_fill(
    &mut self,
    value: crate::native::component::gui::atk_component_gauge_bar_members::GaugeFill
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SECONDARY_FILL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: SecondaryOverflow"]
  pub const SECONDARY_OVERFLOW_OFFSET: usize = 344;
  #[doc = "source-name: SecondaryOverflow"]
  pub unsafe fn secondary_overflow(&self) -> crate::native::component::gui::atk_component_gauge_bar_members::GaugeFill {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SECONDARY_OVERFLOW_OFFSET).cast())
  }
  #[doc = "source-name: SecondaryOverflow"]
  pub unsafe fn set_secondary_overflow(
    &mut self,
    value: crate::native::component::gui::atk_component_gauge_bar_members::GaugeFill
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SECONDARY_OVERFLOW_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: SecondaryOverflowMaxIcon"]
  pub const SECONDARY_OVERFLOW_MAX_ICON_OFFSET: usize = 368;
  #[doc = "source-name: SecondaryOverflowMaxIcon"]
  pub unsafe fn secondary_overflow_max_icon(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SECONDARY_OVERFLOW_MAX_ICON_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SecondaryOverflowMaxIcon"]
  pub unsafe fn set_secondary_overflow_max_icon(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SECONDARY_OVERFLOW_MAX_ICON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: _transitionData"]
  pub const _TRANSITION_DATA_OFFSET: usize = 192;
  #[doc = "source-name: _transitionData"]
  pub unsafe fn _transition_data(
    &self
  ) -> [crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransitionData; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TRANSITION_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _transitionData"]
  pub unsafe fn set__transition_data(
    &mut self,
    value: [crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransitionData; 2]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TRANSITION_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
  #[doc = "source-name: _values"]
  pub const _VALUES_OFFSET: usize = 256;
  #[doc = "source-name: _values"]
  pub unsafe fn _values(&self) -> [crate::native::component::gui::atk_component_gauge_bar_members::GaugeValue; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_VALUES_OFFSET).cast())
  }
  #[doc = "source-name: _values"]
  pub unsafe fn set__values(
    &mut self,
    value: [crate::native::component::gui::atk_component_gauge_bar_members::GaugeValue; 2]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_VALUES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentGaugeBar {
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
impl AtkComponentGaugeBar {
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
impl AtkComponentGaugeBar {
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
impl AtkComponentGaugeBar {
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
impl AtkComponentGaugeBar {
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
impl AtkComponentGaugeBar {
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
impl AtkComponentGaugeBar {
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
impl AtkComponentGaugeBar {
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
impl crate::native::component::gui::AtkComponentGaugeBar {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_ef9e0ff3eb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentGaugeBar, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ef9e0ff3eb7a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentGaugeBar =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentGaugeBar {
  /// source-name: SetGaugeRange
  /// Generated native callable for SetGaugeRange.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_gauge_range_dff379ce6c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    value: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dff379ce6c49>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, value) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentGaugeBar {
  /// source-name: SetGaugeValue
  /// Generated native callable for SetGaugeValue.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_gauge_value_fd8dd51b43<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    value: i32,
    secondary_value: i32,
    instant: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fd8dd51b43f9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, value, secondary_value, instant) });
    }
  }
}