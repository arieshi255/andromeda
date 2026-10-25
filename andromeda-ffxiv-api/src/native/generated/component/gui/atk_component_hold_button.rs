// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentHoldButton {
  pub __storage: [u8; 288]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton"]
  pub const ATK_COMPONENT_BUTTON_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentButton"]
  pub unsafe fn atk_component_button(&self) -> crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_COMPONENT_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: AtkComponentButton"]
  pub unsafe fn set_atk_component_button(&mut self, value: crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_COMPONENT_BUTTON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: DecreaseRate"]
  pub const DECREASE_RATE_OFFSET: usize = 264;
  #[doc = "source-name: DecreaseRate"]
  pub unsafe fn decrease_rate(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DECREASE_RATE_OFFSET).cast())
  }
  #[doc = "source-name: DecreaseRate"]
  pub unsafe fn set_decrease_rate(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DECREASE_RATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: Duration"]
  pub const DURATION_OFFSET: usize = 260;
  #[doc = "source-name: Duration"]
  pub unsafe fn duration(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DURATION_OFFSET).cast())
  }
  #[doc = "source-name: Duration"]
  pub unsafe fn set_duration(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DURATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: IsEventFired"]
  pub const IS_EVENT_FIRED_OFFSET: usize = 257;
  #[doc = "source-name: IsEventFired"]
  pub unsafe fn is_event_fired(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_EVENT_FIRED_OFFSET).cast())
  }
  #[doc = "source-name: IsEventFired"]
  pub unsafe fn set_is_event_fired(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_EVENT_FIRED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: IsTargetReached"]
  pub const IS_TARGET_REACHED_OFFSET: usize = 256;
  #[doc = "source-name: IsTargetReached"]
  pub unsafe fn is_target_reached(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_TARGET_REACHED_OFFSET).cast())
  }
  #[doc = "source-name: IsTargetReached"]
  pub unsafe fn set_is_target_reached(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_TARGET_REACHED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: Progress"]
  pub const PROGRESS_OFFSET: usize = 268;
  #[doc = "source-name: Progress"]
  pub unsafe fn progress(&self) -> crate::native::component::gui::atk_component_hold_button_members::ProgressState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_OFFSET).cast())
  }
  #[doc = "source-name: Progress"]
  pub unsafe fn set_progress(
    &mut self,
    value: crate::native::component::gui::atk_component_hold_button_members::ProgressState
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PROGRESS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: ProgressImageNode"]
  pub const PROGRESS_IMAGE_NODE_OFFSET: usize = 248;
  #[doc = "source-name: ProgressImageNode"]
  pub unsafe fn progress_image_node(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_IMAGE_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ProgressImageNode"]
  pub unsafe fn set_progress_image_node(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PROGRESS_IMAGE_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: ProgressResNode"]
  pub const PROGRESS_RES_NODE_OFFSET: usize = 240;
  #[doc = "source-name: ProgressResNode"]
  pub unsafe fn progress_res_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_RES_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ProgressResNode"]
  pub unsafe fn set_progress_res_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PROGRESS_RES_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_component_hold_button_members::AtkComponentHoldButtonVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_hold_button_members::AtkComponentHoldButtonVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.AtkComponentBase"]
  pub const BASE_ATK_COMPONENT_BUTTON_ATK_COMPONENT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentButton.AtkComponentBase"]
  pub unsafe fn base_atk_component_button_atk_component_base_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkComponentBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_ATK_COMPONENT_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.AtkResNode"]
  pub const BASE_ATK_COMPONENT_BUTTON_ATK_RES_NODE_OFFSET: usize = 160;
  #[doc = "source-name: AtkComponentButton.AtkResNode"]
  pub unsafe fn base_atk_component_button_atk_res_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_ATK_RES_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.Bottom"]
  pub const BASE_ATK_COMPONENT_BUTTON_BOTTOM_OFFSET: usize = 198;
  #[doc = "source-name: AtkComponentButton.Bottom"]
  pub unsafe fn base_atk_component_button_bottom_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_BOTTOM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.ButtonBGNode"]
  pub const BASE_ATK_COMPONENT_BUTTON_BUTTON_BG_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AtkComponentButton.ButtonBGNode"]
  pub unsafe fn base_atk_component_button_button_bg_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_BUTTON_BG_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.ButtonTextNode"]
  pub const BASE_ATK_COMPONENT_BUTTON_BUTTON_TEXT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AtkComponentButton.ButtonTextNode"]
  pub unsafe fn base_atk_component_button_button_text_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkTextNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_BUTTON_TEXT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.ComponentFlags"]
  pub const BASE_ATK_COMPONENT_BUTTON_COMPONENT_FLAGS_OFFSET: usize = 152;
  #[doc = "source-name: AtkComponentButton.ComponentFlags"]
  pub unsafe fn base_atk_component_button_component_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_COMPONENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.CursorNavigationInfo"]
  pub const BASE_ATK_COMPONENT_BUTTON_CURSOR_NAVIGATION_INFO_OFFSET: usize = 180;
  #[doc = "source-name: AtkComponentButton.CursorNavigationInfo"]
  pub unsafe fn base_atk_component_button_cursor_navigation_info_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkCursorNavigationInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_CURSOR_NAVIGATION_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.Flags"]
  pub const BASE_ATK_COMPONENT_BUTTON_FLAGS_OFFSET: usize = 232;
  #[doc = "source-name: AtkComponentButton.Flags"]
  pub unsafe fn base_atk_component_button_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.Left"]
  pub const BASE_ATK_COMPONENT_BUTTON_LEFT_OFFSET: usize = 192;
  #[doc = "source-name: AtkComponentButton.Left"]
  pub unsafe fn base_atk_component_button_left_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_LEFT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.OwnerNode"]
  pub const BASE_ATK_COMPONENT_BUTTON_OWNER_NODE_OFFSET: usize = 168;
  #[doc = "source-name: AtkComponentButton.OwnerNode"]
  pub unsafe fn base_atk_component_button_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.Right"]
  pub const BASE_ATK_COMPONENT_BUTTON_RIGHT_OFFSET: usize = 196;
  #[doc = "source-name: AtkComponentButton.Right"]
  pub unsafe fn base_atk_component_button_right_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_RIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.SoundEffectId"]
  pub const BASE_ATK_COMPONENT_BUTTON_SOUND_EFFECT_ID_OFFSET: usize = 176;
  #[doc = "source-name: AtkComponentButton.SoundEffectId"]
  pub unsafe fn base_atk_component_button_sound_effect_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.Top"]
  pub const BASE_ATK_COMPONENT_BUTTON_TOP_OFFSET: usize = 194;
  #[doc = "source-name: AtkComponentButton.Top"]
  pub unsafe fn base_atk_component_button_top_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_TOP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.UldManager"]
  pub const BASE_ATK_COMPONENT_BUTTON_ULD_MANAGER_OFFSET: usize = 8;
  #[doc = "source-name: AtkComponentButton.UldManager"]
  pub unsafe fn base_atk_component_button_uld_manager_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentHoldButton {
  #[doc = "source-name: AtkComponentButton.VirtualTable"]
  pub const BASE_ATK_COMPONENT_BUTTON_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentButton.VirtualTable"]
  pub unsafe fn base_atk_component_button_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentHoldButton {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_ed6b236af0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentHoldButton, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ed6b236af083>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentHoldButton =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}