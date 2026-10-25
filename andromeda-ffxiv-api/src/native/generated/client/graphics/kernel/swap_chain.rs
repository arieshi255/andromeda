// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SwapChain {
  pub __pad_0: [u8; 56],
  #[doc = "source-name: Width"]
  pub width: u32,
  #[doc = "source-name: Height"]
  pub height: u32,
  pub __pad_1: [u8; 24],
  #[doc = "source-name: BackBuffer"]
  pub back_buffer: *mut crate::native::client::graphics::kernel::Texture,
  #[doc = "source-name: DepthStencil"]
  pub depth_stencil: *mut crate::native::client::graphics::kernel::Texture,
  #[doc = "source-name: DXGISwapChain"]
  pub dxgi_swap_chain: *mut core::ffi::c_void,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::SwapChain {
  /// source-name: Present
  /// Generated native callable for Present.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn present_3aa8c6e4b6<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3aa8c6e4b627>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}