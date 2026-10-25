// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Achievement {
  pub __storage: [u8; 2120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
  #[doc = "source-name: ProgressAchievementId"]
  pub const PROGRESS_ACHIEVEMENT_ID_OFFSET: usize = 564;
  #[doc = "source-name: ProgressAchievementId"]
  pub unsafe fn progress_achievement_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_ACHIEVEMENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ProgressAchievementId"]
  pub unsafe fn set_progress_achievement_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PROGRESS_ACHIEVEMENT_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
  #[doc = "source-name: ProgressCurrent"]
  pub const PROGRESS_CURRENT_OFFSET: usize = 568;
  #[doc = "source-name: ProgressCurrent"]
  pub unsafe fn progress_current(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_CURRENT_OFFSET).cast())
  }
  #[doc = "source-name: ProgressCurrent"]
  pub unsafe fn set_progress_current(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PROGRESS_CURRENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
  #[doc = "source-name: ProgressMax"]
  pub const PROGRESS_MAX_OFFSET: usize = 572;
  #[doc = "source-name: ProgressMax"]
  pub unsafe fn progress_max(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_MAX_OFFSET).cast())
  }
  #[doc = "source-name: ProgressMax"]
  pub unsafe fn set_progress_max(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PROGRESS_MAX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
  #[doc = "source-name: ProgressRequestState"]
  pub const PROGRESS_REQUEST_STATE_OFFSET: usize = 560;
  #[doc = "source-name: ProgressRequestState"]
  pub unsafe fn progress_request_state(
    &self
  ) -> crate::native::client::game::ui::achievement_members::AchievementState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_REQUEST_STATE_OFFSET).cast())
  }
  #[doc = "source-name: ProgressRequestState"]
  pub unsafe fn set_progress_request_state(
    &mut self,
    value: crate::native::client::game::ui::achievement_members::AchievementState
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PROGRESS_REQUEST_STATE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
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
impl Achievement {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 8;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> crate::native::client::game::ui::achievement_members::AchievementState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: crate::native::client::game::ui::achievement_members::AchievementState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::ui::achievement_members::AchievementVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::ui::achievement_members::AchievementVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
  #[doc = "source-name: _completedAchievements"]
  pub const _COMPLETED_ACHIEVEMENTS_OFFSET: usize = 12;
  #[doc = "source-name: _completedAchievements"]
  pub unsafe fn _completed_achievements(&self) -> [u8; 510] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_COMPLETED_ACHIEVEMENTS_OFFSET).cast())
  }
  #[doc = "source-name: _completedAchievements"]
  pub unsafe fn set__completed_achievements(&mut self, value: [u8; 510]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_COMPLETED_ACHIEVEMENTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
  #[doc = "source-name: _history"]
  pub const _HISTORY_OFFSET: usize = 522;
  #[doc = "source-name: _history"]
  pub unsafe fn _history(&self) -> [u16; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_HISTORY_OFFSET).cast())
  }
  #[doc = "source-name: _history"]
  pub unsafe fn set__history(&mut self, value: [u16; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_HISTORY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
  #[doc = "source-name: _itemBarterWarningCompletedAchievements"]
  pub const _ITEM_BARTER_WARNING_COMPLETED_ACHIEVEMENTS_OFFSET: usize = 1608;
  #[doc = "source-name: _itemBarterWarningCompletedAchievements"]
  pub unsafe fn _item_barter_warning_completed_achievements(&self) -> [u8; 510] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_ITEM_BARTER_WARNING_COMPLETED_ACHIEVEMENTS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _itemBarterWarningCompletedAchievements"]
  pub unsafe fn set__item_barter_warning_completed_achievements(&mut self, value: [u8; 510]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_ITEM_BARTER_WARNING_COMPLETED_ACHIEVEMENTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
  #[doc = "source-name: _nearCompletionAchievementReceived"]
  pub const _NEAR_COMPLETION_ACHIEVEMENT_RECEIVED_OFFSET: usize = 578;
  #[doc = "source-name: _nearCompletionAchievementReceived"]
  pub unsafe fn _near_completion_achievement_received(&self) -> [u8; 2] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_NEAR_COMPLETION_ACHIEVEMENT_RECEIVED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _nearCompletionAchievementReceived"]
  pub unsafe fn set__near_completion_achievement_received(&mut self, value: [u8; 2]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_NEAR_COMPLETION_ACHIEVEMENT_RECEIVED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
  #[doc = "source-name: _nearCompletionAchievementRequests"]
  pub const _NEAR_COMPLETION_ACHIEVEMENT_REQUESTS_OFFSET: usize = 576;
  #[doc = "source-name: _nearCompletionAchievementRequests"]
  pub unsafe fn _near_completion_achievement_requests(&self) -> [u8; 2] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_NEAR_COMPLETION_ACHIEVEMENT_REQUESTS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _nearCompletionAchievementRequests"]
  pub unsafe fn set__near_completion_achievement_requests(&mut self, value: [u8; 2]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_NEAR_COMPLETION_ACHIEVEMENT_REQUESTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
  #[doc = "source-name: _nearCompletionAchievementStates"]
  pub const _NEAR_COMPLETION_ACHIEVEMENT_STATES_OFFSET: usize = 580;
  #[doc = "source-name: _nearCompletionAchievementStates"]
  pub unsafe fn _near_completion_achievement_states(
    &self
  ) -> [crate::native::client::game::ui::achievement_members::AchievementState; 2] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_NEAR_COMPLETION_ACHIEVEMENT_STATES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _nearCompletionAchievementStates"]
  pub unsafe fn set__near_completion_achievement_states(
    &mut self,
    value: [crate::native::client::game::ui::achievement_members::AchievementState; 2]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_NEAR_COMPLETION_ACHIEVEMENT_STATES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
  #[doc = "source-name: _nearCompletionAchievements"]
  pub const _NEAR_COMPLETION_ACHIEVEMENTS_OFFSET: usize = 588;
  #[doc = "source-name: _nearCompletionAchievements"]
  pub unsafe fn _near_completion_achievements(
    &self
  ) -> [crate::native::client::game::ui::achievement_members::AchievementBitmap; 2] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_NEAR_COMPLETION_ACHIEVEMENTS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _nearCompletionAchievements"]
  pub unsafe fn set__near_completion_achievements(
    &mut self,
    value: [crate::native::client::game::ui::achievement_members::AchievementBitmap; 2]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_NEAR_COMPLETION_ACHIEVEMENTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Achievement {
  #[doc = "source-name: ServerRequestCallbackInterface.VirtualTable"]
  pub const BASE_SERVER_REQUEST_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ServerRequestCallbackInterface.VirtualTable"]  pub unsafe fn base_server_request_callback_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::server_request_callback_interface_members::ServerRequestCallbackInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_SERVER_REQUEST_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Achievement {
  /// source-name: GetHistoryEntry
  /// Generated native callable for GetHistoryEntry.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_history_entry_24b6b1b5c2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32
  ) -> Result<u16, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_24b6b1b5c2a0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u16 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Achievement {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_b2f1ce003d<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_b2f1ce003d20>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Achievement {
  /// source-name: IsComplete
  /// Generated native callable for IsComplete.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_complete_0a973e0682<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    achievement_id: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0a973e068223>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, achievement_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Achievement {
  /// source-name: IsItemBarterWarningAchievementComplete
  /// Generated native callable for IsItemBarterWarningAchievementComplete.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_item_barter_warning_achievement_complete_a20a4af2fd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    achievement_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a20a4af2fd13>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, achievement_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Achievement {
  /// source-name: MergeItemBarterWarningCompletedAchievements
  /// Generated native callable for MergeItemBarterWarningCompletedAchievements.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn merge_item_barter_warning_completed_achievements_cd747ccdf5<
    P: crate::native::support::NativeProvider
  >(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    achievement_bitmap: *mut u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cd747ccdf5b8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, achievement_bitmap) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Achievement {
  /// source-name: ReceiveAchievementProgress
  /// Generated native callable for ReceiveAchievementProgress.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn receive_achievement_progress_e459000d98<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    id: u32,
    current: u32,
    max: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e459000d987c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, id, current, max) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Achievement {
  /// source-name: RequestAchievementProgress
  /// Generated native callable for RequestAchievementProgress.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_achievement_progress_830fd5579e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_830fd5579ec2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Achievement {
  /// source-name: RequestAllNearCompletionAchievements
  /// Generated native callable for RequestAllNearCompletionAchievements.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_all_near_completion_achievements_b418ecee22<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b418ecee226c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Achievement {
  /// source-name: RequestCompletedAchievements
  /// Generated native callable for RequestCompletedAchievements.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_completed_achievements_07fbea2329<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_07fbea2329af>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Achievement {
  /// source-name: RequestFateProgressTab
  /// Generated native callable for RequestFateProgressTab.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_fate_progress_tab_c1e8482476<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    tab_index: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c1e8482476a3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, tab_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Achievement {
  /// source-name: ResetLoginNearCompletionAchievements
  /// Generated native callable for ResetLoginNearCompletionAchievements.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reset_login_near_completion_achievements_d8e3947913<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d8e394791346>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Achievement {
  /// source-name: SetAchievementCompleted
  /// Generated native callable for SetAchievementCompleted.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_achievement_completed_a337d1dcd9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    achievement_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a337d1dcd96d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, achievement_id) });
    }
  }
}