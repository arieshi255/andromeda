// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTextInputEventInterface {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::component::gui::atk_text_input_members::atk_text_input_event_interface_members::AtkTextInputEventInterfaceVirtualTable,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct KeyModifiers {
  #[doc = "source-name: IsControlDown"]
  pub is_control_down: u8,
  #[doc = "source-name: IsShiftDown"]
  pub is_shift_down: u8,
  #[doc = "source-name: IsAltDown"]
  pub is_alt_down: u8,
  #[doc = "source-name: IsCapitalDown"]
  pub is_capital_down: u8,
  #[doc = "source-name: IsNumlockDown"]
  pub is_numlock_down: u8,
  #[doc = "source-name: IsScrollDown"]
  pub is_scroll_down: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TextSelectionInfo {
  #[doc = "source-name: CharactersAdded"]
  pub characters_added: i16,
  #[doc = "source-name: SelectionStart"]
  pub selection_start: u16,
  #[doc = "source-name: SelectionEnd"]
  pub selection_end: u16,
  #[doc = "source-name: StringLength"]
  pub string_length: u16,
  #[doc = "source-name: String1"]
  pub string1: *mut crate::native::client::system::string::Utf8String,
  #[doc = "source-name: String2"]
  pub string2: *mut crate::native::client::system::string::Utf8String
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_text_input_members::AtkTextInputEventInterface {
  /// source-name: GetOwnerNode
  /// Generated native callable for GetOwnerNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_owner_node_6388cf9e22<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6388cf9e2269>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkResNode =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_text_input_members::AtkTextInputEventInterface {
  /// source-name: UpdateTextSelection
  /// Generated native callable for UpdateTextSelection.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_text_selection_d91dd79023<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    selection_info: *mut crate::native::component::gui::atk_text_input_members::TextSelectionInfo
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d91dd79023cb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::atk_text_input_members::TextSelectionInfo
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, selection_info) });
    }
  }
}