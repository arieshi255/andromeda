// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct ActionTimelineManager {
  pub __tail: [u8; 184]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ActionTimelineThread {
  pub __storage: [u8; 288]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionTimelineThread {
  #[doc = "source-name: Thread"]
  pub const THREAD_OFFSET: usize = 0;
  #[doc = "source-name: Thread"]
  pub unsafe fn thread(&self) -> crate::native::client::system::threading::Thread {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::THREAD_OFFSET).cast())
  }
  #[doc = "source-name: Thread"]
  pub unsafe fn set_thread(&mut self, value: crate::native::client::system::threading::Thread) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::THREAD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionTimelineThread {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::scheduler::action_timeline_thread_members::ActionTimelineThreadVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::scheduler::action_timeline_thread_members::ActionTimelineThreadVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionTimelineThread {
  #[doc = "source-name: Thread.AffinityMask"]
  pub const BASE_THREAD_AFFINITY_MASK_OFFSET: usize = 28;
  #[doc = "source-name: Thread.AffinityMask"]
  pub unsafe fn base_thread_affinity_mask_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_AFFINITY_MASK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionTimelineThread {
  #[doc = "source-name: Thread.EventHandle"]
  pub const BASE_THREAD_EVENT_HANDLE_OFFSET: usize = 8;
  #[doc = "source-name: Thread.EventHandle"]
  pub unsafe fn base_thread_event_handle_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_EVENT_HANDLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionTimelineThread {
  #[doc = "source-name: Thread.HasRequestedStop"]
  pub const BASE_THREAD_HAS_REQUESTED_STOP_OFFSET: usize = 32;
  #[doc = "source-name: Thread.HasRequestedStop"]
  pub unsafe fn base_thread_has_requested_stop_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_HAS_REQUESTED_STOP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionTimelineThread {
  #[doc = "source-name: Thread.ThreadHandle"]
  pub const BASE_THREAD_THREAD_HANDLE_OFFSET: usize = 16;
  #[doc = "source-name: Thread.ThreadHandle"]
  pub unsafe fn base_thread_thread_handle_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_THREAD_HANDLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionTimelineThread {
  #[doc = "source-name: Thread.ThreadId"]
  pub const BASE_THREAD_THREAD_ID_OFFSET: usize = 24;
  #[doc = "source-name: Thread.ThreadId"]
  pub unsafe fn base_thread_thread_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_THREAD_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionTimelineThread {
  #[doc = "source-name: Thread.VirtualTable"]
  pub const BASE_THREAD_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Thread.VirtualTable"]
  pub unsafe fn base_thread_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::threading::thread_members::ThreadVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::scheduler::ActionTimelineManager {
  /// source-name: AddLayoutTimelineObject
  /// Generated native callable for AddLayoutTimelineObject.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_layout_timeline_object_d90945417e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    obj: *mut *mut crate::native::client::system::scheduler::SchedulerInstanceObject,
    unknown1: *mut core::ffi::c_void,
    unknown2: *mut core::ffi::c_void
  ) -> Result<
    *mut *mut crate::native::client::system::scheduler::SchedulerInstanceObject,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d90945417efe>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut *mut crate::native::client::system::scheduler::SchedulerInstanceObject, *mut core::ffi::c_void, *mut core::ffi::c_void) -> *mut *mut crate::native::client::system::scheduler::SchedulerInstanceObject = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, obj, unknown1, unknown2) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::scheduler::ActionTimelineManager {
  /// source-name: InsertTimelineGroup
  /// Generated native callable for InsertTimelineGroup.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn insert_timeline_group_2ec71e0495<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32
  ) -> Result<*mut crate::native::client::system::scheduler::TimelineGroup, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2ec71e0495ef>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> *mut crate::native::client::system::scheduler::TimelineGroup = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::scheduler::ActionTimelineManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_ba80205443<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_ba8020544381>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::scheduler::ActionTimelineManager {
  /// source-name: PreloadActionTmb
  /// Generated native callable for PreloadActionTmb.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn preload_action_tmb_6f5cef5d5e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    info: *mut crate::native::client::system::scheduler::action_timeline_manager_members::PreloadActionTmbInfo
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6f5cef5d5e5b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::scheduler::action_timeline_manager_members::PreloadActionTmbInfo
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, info) });
    }
  }
}