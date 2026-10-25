// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkInputManager {
  #[doc = "source-name: TextInput"]
  pub text_input: *mut crate::native::component::gui::AtkTextInput,
  #[doc = "source-name: _savedMouseClicksCollisionNodes"]
  pub _saved_mouse_clicks_collision_nodes:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcollisionnode; 2],
  pub __pad_0: [u8; 40],
  #[doc = "source-name: _savedMouseClicks"]
  pub _saved_mouse_clicks: [crate::native::component::gui::atk_input_manager_members::SavedMouseClick; 2],
  pub __pad_1: [u8; 48],
  #[doc = "source-name: _focusList"]
  pub _focus_list: [crate::native::component::gui::atk_input_manager_members::FocusEntry; 256],
  #[doc = "source-name: FocusedNode"]
  pub focused_node: *mut crate::native::component::gui::AtkResNode,
  pub __pad_2: [u8; 12],
  #[doc = "source-name: FocusListIndex"]
  pub focus_list_index: i16,
  #[doc = "source-name: IsTextInputActive"]
  pub is_text_input_active: u8,
  pub __tail: [u8; 9]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkInputManager {
  /// source-name: HandleFocus
  /// Generated native callable for HandleFocus.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_focus_a3941c042e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    unit_manager: *mut crate::native::client::ui::RaptureAtkUnitManager,
    focus_entry: *mut crate::native::component::gui::atk_input_manager_members::FocusEntry,
    event_data: *mut crate::native::component::gui::atk_event_dispatcher_members::Event
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a3941c042ed9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::RaptureAtkUnitManager,
        *mut crate::native::component::gui::atk_input_manager_members::FocusEntry,
        *mut crate::native::component::gui::atk_event_dispatcher_members::Event
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, unit_manager, focus_entry, event_data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkInputManager {
  /// source-name: HandleInput
  /// Generated native callable for HandleInput.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_input_78c3f3a5f6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    unit_manager: *mut crate::native::component::gui::AtkUnitManager,
    collision_manager: *mut crate::native::component::gui::AtkCollisionManager
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_78c3f3a5f6fe>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkUnitManager,
        *mut crate::native::component::gui::AtkCollisionManager
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, unit_manager, collision_manager) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkInputManager {
  /// source-name: SetFocus
  /// Generated native callable for SetFocus.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_focus_d218e08f0b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node: *mut crate::native::component::gui::AtkResNode,
    addon: *mut crate::native::component::gui::AtkUnitBase,
    focus_param: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d218e08f0bde>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkResNode,
        *mut crate::native::component::gui::AtkUnitBase,
        i32
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, node, addon, focus_param) });
    }
  }
}