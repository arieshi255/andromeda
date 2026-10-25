// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FileDescriptor {
  #[doc = "source-name: FileMode"]
  pub file_mode: crate::native::client::system::file::FileMode,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: FileBuffer"]
  pub file_buffer: *mut u8,
  #[doc = "source-name: Length"]
  pub length: u64,
  #[doc = "source-name: StartOffset"]
  pub start_offset: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: FileHandleIndex"]
  pub file_handle_index: crate::native::client::system::file::FileHandleIndex,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: FileInterface"]
  pub file_interface: *mut crate::native::client::system::file::FileInterface,
  #[doc = "source-name: AllocationAlignment"]
  pub allocation_alignment: u64,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: AllocationMemorySpace"]
  pub allocation_memory_space: *mut crate::native::client::system::memory::IMemorySpace,
  #[doc = "source-name: ResourceHandle"]
  pub resource_handle: *mut crate::native::client::system::resource::handle::ResourceHandle,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: Previous"]
  pub previous: *mut crate::native::client::system::file::FileDescriptor,
  #[doc = "source-name: Next"]
  pub next: *mut crate::native::client::system::file::FileDescriptor,
  #[doc = "source-name: _filePath"]
  pub _file_path: [u16; 260]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::file::FileDescriptor {
  /// source-name: Read
  /// Generated native callable for Read.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn read_f35c250196<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    output_buffer: *mut u8,
    length: u64,
    start: u64,
    reset_position: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f35c250196a4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut u8, u64, u64, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, output_buffer, length, start, reset_position) });
    }
  }
}