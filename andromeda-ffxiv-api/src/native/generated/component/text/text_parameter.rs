// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TextParameter {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextParameter {
  #[doc = "source-name: IntValue"]
  pub const INT_VALUE_OFFSET: usize = 0;
  #[doc = "source-name: IntValue"]
  pub unsafe fn int_value(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INT_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: IntValue"]
  pub unsafe fn set_int_value(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INT_VALUE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextParameter {
  #[doc = "source-name: ReferencedUtf8StringValue"]
  pub const REFERENCED_UTF8_STRING_VALUE_OFFSET: usize = 0;
  #[doc = "source-name: ReferencedUtf8StringValue"]
  pub unsafe fn referenced_utf8_string_value(&self) -> *mut crate::native::component::text::ReferencedUtf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REFERENCED_UTF8_STRING_VALUE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ReferencedUtf8StringValue"]
  pub unsafe fn set_referenced_utf8_string_value(
    &mut self,
    value: *mut crate::native::component::text::ReferencedUtf8String
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REFERENCED_UTF8_STRING_VALUE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextParameter {
  #[doc = "source-name: StringValue"]
  pub const STRING_VALUE_OFFSET: usize = 0;
  #[doc = "source-name: StringValue"]
  pub unsafe fn string_value(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STRING_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: StringValue"]
  pub unsafe fn set_string_value(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STRING_VALUE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextParameter {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 16;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> crate::native::component::text::TextParameterType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: crate::native::component::text::TextParameterType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextParameter {
  #[doc = "source-name: ValuePtr"]
  pub const VALUE_PTR_OFFSET: usize = 8;
  #[doc = "source-name: ValuePtr"]
  pub unsafe fn value_ptr(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VALUE_PTR_OFFSET).cast())
  }
  #[doc = "source-name: ValuePtr"]
  pub unsafe fn set_value_ptr(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VALUE_PTR_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TextParameterType(pub i8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextParameterType {
  #[doc = "source-name: Integer"]
  pub const INTEGER: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextParameterType {
  #[doc = "source-name: ReferencedUtf8String"]
  pub const REFERENCED_UTF8_STRING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextParameterType {
  #[doc = "source-name: String"]
  pub const STRING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextParameterType {
  #[doc = "source-name: Uninitialized"]
  pub const UNINITIALIZED: Self = Self(-1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextParameterType {
  pub const fn from_raw(value: i8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i8 {
    self.0
  }
}
