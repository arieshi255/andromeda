// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTimer {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimer {
  #[doc = "source-name: AtkEventTarget"]
  pub const ATK_EVENT_TARGET_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventTarget"]
  pub unsafe fn atk_event_target(&self) -> crate::native::component::gui::AtkEventTarget {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_TARGET_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventTarget"]
  pub unsafe fn set_atk_event_target(&mut self, value: crate::native::component::gui::AtkEventTarget) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_TARGET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimer {
  #[doc = "source-name: CurrentTime"]
  pub const CURRENT_TIME_OFFSET: usize = 32;
  #[doc = "source-name: CurrentTime"]
  pub unsafe fn current_time(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_TIME_OFFSET).cast())
  }
  #[doc = "source-name: CurrentTime"]
  pub unsafe fn set_current_time(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_TIME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimer {
  #[doc = "source-name: ElapsedTime"]
  pub const ELAPSED_TIME_OFFSET: usize = 20;
  #[doc = "source-name: ElapsedTime"]
  pub unsafe fn elapsed_time(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ELAPSED_TIME_OFFSET).cast())
  }
  #[doc = "source-name: ElapsedTime"]
  pub unsafe fn set_elapsed_time(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ELAPSED_TIME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimer {
  #[doc = "source-name: EndTime"]
  pub const END_TIME_OFFSET: usize = 16;
  #[doc = "source-name: EndTime"]
  pub unsafe fn end_time(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::END_TIME_OFFSET).cast())
  }
  #[doc = "source-name: EndTime"]
  pub unsafe fn set_end_time(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::END_TIME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimer {
  #[doc = "source-name: EventManager"]
  pub const EVENT_MANAGER_OFFSET: usize = 8;
  #[doc = "source-name: EventManager"]
  pub unsafe fn event_manager(&self) -> crate::native::component::gui::AtkEventManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: EventManager"]
  pub unsafe fn set_event_manager(&mut self, value: crate::native::component::gui::AtkEventManager) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_MANAGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimer {
  #[doc = "source-name: IntervalDuration"]
  pub const INTERVAL_DURATION_OFFSET: usize = 24;
  #[doc = "source-name: IntervalDuration"]
  pub unsafe fn interval_duration(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INTERVAL_DURATION_OFFSET).cast())
  }
  #[doc = "source-name: IntervalDuration"]
  pub unsafe fn set_interval_duration(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INTERVAL_DURATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimer {
  #[doc = "source-name: IsActive"]
  pub const IS_ACTIVE_OFFSET: usize = 40;
  #[doc = "source-name: IsActive"]
  pub unsafe fn is_active(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_ACTIVE_OFFSET).cast())
  }
  #[doc = "source-name: IsActive"]
  pub unsafe fn set_is_active(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_ACTIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::component::gui::atk_timer_members::AtkTimerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_timer_members::AtkTimerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimer {
  #[doc = "source-name: AtkEventTarget.VirtualTable"]
  pub const BASE_ATK_EVENT_TARGET_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventTarget.VirtualTable"]
  pub unsafe fn base_atk_event_target_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_event_target_members::AtkEventTargetVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_TARGET_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTimer {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_2b221f80a1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkTimer, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2b221f80a199>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkTimer =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTimer {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_3fa306fdd2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::component::gui::AtkTimer, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3fa306fdd2d6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8
      ) -> *mut crate::native::component::gui::AtkTimer = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTimer {
  /// source-name: Start
  /// Generated native callable for Start.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn start_b482d71fc8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    fire_timer_start_event: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b482d71fc8aa>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, fire_timer_start_event) });
    }
  }
}