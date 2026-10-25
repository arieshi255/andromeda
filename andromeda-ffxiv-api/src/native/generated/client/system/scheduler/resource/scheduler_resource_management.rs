// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SchedulerResourceManagement {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Begin"]
  pub begin: *mut crate::native::client::system::scheduler::resource::SchedulerResource,
  #[doc = "source-name: Resources"]
  pub resources:
    crate::native::std::StdMap__int__ffxivclientstructs_ffxiv_client_system_scheduler_resource_schedulerresource,
  pub __tail: [u8; 56]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::scheduler::resource::SchedulerResourceManagement {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_f90e635c9e<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_f90e635c9eb8>()?;
    __andromeda_prepared.revalidate(context)
  }
}