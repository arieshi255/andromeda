// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct Utf8String {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Utf8String {
  pub const SOURCE_DECLARED_EXTENT: usize = 104;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const STRING_PTR_SOURCE_OFFSET: usize = 0;
  pub const BUFFER_CAPACITY_SOURCE_OFFSET: usize = 8;
  pub const BUFFER_USED_SOURCE_OFFSET: usize = 16;
  pub const CACHED_CHARACTER_LENGTH_SOURCE_OFFSET: usize = 24;
  pub const IS_CHARACTER_LENGTH_CACHED_SOURCE_OFFSET: usize = 32;
  pub const USES_INLINE_BUFFER_SOURCE_OFFSET: usize = 33;
  pub const _INLINE_BUFFER_SOURCE_OFFSET: usize = 34;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct Utf8StringView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> Utf8StringView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 104;
  pub fn new(bytes: &'a [u8]) -> core::option::Option<Self> {
    bytes.get(..Self::SOURCE_DECLARED_EXTENT).map(|_| Self { bytes })
  }
  pub fn from_slice(bytes: &'a [u8]) -> core::option::Option<Self> {
    Self::new(bytes)
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    &self.bytes[..Self::SOURCE_DECLARED_EXTENT]
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct Utf8StringAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Utf8StringAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 104;
  /// Constructed from the original native object address; no byte copy is made.
  pub unsafe fn from_address(address: *mut u8, available: usize) -> core::option::Option<Self> {
    if address.is_null() || available < Self::SOURCE_DECLARED_EXTENT {
      None
    } else {
      Some(Self { address, available })
    }
  }
  pub unsafe fn from_address_range(address: *mut u8, available: usize) -> core::option::Option<Self> {
    if address.is_null() || available == 0 {
      None
    } else {
      Some(Self { address, available })
    }
  }
  pub fn address(&self) -> *mut u8 {
    self.address
  }
  fn field_address(&self, offset: usize, width: usize) -> core::option::Option<*mut u8> {
    if self.address.is_null() || offset > self.available || width > self.available - offset {
      None
    } else {
      Some(unsafe { self.address.add(offset) })
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> Utf8StringView<'a> {
  #[doc = "source-name: StringPtr"]
  pub fn string_ptr(&self) -> core::option::Option<*mut u8> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> Utf8StringView<'a> {
  #[doc = "source-name: BufferCapacity"]
  pub fn buffer_capacity(&self) -> core::option::Option<u64> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> Utf8StringView<'a> {
  #[doc = "source-name: BufferUsed"]
  pub fn buffer_used(&self) -> core::option::Option<u64> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> Utf8StringView<'a> {
  #[doc = "source-name: CachedCharacterLength"]
  pub fn cached_character_length(&self) -> core::option::Option<u64> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> Utf8StringView<'a> {
  #[doc = "source-name: IsCharacterLengthCached"]
  pub fn is_character_length_cached(&self) -> core::option::Option<u8> {
    let bytes = self.bytes.get(32..32 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> Utf8StringView<'a> {
  #[doc = "source-name: UsesInlineBuffer"]
  pub fn uses_inline_buffer(&self) -> core::option::Option<u8> {
    let bytes = self.bytes.get(33..33 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> Utf8StringView<'a> {
  #[doc = "source-name: _inlineBuffer"]
  pub fn _inline_buffer(&self) -> core::option::Option<[u8; 64]> {
    let bytes = self.bytes.get(34..34 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Utf8StringBytes {
  pub __storage: [u8; 104],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Utf8StringBytes {
  pub const SOURCE_DECLARED_EXTENT: usize = 104;
  pub fn from_slice(bytes: &[u8]) -> core::option::Option<Self> {
    let source = bytes.get(..Self::SOURCE_DECLARED_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_DECLARED_EXTENT],
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Utf8StringBytes {
  pub fn string_ptr(&self) -> core::option::Option<*mut u8> {
    let bytes = self.__storage.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Utf8StringBytes {
  pub fn buffer_capacity(&self) -> core::option::Option<u64> {
    let bytes = self.__storage.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Utf8StringBytes {
  pub fn buffer_used(&self) -> core::option::Option<u64> {
    let bytes = self.__storage.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Utf8StringBytes {
  pub fn cached_character_length(&self) -> core::option::Option<u64> {
    let bytes = self.__storage.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Utf8StringBytes {
  pub fn is_character_length_cached(&self) -> core::option::Option<u8> {
    let bytes = self.__storage.get(32..32 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Utf8StringBytes {
  pub fn uses_inline_buffer(&self) -> core::option::Option<u8> {
    let bytes = self.__storage.get(33..33 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Utf8StringBytes {
  pub fn _inline_buffer(&self) -> core::option::Option<[u8; 64]> {
    let bytes = self.__storage.get(34..34 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::recovered33::client::client::system::string::Utf8String {
  /// source-name: ByteLength
  /// Generated native callable for ByteLength.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn byte_length_3cf81f82eb<P: crate::native::recovered33::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::recovered33::support::NativeExecutionContext<'_, P>,
  ) -> core::result::Result<u64, crate::native::recovered33::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::recovered33::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared =
        context.prepare::<crate::native::recovered33::binding_metadata::Binding_3cf81f82eb7a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u64 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      let __andromeda_result = unsafe { __andromeda_function(__andromeda_receiver) };
      return Ok(__andromeda_result);
    }
  }
}
