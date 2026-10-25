// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WKSResearchModule {
  pub __storage: [u8; 200]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSResearchModule {
  #[doc = "source-name: IsLoaded"]
  pub const IS_LOADED_OFFSET: usize = 192;
  #[doc = "source-name: IsLoaded"]
  pub unsafe fn is_loaded(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_LOADED_OFFSET).cast())
  }
  #[doc = "source-name: IsLoaded"]
  pub unsafe fn set_is_loaded(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_LOADED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSResearchModule {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::wks::wks_research_module_members::WKSResearchModuleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::wks::wks_research_module_members::WKSResearchModuleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSResearchModule {
  #[doc = "source-name: WKSModuleBase"]
  pub const WKS_MODULE_BASE_OFFSET: usize = 0;
  #[doc = "source-name: WKSModuleBase"]
  pub unsafe fn wks_module_base(&self) -> crate::native::client::game::wks::WKSModuleBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WKS_MODULE_BASE_OFFSET).cast())
  }
  #[doc = "source-name: WKSModuleBase"]
  pub unsafe fn set_wks_module_base(&mut self, value: crate::native::client::game::wks::WKSModuleBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WKS_MODULE_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSResearchModule {
  #[doc = "source-name: _analysis"]
  pub const _ANALYSIS_OFFSET: usize = 8;
  #[doc = "source-name: _analysis"]
  pub unsafe fn _analysis(&self) -> [u16; 77] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ANALYSIS_OFFSET).cast())
  }
  #[doc = "source-name: _analysis"]
  pub unsafe fn set__analysis(&mut self, value: [u16; 77]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ANALYSIS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSResearchModule {
  #[doc = "source-name: _currentStages"]
  pub const _CURRENT_STAGES_OFFSET: usize = 162;
  #[doc = "source-name: _currentStages"]
  pub unsafe fn _current_stages(&self) -> [u8; 11] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CURRENT_STAGES_OFFSET).cast())
  }
  #[doc = "source-name: _currentStages"]
  pub unsafe fn set__current_stages(&mut self, value: [u8; 11]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CURRENT_STAGES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSResearchModule {
  #[doc = "source-name: _ratePercentages"]
  pub const _RATE_PERCENTAGES_OFFSET: usize = 184;
  #[doc = "source-name: _ratePercentages"]
  pub unsafe fn _rate_percentages(&self) -> [u16; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_RATE_PERCENTAGES_OFFSET).cast())
  }
  #[doc = "source-name: _ratePercentages"]
  pub unsafe fn set__rate_percentages(&mut self, value: [u16; 2]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_RATE_PERCENTAGES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSResearchModule {
  #[doc = "source-name: _unlockedStages"]
  pub const _UNLOCKED_STAGES_OFFSET: usize = 173;
  #[doc = "source-name: _unlockedStages"]
  pub unsafe fn _unlocked_stages(&self) -> [u8; 11] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNLOCKED_STAGES_OFFSET).cast())
  }
  #[doc = "source-name: _unlockedStages"]
  pub unsafe fn set__unlocked_stages(&mut self, value: [u8; 11]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_UNLOCKED_STAGES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSResearchModule {
  #[doc = "source-name: WKSModuleBase.VirtualTable"]
  pub const BASE_WKS_MODULE_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: WKSModuleBase.VirtualTable"]
  pub unsafe fn base_wks_module_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::wks::wks_module_base_members::WKSModuleBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_WKS_MODULE_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::wks::WKSResearchModule {
  /// source-name: GetCurrentAnalysis
  /// Generated native callable for GetCurrentAnalysis.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_current_analysis_b6f67612a0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    tool_class: u8,
    type_: u8
  ) -> Result<u16, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b6f67612a08b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> u16 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, tool_class, type_) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::wks::WKSResearchModule {
  /// source-name: GetMaxAnalysis
  /// Generated native callable for GetMaxAnalysis.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_max_analysis_838636bd39<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    tool_class: u8,
    type_: u8
  ) -> Result<u16, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_838636bd3948>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> u16 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, tool_class, type_) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::wks::WKSResearchModule {
  /// source-name: GetNeededAnalysis
  /// Generated native callable for GetNeededAnalysis.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_needed_analysis_0c89be9071<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    tool_class: u8,
    type_: u8
  ) -> Result<u16, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0c89be907158>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> u16 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, tool_class, type_) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::wks::WKSResearchModule {
  /// source-name: IsTypeAvailable
  /// Generated native callable for IsTypeAvailable.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_type_available_84dd4fcdbd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    tool_class: u8,
    type_: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_84dd4fcdbd8e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, tool_class, type_) });
    }
  }
}