// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DomanEnclaveManager {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: IsLoaded"]
  pub is_loaded: u8,
  pub __pad_1: [u8; 7],
  #[doc = "source-name: DomaStoryProgressSheetWaiter"]
  pub doma_story_progress_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  #[doc = "source-name: DomaStoryProgressSheet"]
  pub doma_story_progress_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: _milestones"]
  pub _milestones: [u8; 128],
  #[doc = "source-name: State"]
  pub state: crate::native::client::game::doman_enclave_manager_members::DomanEnclaveState
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::DomanEnclaveManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_7151d9a6c7<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_7151d9a6c714>()?;
    __andromeda_prepared.revalidate(context)
  }
}