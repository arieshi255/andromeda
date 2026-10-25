// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ThreadManager {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: FrameworkThread"]
  pub framework_thread: isize,
  #[doc = "source-name: CriticalSection"]
  pub critical_section: *mut core::ffi::c_void,
  pub __pad_1: [u8; 32],
  #[doc = "source-name: _threads"]
  pub _threads: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_threading_thread; 512],
  pub __pad_2: [u8; 8],
  #[doc = "source-name: ThreadCount"]
  pub thread_count: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::threading::ThreadManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_6ca76d7b1b<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_6ca76d7b1b69>()?;
    __andromeda_prepared.revalidate(context)
  }
}