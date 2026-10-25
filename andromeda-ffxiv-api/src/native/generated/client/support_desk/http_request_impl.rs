// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HttpRequestImpl {
  pub __storage: [u8; 2248]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestImpl {
  #[doc = "source-name: FrameDeltaTimeCounter"]
  pub const FRAME_DELTA_TIME_COUNTER_OFFSET: usize = 2240;
  #[doc = "source-name: FrameDeltaTimeCounter"]
  pub unsafe fn frame_delta_time_counter(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FRAME_DELTA_TIME_COUNTER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FrameDeltaTimeCounter"]
  pub unsafe fn set_frame_delta_time_counter(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FRAME_DELTA_TIME_COUNTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestImpl {
  #[doc = "source-name: HttpRequest"]
  pub const HTTP_REQUEST_OFFSET: usize = 0;
  #[doc = "source-name: HttpRequest"]
  pub unsafe fn http_request(&self) -> crate::native::client::support_desk::HttpRequest {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HTTP_REQUEST_OFFSET).cast())
  }
  #[doc = "source-name: HttpRequest"]
  pub unsafe fn set_http_request(&mut self, value: crate::native::client::support_desk::HttpRequest) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HTTP_REQUEST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestImpl {
  #[doc = "source-name: OptionalData"]
  pub const OPTIONAL_DATA_OFFSET: usize = 1136;
  #[doc = "source-name: OptionalData"]
  pub unsafe fn optional_data(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OPTIONAL_DATA_OFFSET).cast())
  }
  #[doc = "source-name: OptionalData"]
  pub unsafe fn set_optional_data(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OPTIONAL_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestImpl {
  #[doc = "source-name: RequestHandle"]
  pub const REQUEST_HANDLE_OFFSET: usize = 16;
  #[doc = "source-name: RequestHandle"]
  pub unsafe fn request_handle(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUEST_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: RequestHandle"]
  pub unsafe fn set_request_handle(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUEST_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestImpl {
  #[doc = "source-name: ResponseData"]
  pub const RESPONSE_DATA_OFFSET: usize = 24;
  #[doc = "source-name: ResponseData"]
  pub unsafe fn response_data(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESPONSE_DATA_OFFSET).cast())
  }
  #[doc = "source-name: ResponseData"]
  pub unsafe fn set_response_data(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESPONSE_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestImpl {
  #[doc = "source-name: ResponseDataOffset"]
  pub const RESPONSE_DATA_OFFSET_OFFSET: usize = 32;
  #[doc = "source-name: ResponseDataOffset"]
  pub unsafe fn response_data_offset(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESPONSE_DATA_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: ResponseDataOffset"]
  pub unsafe fn set_response_data_offset(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESPONSE_DATA_OFFSET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestImpl {
  #[doc = "source-name: ResponseDataSize"]
  pub const RESPONSE_DATA_SIZE_OFFSET: usize = 40;
  #[doc = "source-name: ResponseDataSize"]
  pub unsafe fn response_data_size(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESPONSE_DATA_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: ResponseDataSize"]
  pub unsafe fn set_response_data_size(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESPONSE_DATA_SIZE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestImpl {
  #[doc = "source-name: Stage"]
  pub const STAGE_OFFSET: usize = 1152;
  #[doc = "source-name: Stage"]
  pub unsafe fn stage(&self) -> crate::native::client::support_desk::HttpRequestStage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STAGE_OFFSET).cast())
  }
  #[doc = "source-name: Stage"]
  pub unsafe fn set_stage(&mut self, value: crate::native::client::support_desk::HttpRequestStage) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestImpl {
  #[doc = "source-name: StatusCode"]
  pub const STATUS_CODE_OFFSET: usize = 1164;
  #[doc = "source-name: StatusCode"]
  pub unsafe fn status_code(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATUS_CODE_OFFSET).cast())
  }
  #[doc = "source-name: StatusCode"]
  pub unsafe fn set_status_code(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATUS_CODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestImpl {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::support_desk::http_request_impl_members::HttpRequestImplVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::support_desk::http_request_impl_members::HttpRequestImplVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestImpl {
  #[doc = "source-name: HttpRequest.VirtualTable"]
  pub const BASE_HTTP_REQUEST_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: HttpRequest.VirtualTable"]
  pub unsafe fn base_http_request_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::support_desk::http_request_members::HttpRequestVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_HTTP_REQUEST_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct HttpRequestStage(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: Began"]
  pub const BEGAN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: Closing"]
  pub const CLOSING: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: NotOk"]
  pub const NOT_OK: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: ReadAllData"]
  pub const READ_ALL_DATA: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: ReadingData"]
  pub const READING_DATA: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: ReadingHeaders"]
  pub const READING_HEADERS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: SecureFailure"]
  pub const SECURE_FAILURE: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: Unk0"]
  pub const UNK0: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: Unk10"]
  pub const UNK10: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: Unk11"]
  pub const UNK11: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: Unk12"]
  pub const UNK12: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: Unk13"]
  pub const UNK13: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: Unk5"]
  pub const UNK5: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: Unk6"]
  pub const UNK6: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  #[doc = "source-name: Unk9"]
  pub const UNK9: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpRequestStage {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::support_desk::HttpRequestImpl {
  /// source-name: StatusCallback
  /// Generated native callable for StatusCallback.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn status_callback_8563d7033d<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    request_handle: *mut core::ffi::c_void,
    __andromeda_arg_1: *mut crate::native::client::support_desk::HttpRequestImpl,
    internet_status: u32,
    status_information: *mut core::ffi::c_void,
    status_information_length: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8563d7033d49>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut core::ffi::c_void,
        *mut crate::native::client::support_desk::HttpRequestImpl,
        u32,
        *mut core::ffi::c_void,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          request_handle,
          __andromeda_arg_1,
          internet_status,
          status_information,
          status_information_length
        )
      });
    }
  }
}