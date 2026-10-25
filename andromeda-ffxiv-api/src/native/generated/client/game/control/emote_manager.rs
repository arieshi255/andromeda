// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EmoteManager {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteManager {
  #[doc = "source-name: ChangeEventInterface"]
  pub const CHANGE_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ChangeEventInterface"]
  pub unsafe fn change_event_interface(
    &self
  ) -> crate::native::common::configuration::config_base_members::ChangeEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHANGE_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ChangeEventInterface"]
  pub unsafe fn set_change_event_interface(
    &mut self,
    value: crate::native::common::configuration::config_base_members::ChangeEventInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHANGE_EVENT_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteManager {
  #[doc = "source-name: IdlePoseCountdown"]
  pub const IDLE_POSE_COUNTDOWN_OFFSET: usize = 48;
  #[doc = "source-name: IdlePoseCountdown"]
  pub unsafe fn idle_pose_countdown(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IDLE_POSE_COUNTDOWN_OFFSET).cast())
  }
  #[doc = "source-name: IdlePoseCountdown"]
  pub unsafe fn set_idle_pose_countdown(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IDLE_POSE_COUNTDOWN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteManager {
  #[doc = "source-name: IdlePoseType"]
  pub const IDLE_POSE_TYPE_OFFSET: usize = 60;
  #[doc = "source-name: IdlePoseType"]
  pub unsafe fn idle_pose_type(&self) -> crate::native::client::game::control::emote_controller_members::PoseType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IDLE_POSE_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: IdlePoseType"]
  pub unsafe fn set_idle_pose_type(
    &mut self,
    value: crate::native::client::game::control::emote_controller_members::PoseType
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IDLE_POSE_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::control::emote_manager_members::EmoteManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::control::emote_manager_members::EmoteManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteManager {
  #[doc = "source-name: ChangeEventInterface.NextInterface"]
  pub const BASE_CHANGE_EVENT_INTERFACE_NEXT_INTERFACE_OFFSET: usize = 8;
  #[doc = "source-name: ChangeEventInterface.NextInterface"]
  pub unsafe fn base_change_event_interface_next_interface_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::config_base_members::ChangeEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_NEXT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteManager {
  #[doc = "source-name: ChangeEventInterface.Owner"]
  pub const BASE_CHANGE_EVENT_INTERFACE_OWNER_OFFSET: usize = 16;
  #[doc = "source-name: ChangeEventInterface.Owner"]
  pub unsafe fn base_change_event_interface_owner_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::ConfigBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_OWNER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmoteManager {
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]
  pub const BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]  pub unsafe fn base_change_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::common::configuration::config_base_members::change_event_interface_members::ChangeEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::control::EmoteManager {
  /// source-name: CanExecuteEmote
  /// Generated native callable for CanExecuteEmote.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn can_execute_emote_288666412f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    emote_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_288666412fda>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, emote_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::control::EmoteManager {
  /// source-name: ExecuteEmote
  /// Generated native callable for ExecuteEmote.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn execute_emote_5a73e28f4a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    emote_id: u16,
    play_emote_option: *mut crate::native::client::game::control::emote_controller_members::PlayEmoteOption
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5a73e28f4a90>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u16,
        *mut crate::native::client::game::control::emote_controller_members::PlayEmoteOption
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, emote_id, play_emote_option) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::control::EmoteManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_fab799df3b<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_fab799df3b12>()?;
    __andromeda_prepared.revalidate(context)
  }
}