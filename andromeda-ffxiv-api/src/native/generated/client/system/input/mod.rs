#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod clip_board_interface_members;
pub mod clip_board_members;
pub mod cursor_members;
pub mod input_data_members;
pub mod input_device_manager_members;
pub mod keyboard_device_interface_members;
pub mod keyboard_device_members;
pub mod mouse_device_interface_members;
pub mod mouse_device_members;
pub mod pad_device_interface_members;
pub mod pad_device_members;
pub mod soft_keyboard_device_interface_members;
pub mod soft_keyboards;
pub mod text_service_interface_members;
include!("clip_board.rs");
include!("clip_board_interface.rs");
include!("cursor.rs");
include!("input_data__part_0000.rs");
include!("input_data__part_0001.rs");
include!("input_data__part_0002.rs");
include!("input_device.rs");
include!("input_device_manager.rs");
include!("keyboard_data.rs");
include!("keyboard_device.rs");
include!("keyboard_device_interface.rs");
include!("mouse_data.rs");
include!("mouse_device.rs");
include!("mouse_device_interface.rs");
include!("pad_data.rs");
include!("pad_device.rs");
include!("pad_device_interface.rs");
include!("repeat_counter.rs");
include!("soft_keyboard_device_interface.rs");
include!("text_service.rs");
include!("text_service_interface.rs");
include!("vibration_control.rs");
