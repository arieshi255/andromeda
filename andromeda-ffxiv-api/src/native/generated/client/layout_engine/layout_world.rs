// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LayoutWorld {
  pub __storage: [u8; 576]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: ActiveLayout"]
  pub const ACTIVE_LAYOUT_OFFSET: usize = 32;
  #[doc = "source-name: ActiveLayout"]
  pub unsafe fn active_layout(&self) -> *mut crate::native::client::layout_engine::LayoutManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_LAYOUT_OFFSET).cast())
  }
  #[doc = "source-name: ActiveLayout"]
  pub unsafe fn set_active_layout(&mut self, value: *mut crate::native::client::layout_engine::LayoutManager) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTIVE_LAYOUT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: CutscenePrefetchResource"]
  pub const CUTSCENE_PREFETCH_RESOURCE_OFFSET: usize = 56;
  #[doc = "source-name: CutscenePrefetchResource"]
  pub unsafe fn cutscene_prefetch_resource(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CUTSCENE_PREFETCH_RESOURCE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CutscenePrefetchResource"]
  pub unsafe fn set_cutscene_prefetch_resource(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CUTSCENE_PREFETCH_RESOURCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: GlobalLayout"]
  pub const GLOBAL_LAYOUT_OFFSET: usize = 24;
  #[doc = "source-name: GlobalLayout"]
  pub unsafe fn global_layout(&self) -> *mut crate::native::client::layout_engine::LayoutManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GLOBAL_LAYOUT_OFFSET).cast())
  }
  #[doc = "source-name: GlobalLayout"]
  pub unsafe fn set_global_layout(&mut self, value: *mut crate::native::client::layout_engine::LayoutManager) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GLOBAL_LAYOUT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: IManagerBase"]
  pub const I_MANAGER_BASE_OFFSET: usize = 0;
  #[doc = "source-name: IManagerBase"]
  pub unsafe fn i_manager_base(&self) -> crate::native::client::layout_engine::IManagerBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::I_MANAGER_BASE_OFFSET).cast())
  }
  #[doc = "source-name: IManagerBase"]
  pub unsafe fn set_i_manager_base(&mut self, value: crate::native::client::layout_engine::IManagerBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::I_MANAGER_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: LoadedLayouts"]
  pub const LOADED_LAYOUTS_OFFSET: usize = 128;
  #[doc = "source-name: LoadedLayouts"]
  pub unsafe fn loaded_layouts(&self) -> crate::native::std::StdMap__ulong__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_layoutmanager{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOADED_LAYOUTS_OFFSET).cast())
  }
  #[doc = "source-name: LoadedLayouts"]
  pub unsafe fn set_loaded_layouts(
    &mut self,
    value: crate::native::std::StdMap__ulong__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_layoutmanager
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOADED_LAYOUTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: MillisecondsSinceLastUpdate"]
  pub const MILLISECONDS_SINCE_LAST_UPDATE_OFFSET: usize = 104;
  #[doc = "source-name: MillisecondsSinceLastUpdate"]
  pub unsafe fn milliseconds_since_last_update(&self) -> i64 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MILLISECONDS_SINCE_LAST_UPDATE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MillisecondsSinceLastUpdate"]
  pub unsafe fn set_milliseconds_since_last_update(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MILLISECONDS_SINCE_LAST_UPDATE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: PrefetchLayout"]
  pub const PREFETCH_LAYOUT_OFFSET: usize = 48;
  #[doc = "source-name: PrefetchLayout"]
  pub unsafe fn prefetch_layout(&self) -> *mut crate::native::client::layout_engine::LayoutManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PREFETCH_LAYOUT_OFFSET).cast())
  }
  #[doc = "source-name: PrefetchLayout"]
  pub unsafe fn set_prefetch_layout(&mut self, value: *mut crate::native::client::layout_engine::LayoutManager) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PREFETCH_LAYOUT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: RsfMap"]
  pub const RSF_MAP_OFFSET: usize = 560;
  #[doc = "source-name: RsfMap"]
  pub unsafe fn rsf_map(&self) -> *mut crate::native::std::StdMap__ulong__ffxivclientstructs_interop_pointer_byte {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RSF_MAP_OFFSET).cast())
  }
  #[doc = "source-name: RsfMap"]
  pub unsafe fn set_rsf_map(
    &mut self,
    value: *mut crate::native::std::StdMap__ulong__ffxivclientstructs_interop_pointer_byte
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RSF_MAP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: RsvMap"]
  pub const RSV_MAP_OFFSET: usize = 552;
  #[doc = "source-name: RsvMap"]
  pub unsafe fn rsv_map(&self) -> *mut crate::native::std::StdMap__ffxivclientstructs_ffxiv_client_system_string_utf8string__interopgenerator_runtime_cstringpointer{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RSV_MAP_OFFSET).cast())
  }
  #[doc = "source-name: RsvMap"]
  pub unsafe fn set_rsv_map(
    &mut self,
    value: *mut crate::native::std::StdMap__ffxivclientstructs_ffxiv_client_system_string_utf8string__interopgenerator_runtime_cstringpointer
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RSV_MAP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::layout_engine::layout_world_members::LayoutWorldVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layout_world_members::LayoutWorldVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: _streamingRadiusPerType"]
  pub const _STREAMING_RADIUS_PER_TYPE_OFFSET: usize = 160;
  #[doc = "source-name: _streamingRadiusPerType"]
  pub unsafe fn _streaming_radius_per_type(&self) -> [f32; 94] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_STREAMING_RADIUS_PER_TYPE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _streamingRadiusPerType"]
  pub unsafe fn set__streaming_radius_per_type(&mut self, value: [f32; 94]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_STREAMING_RADIUS_PER_TYPE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: IManagerBase.Id"]
  pub const BASE_I_MANAGER_BASE_ID_OFFSET: usize = 16;
  #[doc = "source-name: IManagerBase.Id"]
  pub unsafe fn base_i_manager_base_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_MANAGER_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: IManagerBase.Owner"]
  pub const BASE_I_MANAGER_BASE_OWNER_OFFSET: usize = 8;
  #[doc = "source-name: IManagerBase.Owner"]
  pub unsafe fn base_i_manager_base_owner_ptr(&self) -> *const *mut crate::native::client::layout_engine::IManagerBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_MANAGER_BASE_OWNER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutWorld {
  #[doc = "source-name: IManagerBase.VirtualTable"]
  pub const BASE_I_MANAGER_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: IManagerBase.VirtualTable"]
  pub unsafe fn base_i_manager_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::i_manager_base_members::IManagerBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_MANAGER_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::LayoutWorld {
  /// source-name: AddRsfEntry
  /// Generated native callable for AddRsfEntry.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_rsf_entry_c2fc6dc726<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index_hash: u64,
    rsf_data: *mut u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c2fc6dc726a3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64, *mut u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index_hash, rsf_data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::LayoutWorld {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_a93537496b<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_a93537496b04>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::LayoutWorld {
  /// source-name: ResolveRsfEntry
  /// Generated native callable for ResolveRsfEntry.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn resolve_rsf_entry_28603368d5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index_hash: u64
  ) -> Result<*mut u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_28603368d54d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64) -> *mut u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index_hash) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::LayoutWorld {
  /// source-name: SetInteriorFixture
  /// Generated native callable for SetInteriorFixture.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_interior_fixture_4b3ae6de15<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    floor: u32,
    part: u32,
    a3: i16,
    fixture_id: i32,
    stain: i8
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4b3ae6de1522>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u32, u32, i16, i32, i8) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(floor, part, a3, fixture_id, stain) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::LayoutWorld {
  /// source-name: UnloadPrefetchLayout
  /// Generated native callable for UnloadPrefetchLayout.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn unload_prefetch_layout_34af4d4566<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_34af4d4566d0>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}