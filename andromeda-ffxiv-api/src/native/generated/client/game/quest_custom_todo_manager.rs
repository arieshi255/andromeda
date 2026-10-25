// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct QuestCustomTodoManager {
  pub __storage: [u8; 104]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoManager {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 40;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoManager {
  #[doc = "source-name: QuestCount"]
  pub const QUEST_COUNT_OFFSET: usize = 41;
  #[doc = "source-name: QuestCount"]
  pub unsafe fn quest_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUEST_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: QuestCount"]
  pub unsafe fn set_quest_count(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUEST_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoManager {
  #[doc = "source-name: ServerRequestCallbackInterface"]
  pub const SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ServerRequestCallbackInterface"]
  pub unsafe fn server_request_callback_interface(
    &self
  ) -> crate::native::client::game::ServerRequestCallbackInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ServerRequestCallbackInterface"]
  pub unsafe fn set_server_request_callback_interface(
    &mut self,
    value: crate::native::client::game::ServerRequestCallbackInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::quest_custom_todo_manager_members::QuestCustomTodoManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::quest_custom_todo_manager_members::QuestCustomTodoManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoManager {
  #[doc = "source-name: _data16"]
  pub const _DATA16_OFFSET: usize = 18;
  #[doc = "source-name: _data16"]
  pub unsafe fn _data16(&self) -> [u16; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA16_OFFSET).cast())
  }
  #[doc = "source-name: _data16"]
  pub unsafe fn set__data16(&mut self, value: [u16; 10]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA16_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoManager {
  #[doc = "source-name: _data8"]
  pub const _DATA8_OFFSET: usize = 8;
  #[doc = "source-name: _data8"]
  pub unsafe fn _data8(&self) -> [u8; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA8_OFFSET).cast())
  }
  #[doc = "source-name: _data8"]
  pub unsafe fn set__data8(&mut self, value: [u8; 10]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoManager {
  #[doc = "source-name: _questIds"]
  pub const _QUEST_IDS_OFFSET: usize = 42;
  #[doc = "source-name: _questIds"]
  pub unsafe fn _quest_ids(&self) -> [u16; 30] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_QUEST_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _questIds"]
  pub unsafe fn set__quest_ids(&mut self, value: [u16; 30]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_QUEST_IDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoManager {
  #[doc = "source-name: ServerRequestCallbackInterface.VirtualTable"]
  pub const BASE_SERVER_REQUEST_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ServerRequestCallbackInterface.VirtualTable"]  pub unsafe fn base_server_request_callback_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::server_request_callback_interface_members::ServerRequestCallbackInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_SERVER_REQUEST_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct QuestCustomTodoProgress {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoProgress {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct QuestCustomTodoProgressBytes {
  pub __storage: [u8; 5]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoProgressBytes {
  pub const SOURCE_EXTENT: usize = 5;
  pub const SOURCE_STRIDE: usize = 5;
  pub fn from_slice(bytes: &[u8]) -> Option<Self> {
    let source = bytes.get(..Self::SOURCE_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_EXTENT]
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
  pub fn as_bytes_mut(&mut self) -> &mut [u8] {
    &mut self.__storage
  }
  pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> {
    let start = index.checked_mul(Self::SOURCE_STRIDE)?;
    Self::from_slice(bytes.get(start..)?)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoProgressBytes {
  #[doc = "source-name: CurValue"]
  pub const CUR_VALUE_OFFSET: usize = 0;
  #[doc = "source-name: CurValue"]
  pub fn cur_value(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::CUR_VALUE_OFFSET..Self::CUR_VALUE_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CurValue"]
  pub fn set_cur_value(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CUR_VALUE_OFFSET..Self::CUR_VALUE_OFFSET + 2)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoProgressBytes {
  #[doc = "source-name: DataType"]
  pub const DATA_TYPE_OFFSET: usize = 4;
  #[doc = "source-name: DataType"]
  pub fn data_type(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::DATA_TYPE_OFFSET..Self::DATA_TYPE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: DataType"]
  pub fn set_data_type(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::DATA_TYPE_OFFSET..Self::DATA_TYPE_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestCustomTodoProgressBytes {
  #[doc = "source-name: MaxValue"]
  pub const MAX_VALUE_OFFSET: usize = 2;
  #[doc = "source-name: MaxValue"]
  pub fn max_value(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::MAX_VALUE_OFFSET..Self::MAX_VALUE_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: MaxValue"]
  pub fn set_max_value(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::MAX_VALUE_OFFSET..Self::MAX_VALUE_OFFSET + 2)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestCustomTodoManager {
  /// source-name: GetProgress
  /// Generated native callable for GetProgress.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_progress_55e5e995f1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_progress: *mut crate::native::client::game::QuestCustomTodoProgress,
    internal_quest_id: u16,
    index: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_55e5e995f1f7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::QuestCustomTodoProgress,
        u16,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, out_progress, internal_quest_id, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestCustomTodoManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_19411bec08<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_19411bec0873>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestCustomTodoManager {
  /// source-name: IsComplete
  /// Generated native callable for IsComplete.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_complete_e458d974d1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    internal_quest_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e458d974d198>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, internal_quest_id) });
    }
  }
}