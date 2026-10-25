// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct DIDeviceInstance {
  #[doc = "source-name: Size"]
  pub size: u32,
  #[doc = "source-name: Instance"]
  pub instance: crate::native::interop::framework::Guid,
  #[doc = "source-name: Product"]
  pub product: crate::native::interop::framework::Guid,
  #[doc = "source-name: DevType"]
  pub dev_type: u32,
  #[doc = "source-name: _InstanceName"]
  pub _instance_name: [u8; 260],
  #[doc = "source-name: _ProductName"]
  pub _product_name: [u8; 260],
  #[doc = "source-name: FFDriver"]
  pub ff_driver: crate::native::interop::framework::Guid,
  #[doc = "source-name: UsagePage"]
  pub usage_page: u16,
  #[doc = "source-name: Usage"]
  pub usage: u16
}
