// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PreviewController {
  pub __storage: [u8; 184]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: AtkEventListener"]
  pub const ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn atk_event_listener(&self) -> crate::native::component::gui::AtkEventListener {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn set_atk_event_listener(&mut self, value: crate::native::component::gui::AtkEventListener) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: AtkStagePtr"]
  pub const ATK_STAGE_PTR_OFFSET: usize = 8;
  #[doc = "source-name: AtkStagePtr"]
  pub unsafe fn atk_stage_ptr(&self) -> *mut crate::native::component::gui::AtkStage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_STAGE_PTR_OFFSET).cast())
  }
  #[doc = "source-name: AtkStagePtr"]
  pub unsafe fn set_atk_stage_ptr(&mut self, value: *mut crate::native::component::gui::AtkStage) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_STAGE_PTR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: CallbackBaseId"]
  pub const CALLBACK_BASE_ID_OFFSET: usize = 64;
  #[doc = "source-name: CallbackBaseId"]
  pub unsafe fn callback_base_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_BASE_ID_OFFSET).cast())
  }
  #[doc = "source-name: CallbackBaseId"]
  pub unsafe fn set_callback_base_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CALLBACK_BASE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: CharacterDisplayModeCheckBox"]
  pub const CHARACTER_DISPLAY_MODE_CHECK_BOX_OFFSET: usize = 32;
  #[doc = "source-name: CharacterDisplayModeCheckBox"]
  pub unsafe fn character_display_mode_check_box(&self) -> *mut crate::native::component::gui::AtkComponentCheckBox {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CHARACTER_DISPLAY_MODE_CHECK_BOX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CharacterDisplayModeCheckBox"]
  pub unsafe fn set_character_display_mode_check_box(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentCheckBox
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARACTER_DISPLAY_MODE_CHECK_BOX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: CharacterDisplayModeTooltipText"]
  pub const CHARACTER_DISPLAY_MODE_TOOLTIP_TEXT_OFFSET: usize = 80;
  #[doc = "source-name: CharacterDisplayModeTooltipText"]
  pub unsafe fn character_display_mode_tooltip_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CHARACTER_DISPLAY_MODE_TOOLTIP_TEXT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CharacterDisplayModeTooltipText"]
  pub unsafe fn set_character_display_mode_tooltip_text(
    &mut self,
    value: crate::native::client::system::string::Utf8String
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARACTER_DISPLAY_MODE_TOOLTIP_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: CollisionNode"]
  pub const COLLISION_NODE_OFFSET: usize = 40;
  #[doc = "source-name: CollisionNode"]
  pub unsafe fn collision_node(&self) -> *mut crate::native::component::gui::AtkCollisionNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLISION_NODE_OFFSET).cast())
  }
  #[doc = "source-name: CollisionNode"]
  pub unsafe fn set_collision_node(&mut self, value: *mut crate::native::component::gui::AtkCollisionNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLLISION_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: Component"]
  pub const COMPONENT_OFFSET: usize = 16;
  #[doc = "source-name: Component"]
  pub unsafe fn component(&self) -> *mut crate::native::component::gui::AtkComponentBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPONENT_OFFSET).cast())
  }
  #[doc = "source-name: Component"]
  pub unsafe fn set_component(&mut self, value: *mut crate::native::component::gui::AtkComponentBase) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COMPONENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: DragButton"]
  pub const DRAG_BUTTON_OFFSET: usize = 68;
  #[doc = "source-name: DragButton"]
  pub unsafe fn drag_button(&self) -> crate::native::client::ui::preview_controller_members::DragButtonType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: DragButton"]
  pub unsafe fn set_drag_button(
    &mut self,
    value: crate::native::client::ui::preview_controller_members::DragButtonType
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAG_BUTTON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: DragStartPosX"]
  pub const DRAG_START_POS_X_OFFSET: usize = 72;
  #[doc = "source-name: DragStartPosX"]
  pub unsafe fn drag_start_pos_x(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_START_POS_X_OFFSET).cast())
  }
  #[doc = "source-name: DragStartPosX"]
  pub unsafe fn set_drag_start_pos_x(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DRAG_START_POS_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: DragStartPosY"]
  pub const DRAG_START_POS_Y_OFFSET: usize = 74;
  #[doc = "source-name: DragStartPosY"]
  pub unsafe fn drag_start_pos_y(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_START_POS_Y_OFFSET).cast())
  }
  #[doc = "source-name: DragStartPosY"]
  pub unsafe fn set_drag_start_pos_y(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DRAG_START_POS_Y_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: OwnerAddon"]
  pub const OWNER_ADDON_OFFSET: usize = 48;
  #[doc = "source-name: OwnerAddon"]
  pub unsafe fn owner_addon(&self) -> *mut crate::native::component::gui::AtkUnitBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_ADDON_OFFSET).cast())
  }
  #[doc = "source-name: OwnerAddon"]
  pub unsafe fn set_owner_addon(&mut self, value: *mut crate::native::component::gui::AtkUnitBase) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OWNER_ADDON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: ResetButton"]
  pub const RESET_BUTTON_OFFSET: usize = 24;
  #[doc = "source-name: ResetButton"]
  pub unsafe fn reset_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESET_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: ResetButton"]
  pub unsafe fn set_reset_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RESET_BUTTON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: Unk38Addon"]
  pub const UNK38_ADDON_OFFSET: usize = 56;
  #[doc = "source-name: Unk38Addon"]
  pub unsafe fn unk38_addon(&self) -> *mut crate::native::component::gui::AtkUnitBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK38_ADDON_OFFSET).cast())
  }
  #[doc = "source-name: Unk38Addon"]
  pub unsafe fn set_unk38_addon(&mut self, value: *mut crate::native::component::gui::AtkUnitBase) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK38_ADDON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::preview_controller_members::PreviewControllerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::preview_controller_members::PreviewControllerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PreviewController {
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub const BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub unsafe fn base_atk_event_listener_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_event_listener_members::AtkEventListenerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::PreviewController {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_c9bb690c43<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    atk_stage: *mut crate::native::component::gui::AtkStage
  ) -> Result<*mut crate::native::client::ui::PreviewController, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c9bb690c4352>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkStage
      ) -> *mut crate::native::client::ui::PreviewController =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, atk_stage) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::PreviewController {
  /// source-name: Detach
  /// Generated native callable for Detach.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn detach_acfe7c98b4<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_acfe7c98b43d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::PreviewController {
  /// source-name: SetCharacterDisplayMode
  /// Generated native callable for SetCharacterDisplayMode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_character_display_mode_01fc626636<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_01fc62663633>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::PreviewController {
  /// source-name: SetCharacterDisplayModeCheckBox
  /// Generated native callable for SetCharacterDisplayModeCheckBox.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_character_display_mode_check_box_3d5d9dea27<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    checkbox: *mut crate::native::component::gui::AtkComponentCheckBox,
    addon_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3d5d9dea276a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkComponentCheckBox,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, checkbox, addon_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::PreviewController {
  /// source-name: SetOwnerAddon
  /// Generated native callable for SetOwnerAddon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_owner_addon_191978b4dd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon: *mut crate::native::component::gui::AtkUnitBase,
    callback_base_id: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_191978b4ddcc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkUnitBase,
        i32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, addon, callback_base_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::PreviewController {
  /// source-name: SetPortraitComponent
  /// Generated native callable for SetPortraitComponent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_portrait_component_7f760ce28e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    component: *mut crate::native::component::gui::AtkResNode
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7f760ce28ec0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkResNode
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, component) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::PreviewController {
  /// source-name: SetPreviewComponent
  /// Generated native callable for SetPreviewComponent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_preview_component_27d40fff65<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    component: *mut crate::native::component::gui::AtkResNode
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_27d40fff652f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkResNode
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, component) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::PreviewController {
  /// source-name: SetPreviewErrorVisibility
  /// Generated native callable for SetPreviewErrorVisibility.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_preview_error_visibility_6dd8e487df<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    visible: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6dd8e487dffe>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, visible) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::PreviewController {
  /// source-name: SetPreviewTexture
  /// Generated native callable for SetPreviewTexture.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_preview_texture_ea36b23746<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    texture: *mut crate::native::client::graphics::kernel::Texture
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ea36b237465c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::kernel::Texture
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, texture) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::PreviewController {
  /// source-name: SetResetButton
  /// Generated native callable for SetResetButton.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_reset_button_9333292855<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    button: *mut crate::native::component::gui::AtkComponentButton,
    addon_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9333292855a1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkComponentButton,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, button, addon_id) });
    }
  }
}