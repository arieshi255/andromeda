// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PadDeviceInterfaceVirtualTable {
  pub __storage: [u8; 216]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: ApplyForceFeedback"]
  pub const APPLY_FORCE_FEEDBACK_OFFSET: usize = 64;
  #[doc = "source-name: ApplyForceFeedback"]
  pub unsafe fn apply_force_feedback(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::APPLY_FORCE_FEEDBACK_OFFSET).cast())
  }
  #[doc = "source-name: ApplyForceFeedback"]
  pub unsafe fn set_apply_force_feedback(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::APPLY_FORCE_FEEDBACK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: ApplySettings"]
  pub const APPLY_SETTINGS_OFFSET: usize = 72;
  #[doc = "source-name: ApplySettings"]
  pub unsafe fn apply_settings(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::APPLY_SETTINGS_OFFSET).cast())
  }
  #[doc = "source-name: ApplySettings"]
  pub unsafe fn set_apply_settings(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::APPLY_SETTINGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: ClearPadData"]
  pub const CLEAR_PAD_DATA_OFFSET: usize = 96;
  #[doc = "source-name: ClearPadData"]
  pub unsafe fn clear_pad_data(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLEAR_PAD_DATA_OFFSET).cast())
  }
  #[doc = "source-name: ClearPadData"]
  pub unsafe fn set_clear_pad_data(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLEAR_PAD_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: Deinitialize"]
  pub const DEINITIALIZE_OFFSET: usize = 24;
  #[doc = "source-name: Deinitialize"]
  pub unsafe fn deinitialize(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEINITIALIZE_OFFSET).cast())
  }
  #[doc = "source-name: Deinitialize"]
  pub unsafe fn set_deinitialize(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DEINITIALIZE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: Dtor"]
  pub const DTOR_OFFSET: usize = 0;
  #[doc = "source-name: Dtor"]
  pub unsafe fn dtor(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DTOR_OFFSET).cast())
  }
  #[doc = "source-name: Dtor"]
  pub unsafe fn set_dtor(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DTOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: GetActiveDeviceIndex"]
  pub const GET_ACTIVE_DEVICE_INDEX_OFFSET: usize = 56;
  #[doc = "source-name: GetActiveDeviceIndex"]
  pub unsafe fn get_active_device_index(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GET_ACTIVE_DEVICE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: GetActiveDeviceIndex"]
  pub unsafe fn set_get_active_device_index(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GET_ACTIVE_DEVICE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: GetData"]
  pub const GET_DATA_OFFSET: usize = 40;
  #[doc = "source-name: GetData"]
  pub unsafe fn get_data(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GET_DATA_OFFSET).cast())
  }
  #[doc = "source-name: GetData"]
  pub unsafe fn set_get_data(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GET_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: GetNumberOfDevices"]
  pub const GET_NUMBER_OF_DEVICES_OFFSET: usize = 32;
  #[doc = "source-name: GetNumberOfDevices"]
  pub unsafe fn get_number_of_devices(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GET_NUMBER_OF_DEVICES_OFFSET).cast())
  }
  #[doc = "source-name: GetNumberOfDevices"]
  pub unsafe fn set_get_number_of_devices(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GET_NUMBER_OF_DEVICES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: GetPovInputDisabled"]
  pub const GET_POV_INPUT_DISABLED_OFFSET: usize = 120;
  #[doc = "source-name: GetPovInputDisabled"]
  pub unsafe fn get_pov_input_disabled(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GET_POV_INPUT_DISABLED_OFFSET).cast())
  }
  #[doc = "source-name: GetPovInputDisabled"]
  pub unsafe fn set_get_pov_input_disabled(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GET_POV_INPUT_DISABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: Initialize"]
  pub const INITIALIZE_OFFSET: usize = 8;
  #[doc = "source-name: Initialize"]
  pub unsafe fn initialize(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INITIALIZE_OFFSET).cast())
  }
  #[doc = "source-name: Initialize"]
  pub unsafe fn set_initialize(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INITIALIZE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: IsDualSense"]
  pub const IS_DUAL_SENSE_OFFSET: usize = 200;
  #[doc = "source-name: IsDualSense"]
  pub unsafe fn is_dual_sense(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_DUAL_SENSE_OFFSET).cast())
  }
  #[doc = "source-name: IsDualSense"]
  pub unsafe fn set_is_dual_sense(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_DUAL_SENSE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: IsDualShock4"]
  pub const IS_DUAL_SHOCK4_OFFSET: usize = 208;
  #[doc = "source-name: IsDualShock4"]
  pub unsafe fn is_dual_shock4(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_DUAL_SHOCK4_OFFSET).cast())
  }
  #[doc = "source-name: IsDualShock4"]
  pub unsafe fn set_is_dual_shock4(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_DUAL_SHOCK4_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: LoadInputMapping"]
  pub const LOAD_INPUT_MAPPING_OFFSET: usize = 80;
  #[doc = "source-name: LoadInputMapping"]
  pub unsafe fn load_input_mapping(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOAD_INPUT_MAPPING_OFFSET).cast())
  }
  #[doc = "source-name: LoadInputMapping"]
  pub unsafe fn set_load_input_mapping(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOAD_INPUT_MAPPING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: Poll"]
  pub const POLL_OFFSET: usize = 16;
  #[doc = "source-name: Poll"]
  pub unsafe fn poll(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POLL_OFFSET).cast())
  }
  #[doc = "source-name: Poll"]
  pub unsafe fn set_poll(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POLL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: ResetInputMapping"]
  pub const RESET_INPUT_MAPPING_OFFSET: usize = 88;
  #[doc = "source-name: ResetInputMapping"]
  pub unsafe fn reset_input_mapping(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESET_INPUT_MAPPING_OFFSET).cast())
  }
  #[doc = "source-name: ResetInputMapping"]
  pub unsafe fn set_reset_input_mapping(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESET_INPUT_MAPPING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: SetActiveDevice"]
  pub const SET_ACTIVE_DEVICE_OFFSET: usize = 48;
  #[doc = "source-name: SetActiveDevice"]
  pub unsafe fn set_active_device(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SET_ACTIVE_DEVICE_OFFSET).cast())
  }
  #[doc = "source-name: SetActiveDevice"]
  pub unsafe fn set_set_active_device(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SET_ACTIVE_DEVICE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: SetPovInputDisabled"]
  pub const SET_POV_INPUT_DISABLED_OFFSET: usize = 112;
  #[doc = "source-name: SetPovInputDisabled"]
  pub unsafe fn set_pov_input_disabled(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SET_POV_INPUT_DISABLED_OFFSET).cast())
  }
  #[doc = "source-name: SetPovInputDisabled"]
  pub unsafe fn set_set_pov_input_disabled(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SET_POV_INPUT_DISABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: SetVibration"]
  pub const SET_VIBRATION_OFFSET: usize = 104;
  #[doc = "source-name: SetVibration"]
  pub unsafe fn set_vibration(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SET_VIBRATION_OFFSET).cast())
  }
  #[doc = "source-name: SetVibration"]
  pub unsafe fn set_set_vibration(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SET_VIBRATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  #[doc = "source-name: Update"]
  pub const UPDATE_OFFSET: usize = 16;
  #[doc = "source-name: Update"]
  pub unsafe fn update(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_OFFSET).cast())
  }
  #[doc = "source-name: Update"]
  pub unsafe fn set_update(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UPDATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PadDeviceInterfaceVirtualTable {
  pub const APPLY_FORCE_FEEDBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->void";
  pub const APPLY_FORCE_FEEDBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const APPLY_SETTINGS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->void";
  pub const APPLY_SETTINGS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CLEAR_PAD_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->void";
  pub const CLEAR_PAD_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DEINITIALIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->void";
  pub const DEINITIALIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ACTIVE_DEVICE_INDEX_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->int";
  pub const GET_ACTIVE_DEVICE_INDEX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_DATA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.GamepadInputData)";
  pub const GET_DATA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_NUMBER_OF_DEVICES_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->int";
  pub const GET_NUMBER_OF_DEVICES_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_POV_INPUT_DISABLED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->bool";
  pub const GET_POV_INPUT_DISABLED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INITIALIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Configuration.SystemConfig),None:bool)->bool";
  pub const INITIALIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_DUAL_SENSE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->bool";
  pub const IS_DUAL_SENSE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_DUAL_SHOCK4_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->bool";
  pub const IS_DUAL_SHOCK4_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_INPUT_MAPPING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->void";
  pub const LOAD_INPUT_MAPPING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const POLL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->nint";
  pub const POLL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_INPUT_MAPPING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->void";
  pub const RESET_INPUT_MAPPING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ACTIVE_DEVICE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface),None:int)->void";
  pub const SET_ACTIVE_DEVICE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_POV_INPUT_DISABLED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface),None:bool)->void";
  pub const SET_POV_INPUT_DISABLED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_VIBRATION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface),None:int,None:int)->void";
  pub const SET_VIBRATION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface))->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
