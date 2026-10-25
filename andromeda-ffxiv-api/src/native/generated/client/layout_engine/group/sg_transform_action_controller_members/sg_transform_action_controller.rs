// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Object {
  #[doc = "source-name: Instance"]
  pub instance: *mut crate::native::client::layout_engine::ILayoutInstance,
  #[doc = "source-name: Transform"]
  pub transform: *mut crate::native::client::layout_engine::Transform
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Timer {
  #[doc = "source-name: Flags1"]
  pub flags1: u32,
  #[doc = "source-name: Flags2"]
  pub flags2: u32,
  #[doc = "source-name: Elapsed"]
  pub elapsed: f32,
  #[doc = "source-name: Period1"]
  pub period1: f32,
  #[doc = "source-name: Period2"]
  pub period2: f32,
  pub __pad_0: [u8; 12],
  #[doc = "source-name: Start"]
  pub start: crate::native::interop::framework::Vector4,
  #[doc = "source-name: End"]
  pub end: crate::native::interop::framework::Vector4
}
