// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ResidentResourceManager {
  pub __pad_0: [u8; 20],
  #[doc = "source-name: ResourceCount"]
  pub resource_count: u32,
  #[doc = "source-name: ResourceList"]
  pub resource_list: *mut *mut crate::native::client::system::resource::handle::ResourceHandle,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::ResidentResourceManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_719693e22e<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_719693e22e1c>()?;
    __andromeda_prepared.revalidate(context)
  }
}