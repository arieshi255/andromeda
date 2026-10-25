// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ColliderProvider {
  #[doc = "source-name: HasColliders"]
  pub has_colliders: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: UnkColliderLayer8InstanceKey"]
  pub unk_collider_layer8_instance_key: u32,
  #[doc = "source-name: ColliderList"]
  pub collider_list: crate::native::common::component::bg_collision::scene_wrapper_members::ColliderList
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ColliderProvider {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_4921729217<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_492172921786>()?;
    __andromeda_prepared.revalidate(context)
  }
}