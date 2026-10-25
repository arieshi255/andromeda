// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentListItemPopulator {
  #[doc = "source-name: EventListener"]
  pub event_listener: *mut crate::native::component::gui::AtkEventListener,
  #[doc = "source-name: PopulateWithRenderer"]
  pub populate_with_renderer: u64,
  #[doc = "source-name: Populate"]
  pub populate: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemPopulator {
  pub const POPULATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemPopulator.ListItemInfo),None:pointer(pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode)))->void";
  pub const POPULATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const POPULATE_WITH_RENDERER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener),None:int,None:pointer(pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode)),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemRenderer))->void";
  pub const POPULATE_WITH_RENDERER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentListItemPopulator {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  /// Function-pointer values are nullable Win64 callbacks; callback code, state, userdata, and backing modules must remain valid for every later native use, including uses after registration returns.
  /// The caller must explicitly unregister and quiesce native retention before releasing callback resources; no automatic lifetime or unwind guarantee is provided.
  pub unsafe fn ctor_8e5febea28<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    event_listener: *mut crate::native::component::gui::AtkEventListener,
    populate: Option<
      unsafe extern "win64" fn(
        *mut crate::native::component::gui::AtkEventListener,
        *mut crate::native::component::gui::atk_component_list_item_populator_members::ListItemInfo,
        *mut *mut crate::native::component::gui::AtkResNode
      ) -> ()
    >
  ) -> Result<*mut crate::native::component::gui::AtkComponentListItemPopulator, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8e5febea2865>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::component::gui::AtkEventListener, Option<unsafe extern "win64" fn(*mut crate::native::component::gui::AtkEventListener, *mut crate::native::component::gui::atk_component_list_item_populator_members::ListItemInfo, *mut *mut crate::native::component::gui::AtkResNode) -> ()>) -> *mut crate::native::component::gui::AtkComponentListItemPopulator = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, event_listener, populate) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentListItemPopulator {
  /// source-name: CtorWithRenderer
  /// Generated native callable for CtorWithRenderer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  /// Function-pointer values are nullable Win64 callbacks; callback code, state, userdata, and backing modules must remain valid for every later native use, including uses after registration returns.
  /// The caller must explicitly unregister and quiesce native retention before releasing callback resources; no automatic lifetime or unwind guarantee is provided.
  pub unsafe fn ctor_with_renderer_1cec165666<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    event_listener: *mut crate::native::component::gui::AtkEventListener,
    populate_with_renderer: Option<
      unsafe extern "win64" fn(
        *mut crate::native::component::gui::AtkEventListener,
        i32,
        *mut *mut crate::native::component::gui::AtkResNode,
        *mut crate::native::component::gui::AtkComponentListItemRenderer
      ) -> ()
    >
  ) -> Result<*mut crate::native::component::gui::AtkComponentListItemPopulator, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1cec16566660>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::component::gui::AtkEventListener, Option<unsafe extern "win64" fn(*mut crate::native::component::gui::AtkEventListener, i32, *mut *mut crate::native::component::gui::AtkResNode, *mut crate::native::component::gui::AtkComponentListItemRenderer) -> ()>) -> *mut crate::native::component::gui::AtkComponentListItemPopulator = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, event_listener, populate_with_renderer) });
    }
  }
}