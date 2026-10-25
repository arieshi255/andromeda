// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkValue {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValue {
  #[doc = "source-name: AtkValues"]
  pub const ATK_VALUES_OFFSET: usize = 8;
  #[doc = "source-name: AtkValues"]
  pub unsafe fn atk_values(&self) -> *mut crate::native::component::gui::AtkValue {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_VALUES_OFFSET).cast())
  }
  #[doc = "source-name: AtkValues"]
  pub unsafe fn set_atk_values(&mut self, value: *mut crate::native::component::gui::AtkValue) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATK_VALUES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValue {
  #[doc = "source-name: Bool"]
  pub const BOOL_OFFSET: usize = 8;
  #[doc = "source-name: Bool"]
  pub unsafe fn bool(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOOL_OFFSET).cast())
  }
  #[doc = "source-name: Bool"]
  pub unsafe fn set_bool(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BOOL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValue {
  #[doc = "source-name: Byte"]
  pub const BYTE_OFFSET: usize = 8;
  #[doc = "source-name: Byte"]
  pub unsafe fn byte(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BYTE_OFFSET).cast())
  }
  #[doc = "source-name: Byte"]
  pub unsafe fn set_byte(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BYTE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValue {
  #[doc = "source-name: Float"]
  pub const FLOAT_OFFSET: usize = 8;
  #[doc = "source-name: Float"]
  pub unsafe fn float(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLOAT_OFFSET).cast())
  }
  #[doc = "source-name: Float"]
  pub unsafe fn set_float(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLOAT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValue {
  #[doc = "source-name: Int"]
  pub const INT_OFFSET: usize = 8;
  #[doc = "source-name: Int"]
  pub unsafe fn int(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INT_OFFSET).cast())
  }
  #[doc = "source-name: Int"]
  pub unsafe fn set_int(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValue {
  #[doc = "source-name: Int64"]
  pub const INT64_OFFSET: usize = 8;
  #[doc = "source-name: Int64"]
  pub unsafe fn int64(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INT64_OFFSET).cast())
  }
  #[doc = "source-name: Int64"]
  pub unsafe fn set_int64(&mut self, value: i64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INT64_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValue {
  #[doc = "source-name: Pointer"]
  pub const POINTER_OFFSET: usize = 8;
  #[doc = "source-name: Pointer"]
  pub unsafe fn pointer(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POINTER_OFFSET).cast())
  }
  #[doc = "source-name: Pointer"]
  pub unsafe fn set_pointer(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POINTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValue {
  #[doc = "source-name: String"]
  pub const STRING_OFFSET: usize = 8;
  #[doc = "source-name: String"]
  pub unsafe fn string(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STRING_OFFSET).cast())
  }
  #[doc = "source-name: String"]
  pub unsafe fn set_string(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STRING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValue {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 0;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> crate::native::component::gui::AtkValueType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: crate::native::component::gui::AtkValueType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValue {
  #[doc = "source-name: UInt"]
  pub const U_INT_OFFSET: usize = 8;
  #[doc = "source-name: UInt"]
  pub unsafe fn u_int(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::U_INT_OFFSET).cast())
  }
  #[doc = "source-name: UInt"]
  pub unsafe fn set_u_int(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::U_INT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValue {
  #[doc = "source-name: UInt64"]
  pub const U_INT64_OFFSET: usize = 8;
  #[doc = "source-name: UInt64"]
  pub unsafe fn u_int64(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::U_INT64_OFFSET).cast())
  }
  #[doc = "source-name: UInt64"]
  pub unsafe fn set_u_int64(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::U_INT64_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValue {
  #[doc = "source-name: Vector"]
  pub const VECTOR_OFFSET: usize = 8;
  #[doc = "source-name: Vector"]
  pub unsafe fn vector(&self) -> *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_component_gui_atkvalue {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VECTOR_OFFSET).cast())
  }
  #[doc = "source-name: Vector"]
  pub unsafe fn set_vector(
    &mut self,
    value: *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_component_gui_atkvalue
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VECTOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValue {
  #[doc = "source-name: WideString"]
  pub const WIDE_STRING_OFFSET: usize = 8;
  #[doc = "source-name: WideString"]
  pub unsafe fn wide_string(&self) -> *mut u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WIDE_STRING_OFFSET).cast())
  }
  #[doc = "source-name: WideString"]
  pub unsafe fn set_wide_string(&mut self, value: *mut u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WIDE_STRING_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkValueType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: AtkValues"]
  pub const ATK_VALUES: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: Bool"]
  pub const BOOL: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: ConstString"]
  pub const CONST_STRING: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: Float"]
  pub const FLOAT: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: Int"]
  pub const INT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: Int64"]
  pub const INT64: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: Managed"]
  pub const MANAGED: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: ManagedString"]
  pub const MANAGED_STRING: Self = Self(40);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: ManagedVector"]
  pub const MANAGED_VECTOR: Self = Self(43);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: Null"]
  pub const NULL: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: Pointer"]
  pub const POINTER: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: String"]
  pub const STRING: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: String8"]
  pub const STRING8: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: TypeMask"]
  pub const TYPE_MASK: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: UInt"]
  pub const U_INT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: UInt64"]
  pub const U_INT64: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: Undefined"]
  pub const UNDEFINED: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: Vector"]
  pub const VECTOR: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  #[doc = "source-name: WideString"]
  pub const WIDE_STRING: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkValueType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkValue {
  /// source-name: Copy
  /// Generated native callable for Copy.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn copy_6cd6885178<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    other: *mut crate::native::component::gui::AtkValue
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6cd6885178c7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkValue
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, other) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkValue {
  /// source-name: CopyVectorValue
  /// Generated native callable for CopyVectorValue.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn copy_vector_value_679981d5a0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32,
    out_value: *mut crate::native::component::gui::AtkValue
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_679981d5a0f8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::component::gui::AtkValue
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, out_value) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkValue {
  /// source-name: CreateVector
  /// Generated native callable for CreateVector.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_vector_45c4a2111e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    size: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_45c4a2111e56>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, size) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkValue {
  /// source-name: CtorCopy
  /// Generated native callable for CtorCopy.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_copy_b6d6fa62e9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    other: *mut crate::native::component::gui::AtkValue
  ) -> Result<*mut crate::native::component::gui::AtkValue, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b6d6fa62e9e0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkValue
      ) -> *mut crate::native::component::gui::AtkValue = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, other) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkValue {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_b63eac2bfb<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b63eac2bfbc8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkValue {
  /// source-name: EqualTo
  /// Generated native callable for EqualTo.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn equal_to_4b28631fbc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    other: *mut crate::native::component::gui::AtkValue
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4b28631fbc9f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkValue
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, other) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkValue {
  /// source-name: GetInt
  /// Generated native callable for GetInt.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_int_18d67cd747<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_18d67cd747ce>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkValue {
  /// source-name: GetVectorSize
  /// Generated native callable for GetVectorSize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_vector_size_73499fd918<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_73499fd918e9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkValue {
  /// source-name: GetVectorValue
  /// Generated native callable for GetVectorValue.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_vector_value_2b0dc37101<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32
  ) -> Result<*mut crate::native::component::gui::AtkValue, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2b0dc371014f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      ) -> *mut crate::native::component::gui::AtkValue = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkValue {
  /// source-name: ReleaseManagedMemoryInternal
  /// Generated native callable for ReleaseManagedMemoryInternal.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn release_managed_memory_internal_f8fed2a9c9<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f8fed2a9c94f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkValue {
  /// source-name: SetString
  /// Generated native callable for SetString.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_string_0165f36cf3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    string_ptr: *mut u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0165f36cf3a4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, string_ptr) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkValue {
  /// source-name: SetVectorSize
  /// Generated native callable for SetVectorSize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_vector_size_61b00d726d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    size: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_61b00d726d45>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, size) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkValue {
  /// source-name: SetVectorValue
  /// Generated native callable for SetVectorValue.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_vector_value_b2fa05b73d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32,
    value: *mut crate::native::component::gui::AtkValue
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b2fa05b73dd7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::component::gui::AtkValue
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, value) });
    }
  }
}