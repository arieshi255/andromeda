// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EnvironmentManager {
  pub __storage: [u8; 1688]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: ChangeEventInterface"]
  pub const CHANGE_EVENT_INTERFACE_OFFSET: usize = 56;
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
impl EnvironmentManager {
  #[doc = "source-name: CutsceneMovieVoice"]
  pub const CUTSCENE_MOVIE_VOICE_OFFSET: usize = 132;
  #[doc = "source-name: CutsceneMovieVoice"]
  pub unsafe fn cutscene_movie_voice(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CUTSCENE_MOVIE_VOICE_OFFSET).cast())
  }
  #[doc = "source-name: CutsceneMovieVoice"]
  pub unsafe fn set_cutscene_movie_voice(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CUTSCENE_MOVIE_VOICE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: FadeActive"]
  pub const FADE_ACTIVE_OFFSET: usize = 108;
  #[doc = "source-name: FadeActive"]
  pub unsafe fn fade_active(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_ACTIVE_OFFSET).cast())
  }
  #[doc = "source-name: FadeActive"]
  pub unsafe fn set_fade_active(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FADE_ACTIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: FadeColor"]
  pub const FADE_COLOR_OFFSET: usize = 116;
  #[doc = "source-name: FadeColor"]
  pub unsafe fn fade_color(&self) -> crate::native::common::math::Vector4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: FadeColor"]
  pub unsafe fn set_fade_color(&mut self, value: crate::native::common::math::Vector4) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FADE_COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: FadeCounter"]
  pub const FADE_COUNTER_OFFSET: usize = 112;
  #[doc = "source-name: FadeCounter"]
  pub unsafe fn fade_counter(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_COUNTER_OFFSET).cast())
  }
  #[doc = "source-name: FadeCounter"]
  pub unsafe fn set_fade_counter(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FADE_COUNTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: FadeCurrent"]
  pub const FADE_CURRENT_OFFSET: usize = 88;
  #[doc = "source-name: FadeCurrent"]
  pub unsafe fn fade_current(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_CURRENT_OFFSET).cast())
  }
  #[doc = "source-name: FadeCurrent"]
  pub unsafe fn set_fade_current(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FADE_CURRENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: FadeDelay"]
  pub const FADE_DELAY_OFFSET: usize = 84;
  #[doc = "source-name: FadeDelay"]
  pub unsafe fn fade_delay(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_DELAY_OFFSET).cast())
  }
  #[doc = "source-name: FadeDelay"]
  pub unsafe fn set_fade_delay(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FADE_DELAY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: FadeDuration"]
  pub const FADE_DURATION_OFFSET: usize = 104;
  #[doc = "source-name: FadeDuration"]
  pub unsafe fn fade_duration(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_DURATION_OFFSET).cast())
  }
  #[doc = "source-name: FadeDuration"]
  pub unsafe fn set_fade_duration(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FADE_DURATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: FadeFrom"]
  pub const FADE_FROM_OFFSET: usize = 92;
  #[doc = "source-name: FadeFrom"]
  pub unsafe fn fade_from(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_FROM_OFFSET).cast())
  }
  #[doc = "source-name: FadeFrom"]
  pub unsafe fn set_fade_from(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FADE_FROM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: FadeRemaining"]
  pub const FADE_REMAINING_OFFSET: usize = 100;
  #[doc = "source-name: FadeRemaining"]
  pub unsafe fn fade_remaining(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_REMAINING_OFFSET).cast())
  }
  #[doc = "source-name: FadeRemaining"]
  pub unsafe fn set_fade_remaining(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FADE_REMAINING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: FadeTo"]
  pub const FADE_TO_OFFSET: usize = 96;
  #[doc = "source-name: FadeTo"]
  pub unsafe fn fade_to(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_TO_OFFSET).cast())
  }
  #[doc = "source-name: FadeTo"]
  pub unsafe fn set_fade_to(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FADE_TO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: IsShutDown"]
  pub const IS_SHUT_DOWN_OFFSET: usize = 80;
  #[doc = "source-name: IsShutDown"]
  pub unsafe fn is_shut_down(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_SHUT_DOWN_OFFSET).cast())
  }
  #[doc = "source-name: IsShutDown"]
  pub unsafe fn set_is_shut_down(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_SHUT_DOWN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: Task"]
  pub const TASK_OFFSET: usize = 0;
  #[doc = "source-name: Task"]
  pub unsafe fn task(&self) -> crate::native::client::system::framework::Task {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TASK_OFFSET).cast())
  }
  #[doc = "source-name: Task"]
  pub unsafe fn set_task(&mut self, value: crate::native::client::system::framework::Task) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TASK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: UpdateOpCount"]
  pub const UPDATE_OP_COUNT_OFFSET: usize = 1684;
  #[doc = "source-name: UpdateOpCount"]
  pub unsafe fn update_op_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_OP_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: UpdateOpCount"]
  pub unsafe fn set_update_op_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UPDATE_OP_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: UpdateOpLast"]
  pub const UPDATE_OP_LAST_OFFSET: usize = 1680;
  #[doc = "source-name: UpdateOpLast"]
  pub unsafe fn update_op_last(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_OP_LAST_OFFSET).cast())
  }
  #[doc = "source-name: UpdateOpLast"]
  pub unsafe fn set_update_op_last(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UPDATE_OP_LAST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: UpdateOpNext"]
  pub const UPDATE_OP_NEXT_OFFSET: usize = 1676;
  #[doc = "source-name: UpdateOpNext"]
  pub unsafe fn update_op_next(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_OP_NEXT_OFFSET).cast())
  }
  #[doc = "source-name: UpdateOpNext"]
  pub unsafe fn set_update_op_next(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UPDATE_OP_NEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::framework::environment_manager_members::EnvironmentManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::framework::environment_manager_members::EnvironmentManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: _updateOps"]
  pub const _UPDATE_OPS_OFFSET: usize = 140;
  #[doc = "source-name: _updateOps"]
  pub unsafe fn _update_ops(
    &self
  ) -> [crate::native::client::system::framework::environment_manager_members::ModeUpdateOp; 128] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UPDATE_OPS_OFFSET).cast())
  }
  #[doc = "source-name: _updateOps"]
  pub unsafe fn set__update_ops(
    &mut self,
    value: [crate::native::client::system::framework::environment_manager_members::ModeUpdateOp; 128]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UPDATE_OPS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: Task.Framework"]
  pub const BASE_TASK_FRAMEWORK_OFFSET: usize = 16;
  #[doc = "source-name: Task.Framework"]
  pub unsafe fn base_task_framework_ptr(&self) -> *const *mut crate::native::client::system::framework::Framework {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_FRAMEWORK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: Task.Func"]
  pub const BASE_TASK_FUNC_OFFSET: usize = 24;
  #[doc = "source-name: Task.Func"]
  pub unsafe fn base_task_func_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_FUNC_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: Task.Name"]
  pub const BASE_TASK_NAME_OFFSET: usize = 32;
  #[doc = "source-name: Task.Name"]
  pub unsafe fn base_task_name_ptr(&self) -> *const *mut u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: Task.Next"]
  pub const BASE_TASK_NEXT_OFFSET: usize = 48;
  #[doc = "source-name: Task.Next"]
  pub unsafe fn base_task_next_ptr(&self) -> *const *mut crate::native::client::system::framework::Task {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_NEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: Task.Previous"]
  pub const BASE_TASK_PREVIOUS_OFFSET: usize = 40;
  #[doc = "source-name: Task.Previous"]
  pub unsafe fn base_task_previous_ptr(&self) -> *const *mut crate::native::client::system::framework::Task {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_PREVIOUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: Task.Runner"]
  pub const BASE_TASK_RUNNER_OFFSET: usize = 8;
  #[doc = "source-name: Task.Runner"]
  pub unsafe fn base_task_runner_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_RUNNER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: Task.VirtualTable"]
  pub const BASE_TASK_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Task.VirtualTable"]
  pub unsafe fn base_task_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::framework::task_members::TaskVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvironmentManager {
  #[doc = "source-name: ChangeEventInterface.NextInterface"]
  pub const BASE_CHANGE_EVENT_INTERFACE_NEXT_INTERFACE_OFFSET: usize = 64;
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
impl EnvironmentManager {
  #[doc = "source-name: ChangeEventInterface.Owner"]
  pub const BASE_CHANGE_EVENT_INTERFACE_OWNER_OFFSET: usize = 72;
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
impl EnvironmentManager {
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]
  pub const BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 56;
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]  pub unsafe fn base_change_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::common::configuration::config_base_members::change_event_interface_members::ChangeEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::framework::EnvironmentManager {
  /// source-name: SetMasterVolume
  /// Generated native callable for SetMasterVolume.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_master_volume_e264fa5c31<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    volume: i32,
    save_to_config: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e264fa5c3178>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, volume, save_to_config) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::framework::EnvironmentManager {
  /// source-name: SetVolume
  /// Generated native callable for SetVolume.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_volume_a8d674cdd0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    channel: u32,
    volume: i32,
    save_to_config: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a8d674cdd0c3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, i32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, channel, volume, save_to_config) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::framework::EnvironmentManager {
  /// source-name: SetWindowMode
  /// Generated native callable for SetWindowMode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_window_mode_632e5958ee<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mode: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_632e5958eee8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mode) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::framework::EnvironmentManager {
  /// source-name: SetWindowModeFullscreen
  /// Generated native callable for SetWindowModeFullscreen.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_window_mode_fullscreen_a563b12da6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    width: i16,
    height: i16,
    refresh_rate: i16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a563b12da6e6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i16, i16, i16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, width, height, refresh_rate) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::framework::EnvironmentManager {
  /// source-name: SetWindowModeWindowed
  /// Generated native callable for SetWindowModeWindowed.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_window_mode_windowed_3d48f4111f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    width: i16,
    height: i16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3d48f4111f38>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i16, i16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, width, height) });
    }
  }
}