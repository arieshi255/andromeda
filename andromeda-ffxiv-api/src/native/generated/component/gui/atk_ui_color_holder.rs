// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkUIColorHolder {
  #[doc = "source-name: ExdModule"]
  pub exd_module: *mut crate::native::component::exd::ExdModule,
  #[doc = "source-name: UIColorSheetName"]
  pub ui_color_sheet_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: SetupState"]
  pub setup_state: u32,
  #[doc = "source-name: ActiveColorThemeType"]
  pub active_color_theme_type: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: UIColors"]
  pub ui_colors: crate::native::std::StdVector__ffxivclientstructs_ffxiv_component_gui_atkuicolorholder_uicolor,
  #[doc = "source-name: UIColorGroups"]
  pub ui_color_groups:
    crate::native::std::StdList__ffxivclientstructs_ffxiv_component_gui_atkuicolorholder_uicolorgroup
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUIColorHolder {
  /// source-name: GetColor
  /// Generated native callable for GetColor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_color_9bdf5bbc4e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    use_theme_color: u8,
    id: u32
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9bdf5bbc4e02>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u32) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, use_theme_color, id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUIColorHolder {
  /// source-name: SetActiveColorThemeType
  /// Generated native callable for SetActiveColorThemeType.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_active_color_theme_type_9bf3831e8f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    theme_type: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9bf3831e8fb3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, theme_type) });
    }
  }
}