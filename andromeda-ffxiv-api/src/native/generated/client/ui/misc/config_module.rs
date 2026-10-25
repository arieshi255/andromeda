// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ConfigModule {
  pub __storage: [u8; 60688]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: AtkEventInterface"]
  pub const ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn atk_event_interface(
    &self
  ) -> crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn set_atk_event_interface(
    &mut self,
    value: crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: ChangeEventInterface"]
  pub const CHANGE_EVENT_INTERFACE_OFFSET: usize = 16;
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
impl ConfigModule {
  #[doc = "source-name: CharacterInfo"]
  pub const CHARACTER_INFO_OFFSET: usize = 400;
  #[doc = "source-name: CharacterInfo"]
  pub unsafe fn character_info(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_INFO_OFFSET).cast())
  }
  #[doc = "source-name: CharacterInfo"]
  pub unsafe fn set_character_info(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHARACTER_INFO_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: CharacterInfoParameters"]
  pub const CHARACTER_INFO_PARAMETERS_OFFSET: usize = 360;
  #[doc = "source-name: CharacterInfoParameters"]
  pub unsafe fn character_info_parameters(
    &self
  ) -> crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CHARACTER_INFO_PARAMETERS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CharacterInfoParameters"]
  pub unsafe fn set_character_info_parameters(
    &mut self,
    value: crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARACTER_INFO_PARAMETERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: CharacterName"]
  pub const CHARACTER_NAME_OFFSET: usize = 136;
  #[doc = "source-name: CharacterName"]
  pub unsafe fn character_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_NAME_OFFSET).cast())
  }
  #[doc = "source-name: CharacterName"]
  pub unsafe fn set_character_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHARACTER_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: ConfigEventListeners"]
  pub const CONFIG_EVENT_LISTENERS_OFFSET: usize = 752;
  #[doc = "source-name: ConfigEventListeners"]
  pub unsafe fn config_event_listeners(
    &self
  ) -> *mut crate::native::client::ui::misc::config_module_members::ConfigEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONFIG_EVENT_LISTENERS_OFFSET).cast())
  }
  #[doc = "source-name: ConfigEventListeners"]
  pub unsafe fn set_config_event_listeners(
    &mut self,
    value: *mut crate::native::client::ui::misc::config_module_members::ConfigEventInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFIG_EVENT_LISTENERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: CurrentClassJobId"]
  pub const CURRENT_CLASS_JOB_ID_OFFSET: usize = 348;
  #[doc = "source-name: CurrentClassJobId"]
  pub unsafe fn current_class_job_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_CLASS_JOB_ID_OFFSET).cast())
  }
  #[doc = "source-name: CurrentClassJobId"]
  pub unsafe fn set_current_class_job_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_CLASS_JOB_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: CurrentClassJobLevel"]
  pub const CURRENT_CLASS_JOB_LEVEL_OFFSET: usize = 344;
  #[doc = "source-name: CurrentClassJobLevel"]
  pub unsafe fn current_class_job_level(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_CLASS_JOB_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: CurrentClassJobLevel"]
  pub unsafe fn set_current_class_job_level(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_CLASS_JOB_LEVEL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: HasClientSelectDataConfigFlags"]
  pub const HAS_CLIENT_SELECT_DATA_CONFIG_FLAGS_OFFSET: usize = 761;
  #[doc = "source-name: HasClientSelectDataConfigFlags"]
  pub unsafe fn has_client_select_data_config_flags(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HAS_CLIENT_SELECT_DATA_CONFIG_FLAGS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HasClientSelectDataConfigFlags"]
  pub unsafe fn set_has_client_select_data_config_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAS_CLIENT_SELECT_DATA_CONFIG_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: IsApplyingConfigChange"]
  pub const IS_APPLYING_CONFIG_CHANGE_OFFSET: usize = 760;
  #[doc = "source-name: IsApplyingConfigChange"]
  pub unsafe fn is_applying_config_change(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_APPLYING_CONFIG_CHANGE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsApplyingConfigChange"]
  pub unsafe fn set_is_applying_config_change(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_APPLYING_CONFIG_CHANGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: PlaceName"]
  pub const PLACE_NAME_OFFSET: usize = 352;
  #[doc = "source-name: PlaceName"]
  pub unsafe fn place_name(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLACE_NAME_OFFSET).cast())
  }
  #[doc = "source-name: PlaceName"]
  pub unsafe fn set_place_name(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PLACE_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: UIModule"]
  pub const UI_MODULE_OFFSET: usize = 40;
  #[doc = "source-name: UIModule"]
  pub unsafe fn ui_module(&self) -> *mut crate::native::client::ui::UIModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UI_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: UIModule"]
  pub unsafe fn set_ui_module(&mut self, value: *mut crate::native::client::ui::UIModule) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UI_MODULE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::misc::config_module_members::ConfigModuleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::misc::config_module_members::ConfigModuleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: WorldName"]
  pub const WORLD_NAME_OFFSET: usize = 240;
  #[doc = "source-name: WorldName"]
  pub unsafe fn world_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WORLD_NAME_OFFSET).cast())
  }
  #[doc = "source-name: WorldName"]
  pub unsafe fn set_world_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WORLD_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: _options"]
  pub const _OPTIONS_OFFSET: usize = 768;
  #[doc = "source-name: _options"]
  pub unsafe fn _options(&self) -> [crate::native::client::ui::misc::config_module_members::Option; 746] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_OPTIONS_OFFSET).cast())
  }
  #[doc = "source-name: _options"]
  pub unsafe fn set__options(&mut self, value: [crate::native::client::ui::misc::config_module_members::Option; 746]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_OPTIONS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: _valueSets"]
  pub const _VALUE_SETS_OFFSET: usize = 24640;
  #[doc = "source-name: _valueSets"]
  pub unsafe fn _value_sets(&self) -> [crate::native::client::ui::misc::config_module_members::ValueSet; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_VALUE_SETS_OFFSET).cast())
  }
  #[doc = "source-name: _valueSets"]
  pub unsafe fn set__value_sets(
    &mut self,
    value: [crate::native::client::ui::misc::config_module_members::ValueSet; 3]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_VALUE_SETS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: _values"]
  pub const _VALUES_OFFSET: usize = 24640;
  #[doc = "source-name: _values"]
  pub unsafe fn _values(&self) -> [crate::native::client::ui::misc::config_module_members::OptionValue; 2238] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_VALUES_OFFSET).cast())
  }
  #[doc = "source-name: _values"]
  pub unsafe fn set__values(
    &mut self,
    value: [crate::native::client::ui::misc::config_module_members::OptionValue; 2238]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_VALUES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: AtkEventInterface.VirtualTable"]
  pub const BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface.VirtualTable"]  pub unsafe fn base_atk_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_module_interface_members::atk_event_interface_members::AtkEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigModule {
  #[doc = "source-name: ChangeEventInterface.NextInterface"]
  pub const BASE_CHANGE_EVENT_INTERFACE_NEXT_INTERFACE_OFFSET: usize = 24;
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
impl ConfigModule {
  #[doc = "source-name: ChangeEventInterface.Owner"]
  pub const BASE_CHANGE_EVENT_INTERFACE_OWNER_OFFSET: usize = 32;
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
impl ConfigModule {
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]
  pub const BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 16;
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]  pub unsafe fn base_change_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::common::configuration::config_base_members::change_event_interface_members::ChangeEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::ConfigModule {
  /// source-name: GetValueByIndex
  /// Generated native callable for GetValueByIndex.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_value_by_index_0a1d2f5f7a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    option_index: i32,
    value_set_index: i32
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0a1d2f5f7a91>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, option_index, value_set_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::ConfigModule {
  /// source-name: IsValueChanged
  /// Generated native callable for IsValueChanged.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_value_changed_c4aee7056c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    option_index: i32,
    value_set_index: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c4aee7056c8a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, option_index, value_set_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::ConfigModule {
  /// source-name: RegisterConfigEvent
  /// Generated native callable for RegisterConfigEvent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn register_config_event_5cba4d1ab3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    config_event_interface: *mut crate::native::client::ui::misc::config_module_members::ConfigEventInterface
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5cba4d1ab3f7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::config_module_members::ConfigEventInterface
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, config_event_interface) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::ConfigModule {
  /// source-name: ResetOptionsByCategoryMask
  /// Generated native callable for ResetOptionsByCategoryMask.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reset_options_by_category_mask_4aa904b16e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    category_mask: u32,
    value_set_index: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4aa904b16e28>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, category_mask, value_set_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::ConfigModule {
  /// source-name: SetValueByIndex
  /// Generated native callable for SetValueByIndex.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_value_by_index_5259fb482f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    option_index: i32,
    value: i32,
    value_set_index: i32,
    apply: u8,
    notify_listeners: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5259fb482f10>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32, i32, u8, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          option_index,
          value,
          value_set_index,
          apply,
          notify_listeners
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::ConfigModule {
  /// source-name: UnregisterConfigEvent
  /// Generated native callable for UnregisterConfigEvent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn unregister_config_event_e951820e05<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    config_event_interface: *mut crate::native::client::ui::misc::config_module_members::ConfigEventInterface
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e951820e054a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::config_module_members::ConfigEventInterface
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, config_event_interface) });
    }
  }
}