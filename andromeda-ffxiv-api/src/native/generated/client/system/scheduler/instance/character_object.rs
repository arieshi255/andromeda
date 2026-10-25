// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct CharacterObject {
  #[doc = "source-name: SchedulerInstanceObject"]
  pub scheduler_instance_object: crate::native::client::system::scheduler::SchedulerInstanceObject,
  #[doc = "source-name: Index"]
  pub index: i32,
  #[doc = "source-name: SpawnIndex"]
  pub spawn_index: i32,
  pub __pad_0: [u8; 36],
  #[doc = "source-name: Race"]
  pub race: i32,
  #[doc = "source-name: Tribe"]
  pub tribe: i32,
  pub __tail: [u8; 44]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterObject {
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
