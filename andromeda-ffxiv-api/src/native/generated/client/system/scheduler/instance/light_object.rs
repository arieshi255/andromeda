// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LightObject {
  #[doc = "source-name: SchedulerInstanceObject"]
  pub scheduler_instance_object: crate::native::client::system::scheduler::SchedulerInstanceObject,
  pub __pad_0: [u8; 40],
  #[doc = "source-name: Graphics"]
  pub graphics: *mut crate::native::client::graphics::scene::Object
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightObject {
  #[doc = "source-name: SchedulerInstanceObject.BaseInstanceObject"]
  pub const BASE_SCHEDULER_INSTANCE_OBJECT_BASE_INSTANCE_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: SchedulerInstanceObject.BaseInstanceObject"]
  pub unsafe fn base_scheduler_instance_object_base_instance_object_ptr(
    &self
  ) -> *const crate::native::client::system::scheduler::base::BaseInstanceObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_SCHEDULER_INSTANCE_OBJECT_BASE_INSTANCE_OBJECT_OFFSET)
      .cast()
  }
}
