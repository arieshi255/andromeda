// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ConstantBuffer {
  pub __pad_0: [u8; 32],
  #[doc = "source-name: ByteSize"]
  pub byte_size: i32,
  #[doc = "source-name: Flags"]
  pub flags: i32,
  #[doc = "source-name: UnsafeSourcePointer"]
  pub unsafe_source_pointer: *mut core::ffi::c_void,
  pub __tail: [u8; 64]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.ConstantBufferPointer`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum ConstantBufferPointer {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ConstantBufferPointer__ffxivclientstructs_ffxiv_client_graphics_render_verticalfogplateconstants {
  #[doc = "source-name: CBuffer"]
  pub c_buffer: *mut crate::native::client::graphics::kernel::ConstantBuffer
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ConstantBufferPointer__ffxivclientstructs_ffxiv_client_graphics_render_waterplateconstants {
  #[doc = "source-name: CBuffer"]
  pub c_buffer: *mut crate::native::client::graphics::kernel::ConstantBuffer
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::ConstantBuffer {
  /// source-name: LoadSourcePointer
  /// Generated native callable for LoadSourcePointer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_source_pointer_6016f022e8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    byte_offset: i32,
    byte_size: i32,
    flags: u8
  ) -> Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6016f022e819>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32, u8) -> *mut core::ffi::c_void =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, byte_offset, byte_size, flags) });
    }
  }
}