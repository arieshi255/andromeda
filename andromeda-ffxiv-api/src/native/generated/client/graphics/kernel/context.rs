// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Context {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: SortKey"]
  pub sort_key: u32,
  #[doc = "source-name: ViewIndex"]
  pub view_index: i32,
  #[doc = "source-name: CommandAllocationBase"]
  pub command_allocation_base: *mut core::ffi::c_void,
  pub __pad_1: [u8; 2088],
  #[doc = "source-name: CommandAllocationUsedSize"]
  pub command_allocation_used_size: u64,
  #[doc = "source-name: AllocationBase"]
  pub allocation_base: u64,
  #[doc = "source-name: AllocationUsedSize"]
  pub allocation_used_size: u64,
  pub __tail: [u8; 10016]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Context {
  /// source-name: AllocateCommand
  /// Generated native callable for AllocateCommand.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn allocate_command_b47c0da6ec<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    size: u64
  ) -> Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b47c0da6ec17>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64) -> *mut core::ffi::c_void =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, size) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Context {
  /// source-name: GatherCommands
  /// Generated native callable for GatherCommands.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn gather_commands_eebfc31bf1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_count: *mut u32,
    list: u32,
    output: *mut core::ffi::c_void
  ) -> Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_eebfc31bf10d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut u32,
        u32,
        *mut core::ffi::c_void
      ) -> *mut core::ffi::c_void = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, out_count, list, output) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Context {
  /// source-name: PushBackCommand
  /// Generated native callable for PushBackCommand.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn push_back_command_e8858f72b1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    command: *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e8858f72b167>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, command) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Context {
  /// source-name: SetRenderTargets
  /// Generated native callable for SetRenderTargets.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_render_targets_5f4ce090e6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    render_target_count: i32,
    render_target_textures: *mut *mut crate::native::client::graphics::kernel::Texture,
    depth_stencil_texture: *mut crate::native::client::graphics::kernel::Texture,
    a4: i16,
    a5: i16,
    a6: i16,
    a7: i16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5f4ce090e6cb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        *mut *mut crate::native::client::graphics::kernel::Texture,
        *mut crate::native::client::graphics::kernel::Texture,
        i16,
        i16,
        i16,
        i16
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          render_target_count,
          render_target_textures,
          depth_stencil_texture,
          a4,
          a5,
          a6,
          a7
        )
      });
    }
  }
}