// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AxisAspects {
  #[doc = "source-name: Position"]
  pub position: f32,
  #[doc = "source-name: Velocity"]
  pub velocity: f32,
  #[doc = "source-name: Acceleration"]
  pub acceleration: f32,
  #[doc = "source-name: Force"]
  pub force: f32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AxisCalibration {
  #[doc = "source-name: Position"]
  pub position:
    crate::native::client::system::input::pad_device_members::axis_calibration_members::AxisAspectCalibration,
  #[doc = "source-name: Velocity"]
  pub velocity:
    crate::native::client::system::input::pad_device_members::axis_calibration_members::AxisAspectCalibration,
  #[doc = "source-name: Acceleration"]
  pub acceleration:
    crate::native::client::system::input::pad_device_members::axis_calibration_members::AxisAspectCalibration,
  #[doc = "source-name: Force"]
  pub force: crate::native::client::system::input::pad_device_members::axis_calibration_members::AxisAspectCalibration
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GamepadDevice {
  #[doc = "source-name: IsPollingRequired"]
  pub is_polling_required: u8,
  #[doc = "source-name: UseDefaultInputMapping"]
  pub use_default_input_mapping: u8,
  #[doc = "source-name: _buttons"]
  pub _buttons: [u8; 32],
  pub __pad_0: [u8; 2],
  #[doc = "source-name: Index"]
  pub index: u32,
  #[doc = "source-name: NumberOfAxes"]
  pub number_of_axes: i32,
  pub __pad_1: [u8; 368],
  #[doc = "source-name: LX"]
  pub lx: crate::native::client::system::input::pad_device_members::AxisAspects,
  #[doc = "source-name: LY"]
  pub ly: crate::native::client::system::input::pad_device_members::AxisAspects,
  #[doc = "source-name: LZ"]
  pub lz: crate::native::client::system::input::pad_device_members::AxisAspects,
  #[doc = "source-name: RX"]
  pub rx: crate::native::client::system::input::pad_device_members::AxisAspects,
  #[doc = "source-name: RY"]
  pub ry: crate::native::client::system::input::pad_device_members::AxisAspects,
  #[doc = "source-name: RZ"]
  pub rz: crate::native::client::system::input::pad_device_members::AxisAspects,
  #[doc = "source-name: Slider"]
  pub slider: crate::native::client::system::input::pad_device_members::AxisAspects,
  #[doc = "source-name: DPadX"]
  pub d_pad_x: f32,
  #[doc = "source-name: DPadY"]
  pub d_pad_y: f32,
  #[doc = "source-name: XInputState"]
  pub x_input_state: crate::native::interop::x_input::XInputState,
  #[doc = "source-name: LXCalibration"]
  pub lx_calibration: crate::native::client::system::input::pad_device_members::AxisCalibration,
  #[doc = "source-name: LYCalibration"]
  pub ly_calibration: crate::native::client::system::input::pad_device_members::AxisCalibration,
  #[doc = "source-name: LZCalibration"]
  pub lz_calibration: crate::native::client::system::input::pad_device_members::AxisCalibration,
  #[doc = "source-name: RXCalibration"]
  pub rx_calibration: crate::native::client::system::input::pad_device_members::AxisCalibration,
  #[doc = "source-name: RYCalibration"]
  pub ry_calibration: crate::native::client::system::input::pad_device_members::AxisCalibration,
  #[doc = "source-name: RZCalibration"]
  pub rz_calibration: crate::native::client::system::input::pad_device_members::AxisCalibration,
  #[doc = "source-name: SliderCalibration"]
  pub slider_calibration: crate::native::client::system::input::pad_device_members::AxisCalibration,
  #[doc = "source-name: Capabilities"]
  pub capabilities: crate::native::interop::direct_input::DIDeviceCapabilities,
  #[doc = "source-name: DeviceInfo"]
  pub device_info: crate::native::interop::direct_input::DIDeviceInstance,
  pub __pad_2: [u8; 556],
  #[doc = "source-name: DirectInputDevice"]
  pub direct_input_device: isize,
  #[doc = "source-name: DirectInputEffect"]
  pub direct_input_effect: isize,
  #[doc = "source-name: DeadZone"]
  pub dead_zone: f32,
  #[doc = "source-name: PovInputDisabled"]
  pub pov_input_disabled: u8,
  #[doc = "source-name: _alias"]
  pub _alias: [u8; 24],
  pub __tail: [u8; 43]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct PadSettings {
  #[doc = "source-name: PadGuid"]
  pub pad_guid: u32,
  #[doc = "source-name: InstanceGuid"]
  pub instance_guid: crate::native::interop::framework::Guid,
  #[doc = "source-name: ProductGuid"]
  pub product_guid: crate::native::interop::framework::Guid,
  #[doc = "source-name: ActiveInstanceGuid"]
  pub active_instance_guid: crate::native::interop::framework::Guid,
  #[doc = "source-name: ActiveProductGuid"]
  pub active_product_guid: crate::native::interop::framework::Guid,
  #[doc = "source-name: AlwaysInput"]
  pub always_input: u32,
  #[doc = "source-name: DeadArea"]
  pub dead_area: f32,
  #[doc = "source-name: _alias"]
  pub _alias: [u8; 24],
  #[doc = "source-name: ForceFeedBack"]
  pub force_feed_back: i32,
  pub __pad_0: [u8; 256],
  #[doc = "source-name: PovInputDisabled"]
  pub pov_input_disabled: u8,
  #[doc = "source-name: PadAvailable"]
  pub pad_available: u8,
  pub __tail: [u8; 10]
}
